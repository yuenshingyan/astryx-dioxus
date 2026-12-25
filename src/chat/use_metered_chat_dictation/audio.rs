use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Window;
use web_sys::js_sys::futures::spawn_local;
use web_sys::js_sys::{Array, Object, Promise, Uint8Array};

use super::super::browser::{Listener, call, construct, get, set};
use super::super::use_speech_recognition::browser::browser_constructor;

const FFT_SIZE: u32 = 256;
const CALIBRATION_FRAMES: u8 = 30;

pub(super) struct Audio {
    view: Window,
    context: JsValue,
    cues: RefCell<Vec<Rc<Cue>>>,
}

impl Audio {
    pub(super) fn new(view: &Window) -> Option<Rc<Self>> {
        let constructor = browser_constructor(view, "AudioContext", "webkitAudioContext")?;
        Some(Rc::new(Self {
            view: view.clone(),
            context: construct(&constructor, &[]).ok()?,
            cues: RefCell::default(),
        }))
    }

    pub(super) fn resume(&self) {
        if get(&self.context, "state").as_string().as_deref() == Some("suspended") {
            ignore_rejection(call(&self.context, "resume", &[]));
        }
    }

    pub(super) fn play_cue(self: &Rc<Self>, is_starting: bool) {
        let navigator = get(self.view.as_ref(), "navigator");
        let agent = get(&navigator, "userAgent").as_string().unwrap_or_default();
        if get(&self.context, "state").as_string().as_deref() != Some("running")
            || ["iPad", "iPhone", "iPod"]
                .iter()
                .any(|device| agent.contains(device))
        {
            return;
        }
        let pitches = if is_starting { [392, 523] } else { [523, 392] };
        let now = get(&self.context, "currentTime")
            .as_f64()
            .unwrap_or_default();
        for (index, pitch) in pitches.into_iter().enumerate() {
            if let Ok(cue) = Cue::start(self, pitch, now + index as f64 * 0.07) {
                self.cues.borrow_mut().push(cue);
            }
        }
    }

    pub(super) fn source(&self, stream: &MediaStream) -> Result<JsValue, JsValue> {
        call(
            &self.context,
            "createMediaStreamSource",
            std::slice::from_ref(&stream.0),
        )
    }

    fn analyser(&self) -> Result<JsValue, JsValue> {
        let analyser = call(&self.context, "createAnalyser", &[])?;
        set(&analyser, "fftSize", &FFT_SIZE.into())?;
        set(&analyser, "smoothingTimeConstant", &0.5.into())?;
        Ok(analyser)
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.cues.get_mut().clear();
        if get(&self.context, "state").as_string().as_deref() != Some("closed") {
            ignore_rejection(call(&self.context, "close", &[]));
        }
    }
}

struct Cue {
    oscillator: JsValue,
    gain: JsValue,
    listener: RefCell<Option<Listener>>,
    has_ended: Cell<bool>,
}

impl Cue {
    fn start(audio: &Rc<Audio>, pitch: i32, start: f64) -> Result<Rc<Self>, JsValue> {
        let gain = call(&audio.context, "createGain", &[])?;
        let oscillator = call(&audio.context, "createOscillator", &[])?;
        let cue = Rc::new(Self {
            oscillator,
            gain,
            listener: RefCell::default(),
            has_ended: Cell::new(false),
        });
        set(&get(&cue.oscillator, "frequency"), "value", &pitch.into())?;
        let end = start + 0.06;
        let volume = get(&cue.gain, "gain");
        call(&volume, "setValueAtTime", &[0.12.into(), start.into()])?;
        call(
            &volume,
            "exponentialRampToValueAtTime",
            &[0.001.into(), end.into()],
        )?;
        call(&cue.oscillator, "connect", std::slice::from_ref(&cue.gain))?;
        call(&cue.gain, "connect", &[get(&audio.context, "destination")])?;
        let weak_cue = Rc::downgrade(&cue);
        let weak_audio = Rc::downgrade(audio);
        cue.listener.replace(Some(Listener::new(
            cue.oscillator.unchecked_ref(),
            "ended",
            false,
            move |_| {
                if let Some(cue) = weak_cue.upgrade() {
                    cue.has_ended.set(true);
                    if let Some(audio) = weak_audio.upgrade() {
                        audio
                            .cues
                            .borrow_mut()
                            .retain(|active| !Rc::ptr_eq(active, &cue));
                    }
                }
            },
        )?));
        call(&cue.oscillator, "start", &[start.into()])?;
        call(&cue.oscillator, "stop", &[end.into()])?;
        Ok(cue)
    }
}

impl Drop for Cue {
    fn drop(&mut self) {
        self.listener.get_mut().take();
        if !self.has_ended.get() {
            let _ = call(&self.oscillator, "stop", &[]);
        }
        let _ = call(&self.oscillator, "disconnect", &[]);
        let _ = call(&self.gain, "disconnect", &[]);
    }
}

pub(super) struct MediaStream(JsValue);

