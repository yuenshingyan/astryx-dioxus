use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::js_sys::Function;
use web_sys::js_sys::futures::spawn_local;
use web_sys::{Event, EventTarget, Window};

use super::super::browser::{Listener, after_event, call, get};
use super::super::use_speech_recognition::browser::{
    new_recognizer, phrases, recognition_constructor,
};
use super::audio::{Audio, Levels, MediaStream, Meter};

#[derive(Clone, Copy, Default)]
pub(super) struct MeterReading {
    pub(super) is_speaking: bool,
    pub(super) levels: Levels,
}

pub(super) enum Transcript {
    Final(String),
    Interim(String),
}

pub(super) struct RecognitionUpdate {
    pub(super) meter: Option<MeterReading>,
    pub(super) transcript: Option<Transcript>,
    pub(super) error: Option<String>,
}

enum Phase {
    Starting,
    Listening {
        reading: MeterReading,
        meter: Option<Rc<Meter>>,
    },
    Stopping(MeterReading),
}

impl Phase {
    fn reading(&self) -> Option<MeterReading> {
        match self {
            Self::Starting => None,
            Self::Listening { reading, .. } | Self::Stopping(reading) => Some(*reading),
        }
    }

    fn reading_mut(&mut self) -> Option<&mut MeterReading> {
        match self {
            Self::Starting => None,
            Self::Listening { reading, .. } | Self::Stopping(reading) => Some(reading),
        }
    }
}

struct Session {
    id: u64,
    recognizer: EventTarget,
    has_sounds: bool,
    phase: Phase,
    listeners: Vec<Listener>,
}

impl Session {
    fn finish(self, should_abort: bool) {
        drop(self.listeners);
        if let Phase::Listening {
            meter: Some(meter), ..
        } = self.phase
        {
            meter.stop();
        }
        if should_abort {
            let _ = call(self.recognizer.as_ref(), "abort", &[]);
        }
    }
}

pub(super) struct MeteredRecognition {
    view: Window,
    constructor: Function,
    update: Callback<RecognitionUpdate>,
    session: RefCell<Option<Session>>,
    audio: RefCell<Option<Rc<Audio>>>,
    next_id: Cell<u64>,
    is_disposed: Cell<bool>,
}

impl MeteredRecognition {
    pub(super) fn new(update: Callback<RecognitionUpdate>) -> Option<Rc<Self>> {
        let view = web_sys::window()?;
        Some(Rc::new(Self {
            constructor: recognition_constructor(&view)?,
            view,
            update,
            session: RefCell::default(),
            audio: RefCell::default(),
            next_id: Cell::new(0),
            is_disposed: Cell::new(false),
        }))
    }

    pub(super) fn toggle(self: &Rc<Self>, language: &str, has_sounds: bool) {
        if self.is_disposed.get() {
            return;
        }
        let active = {
            let mut slot = self.session.borrow_mut();
            match slot.as_mut() {
                Some(session) => {
                    let Phase::Listening { reading, meter } = &session.phase else {
                        return;
                    };
                    // Stop sampling immediately but continue accepting the recognizer's results.
                    if let Some(meter) = meter {
                        meter.stop();
                    }
                    session.phase = Phase::Stopping(*reading);
                    Some((session.id, session.recognizer.clone()))
                }
                None => None,
            }
        };
        if let Some((id, recognizer)) = active {
            if call(recognizer.as_ref(), "stop", &[]).is_err() {
                self.finish(id, true, Some("stop-failed".to_owned()));
            }
        } else {
            self.start(language, has_sounds);
        }
    }