impl MediaStream {
    pub(super) fn request(view: &Window) -> Result<Promise, JsValue> {
        let devices = get(&get(view.as_ref(), "navigator"), "mediaDevices");
        let constraints = Object::new();
        set(constraints.as_ref(), "audio", &JsValue::TRUE)?;
        call(&devices, "getUserMedia", &[constraints.into()])?.dyn_into()
    }

    pub(super) fn from_granted(stream: JsValue) -> Self {
        Self(stream)
    }
}

impl Drop for MediaStream {
    fn drop(&mut self) {
        if let Ok(tracks) = call(&self.0, "getTracks", &[]).and_then(JsValue::dyn_into::<Array>) {
            for track in tracks.iter() {
                let _ = call(&track, "stop", &[]);
            }
        }
    }
}

struct MediaSource(JsValue);

impl Drop for MediaSource {
    fn drop(&mut self) {
        let _ = call(&self.0, "disconnect", &[]);
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Levels {
    pub(super) volume: f32,
    pub(super) bands: [f32; 5],
}

struct Calibration {
    remaining: u8,
    bins: Vec<u8>,
    noise_floor: Vec<u8>,
}

impl Calibration {
    fn new(length: usize) -> Self {
        Self {
            remaining: CALIBRATION_FRAMES,
            bins: vec![0; length],
            noise_floor: vec![0; length],
        }
    }

    fn sample(&mut self, data: &Uint8Array) -> Option<Levels> {
        data.copy_to(&mut self.bins);
        if self.remaining > 0 {
            self.remaining -= 1;
            for (floor, &bin) in self.noise_floor.iter_mut().zip(&self.bins) {
                *floor = (*floor).max(bin);
            }
            return None;
        }
        let level = |index: usize| {
            (f64::from(self.bins[index]) - f64::from(self.noise_floor[index]) * 1.1).max(0.0)
                / 255.0
        };
        let len = self.bins.len();
        let volume = ((0..len).map(level).sum::<f64>() / len as f64) as f32;
        let mut start = 1;
        let bands = [3, 6, 11, 18, len].map(|end| {
            let band = ((start..end).map(level).sum::<f64>() / (end - start) as f64) as f32;
            start = end;
            band
        });
        Some(Levels { volume, bands })
    }
}

struct MeterResources {
    _source: MediaSource,
    _stream: MediaStream,
}

pub(super) struct Meter {
    view: Window,
    analyser: JsValue,
    resources: RefCell<Option<MeterResources>>,
    data: Uint8Array,
    calibration: RefCell<Calibration>,
    frame: Cell<Option<i32>>,
    callback: Closure<dyn Fn(f64)>,
}

impl Meter {
    pub(super) fn start(
        audio: &Audio,
        stream: MediaStream,
        sample: impl Fn(Levels) + 'static,
    ) -> Result<Rc<Self>, JsValue> {
        let source = MediaSource(audio.source(&stream)?);
        let analyser = audio.analyser()?;
        call(&source.0, "connect", std::slice::from_ref(&analyser))?;
        let count = get(&analyser, "frequencyBinCount")
            .as_f64()
            .unwrap_or_default() as u32;
        if count <= 18 {
            return Err(JsValue::UNDEFINED);
        }
        let meter = Rc::new_cyclic(|weak: &Weak<Self>| {
            let weak = weak.clone();
            let callback = Closure::own_aborting(move |_: f64| {
                if let Some(meter) = weak.upgrade() {
                    meter.frame.set(None);
                    if meter.resources.borrow().is_none() {
                        return;
                    }
                    if call(
                        &meter.analyser,
                        "getByteFrequencyData",
                        &[meter.data.clone().into()],
                    )
                    .is_err()
                    {
                        meter.stop();
                        return;
                    }
                    let levels = meter.calibration.borrow_mut().sample(&meter.data);
                    if let Some(levels) = levels {
                        sample(levels);
                    }
                    if meter.resources.borrow().is_some() && meter.schedule().is_err() {
                        meter.stop();
                    }
                }
            });
            Self {
                view: audio.view.clone(),
                analyser,
                resources: RefCell::new(Some(MeterResources {
                    _source: source,
                    _stream: stream,
                })),
                data: Uint8Array::new_with_length(count),
                calibration: RefCell::new(Calibration::new(count as usize)),
                frame: Cell::new(None),
                callback,
            }
        });
        meter.schedule()?;
        Ok(meter)
    }

    fn schedule(&self) -> Result<(), JsValue> {
        self.frame
            .set(Some(self.view.request_animation_frame(
                self.callback.as_ref().unchecked_ref(),
            )?));
        Ok(())
    }

    pub(super) fn stop(&self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        self.resources.take();
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.stop();
    }
}

fn ignore_rejection(result: Result<JsValue, JsValue>) {
    if let Ok(promise) = result.and_then(JsValue::dyn_into::<Promise>) {
        spawn_local(async move {
            let _ = promise.await;
        });
    }
}