    fn start(self: &Rc<Self>, language: &str, has_sounds: bool) {
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1));
        let Some(session) = self.make_session(id, language, has_sounds) else {
            self.send(None, Some("start-failed".to_owned()));
            return;
        };
        let recognizer = session.recognizer.clone();
        self.session.replace(Some(session));
        // AudioContext must be initialized/resumed in the user's activation task.
        let audio = {
            let mut slot = self.audio.borrow_mut();
            if slot.is_none() {
                *slot = Audio::new(&self.view);
            }
            slot.clone()
        };
        if let Some(audio) = audio {
            audio.resume();
        }
        if call(recognizer.as_ref(), "start", &[]).is_err() {
            self.finish(id, true, Some("start-failed".to_owned()));
        }
    }

    fn make_session(self: &Rc<Self>, id: u64, language: &str, has_sounds: bool) -> Option<Session> {
        let recognizer = new_recognizer(&self.constructor, language).ok()?;
        let mut listeners = Vec::new();
        for name in [
            "start",
            "end",
            "error",
            "nomatch",
            "speechstart",
            "speechend",
            "result",
        ] {
            let weak = Rc::downgrade(self);
            listeners.push(
                Listener::new(&recognizer, name, false, move |event| {
                    let Some(controller) = weak
                        .upgrade()
                        .filter(|controller| controller.is_current(id))
                    else {
                        return;
                    };
                    match name {
                        "start" => controller.listening(id),
                        "end" => controller.finish(id, false, None),
                        "error" => {
                            let code = get(event.as_ref(), "error")
                                .as_string()
                                .filter(|code| !code.is_empty())
                                .unwrap_or_else(|| "recognition-failed".to_owned());
                            controller.finish(id, true, Some(code));
                        }
                        "nomatch" => controller.send(None, Some("no-speech".to_owned())),
                        "speechstart" | "speechend" => controller.speaking(name == "speechstart"),
                        _ => controller.result(&event),
                    }
                })
                .ok()?,
            );
        }
        Some(Session {
            id,
            recognizer,
            has_sounds,
            phase: Phase::Starting,
            listeners,
        })
    }

    fn listening(self: &Rc<Self>, id: u64) {
        let has_sounds = {
            let mut slot = self.session.borrow_mut();
            let Some(session) = slot
                .as_mut()
                .filter(|session| matches!(session.phase, Phase::Starting))
            else {
                return;
            };
            session.phase = Phase::Listening {
                reading: MeterReading::default(),
                meter: None,
            };
            session.has_sounds
        };
        self.send(None, None);
        self.request_meter(id);
        if has_sounds {
            self.cue(true);
        }
    }

    fn request_meter(self: &Rc<Self>, id: u64) {
        if self.audio.borrow().is_none() {
            return;
        }
        let Ok(request) = MediaStream::request(&self.view) else {
            return;
        };
        let weak = Rc::downgrade(self);
        // The permission promise is browser-owned and cannot be cancelled. It
        // must outlive Dioxus so even a grant after unmount releases every track.
        spawn_local(async move {
            let Ok(stream) = request.await else { return };
            let stream = MediaStream::from_granted(stream);
            if let Some(controller) = weak.upgrade() {
                controller.attach_meter(id, stream);
            }
        });
    }

    fn attach_meter(self: &Rc<Self>, id: u64, stream: MediaStream) {
        let mut slot = self.session.borrow_mut();
        let Some(session) = slot.as_mut().filter(|session| session.id == id) else {
            return;
        };
        let Phase::Listening { meter, .. } = &mut session.phase else {
            return;
        };
        let Some(audio) = self.audio.borrow().clone() else {
            return;
        };
        let weak = Rc::downgrade(self);
        *meter = Meter::start(&audio, stream, move |levels| {
            if let Some(controller) = weak.upgrade() {
                controller.sample(id, levels);
            }
        })
        .ok();
    }

    fn sample(self: &Rc<Self>, id: u64, levels: Levels) {
        {
            let mut slot = self.session.borrow_mut();
            let Some(session) = slot.as_mut().filter(|session| session.id == id) else {
                return;
            };
            let Phase::Listening { reading, .. } = &mut session.phase else {
                return;
            };
            reading.levels = levels;
        }
        self.send(None, None);
    }

    fn speaking(self: &Rc<Self>, is_speaking: bool) {
        if let Some(reading) = self
            .session
            .borrow_mut()
            .as_mut()
            .and_then(|session| session.phase.reading_mut())
        {
            reading.is_speaking = is_speaking;
        }
        self.send(None, None);
    }

    fn result(self: &Rc<Self>, event: &Event) {
        let first_changed = get(event.as_ref(), "resultIndex")
            .as_f64()
            .unwrap_or_default() as u32;
        let mut interim = String::new();
        for phrase in phrases(event) {
            if !phrase.is_final {
                interim.push_str(&String::from(phrase.text));
            } else if phrase.index >= first_changed {
                self.send(Some(Transcript::Final(String::from(phrase.text))), None);
            }
        }
        self.send(Some(Transcript::Interim(interim)), None);
    }

    fn is_current(&self, id: u64) -> bool {
        !self.is_disposed.get()
            && self
                .session
                .borrow()
                .as_ref()
                .is_some_and(|session| session.id == id)
    }

    fn send(self: &Rc<Self>, transcript: Option<Transcript>, error: Option<String>) {
        let meter = self
            .session
            .borrow()
            .as_ref()
            .and_then(|session| session.phase.reading());
        let weak = Rc::downgrade(self);
        after_event(move || {
            if let Some(controller) = weak
                .upgrade()
                .filter(|controller| !controller.is_disposed.get())
            {
                controller.update.call(RecognitionUpdate {
                    meter,
                    transcript,
                    error,
                });
            }
        });
    }

    fn cue(&self, is_starting: bool) {
        let audio = self.audio.borrow().clone();
        if let Some(audio) = audio {
            audio.play_cue(is_starting);
        }
    }

    fn finish(self: &Rc<Self>, id: u64, should_abort: bool, error: Option<String>) {
        if !self.is_current(id) {
            return;
        }
        if let Some(session) = self.session.take() {
            let should_play = session.has_sounds && session.phase.reading().is_some();
            session.finish(should_abort);
            self.send(None, error);
            if should_play {
                self.cue(false);
            }
        }
    }

    pub(super) fn dispose(&self) {
        self.is_disposed.set(true);
        if let Some(session) = self.session.take() {
            session.finish(true);
        }
        self.audio.take();
    }
}

impl Drop for MeteredRecognition {
    fn drop(&mut self) {
        self.dispose();
    }
}
