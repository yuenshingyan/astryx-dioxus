use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, WeakMap};
use web_sys::{Element, Event, EventTarget, HtmlElement, Window};

use crate::motion::frame_block::LATE_START_MS;
use crate::motion::linear_easing::sample_count;
use crate::motion::presentation::method;
use crate::motion::presentation::offsets::{
    PresentedOffset, batch_presented, clear_presented_resolve, register_presented_offset,
    write_presented_resolve,
};
use crate::utils::shared_realm::{realm_value, shared_key};

use super::LayoutEdge;
use super::geometry::{Axes, Point, number};
use super::hold::ExtentHold;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Translate,
    Pane,
}

type Motions = WeakMap<Element, Object>;

thread_local! {
    static TRANSLATES: Motions = registry("motion/animated-layout/glides");
    static PANES: Motions = registry("motion/animated-layout/resize-reveals");
    static PRESENTED: Motions = registry("motion/animated-layout/presented-glides");
    static PRESENTATION_QUEUE: Array = realm_value(
        &shared_key("motion/animated-layout/presentation-queue", 1),
        Array::new,
        |value| value.dyn_into().ok(),
    );
}

fn registry(name: &str) -> Motions {
    realm_value(&shared_key(name, 1), WeakMap::new_typed, |value| {
        value.dyn_into().ok()
    })
}

impl Kind {
    fn registry(self) -> Motions {
        match self {
            Self::Translate => TRANSLATES.with(Clone::clone),
            Self::Pane => PANES.with(Clone::clone),
        }
    }
}

pub(super) fn get(value: &JsValue, property: &str) -> Result<JsValue, JsValue> {
    Reflect::get(value, &property.into())
}

pub(super) fn set(value: &JsValue, property: &str, field: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(value, &property.into(), field)? {
        Ok(())
    } else {
        Err(JsValue::from_str(&format!(
            "Animated layout could not set {property}"
        )))
    }
}

pub(super) fn frame_time(view: &Window) -> Result<f64, JsValue> {
    let document = view
        .document()
        .ok_or_else(|| JsValue::from_str("Missing layout document"))?;
    let timeline = get(document.as_ref(), "timeline")?;
    number(&timeline, "currentTime")
}

pub(super) fn start_time(view: &Window) -> Result<f64, JsValue> {
    let frame = frame_time(view)?;
    let now = performance_now(view)?;
    Ok(if now - frame > LATE_START_MS {
        now
    } else {
        frame
    })
}

fn performance_now(view: &Window) -> Result<f64, JsValue> {
    let performance = get(view.as_ref(), "performance")?;
    method(&performance, "now")?
        .call0(&performance)?
        .as_f64()
        .filter(|time| time.is_finite())
        .ok_or_else(|| JsValue::from_str("Missing native performance clock for layout motion"))
}

#[derive(Clone)]
pub(super) struct Samples {
    duration_ms: f64,
    points: Rc<[Point]>,
}

impl Samples {
    pub(super) fn new(duration_ms: f64, mut at: impl FnMut(f64) -> Point) -> Result<Self, JsValue> {
        Self::try_new(duration_ms, |elapsed| Ok(at(elapsed)))
    }

    pub(super) fn try_new(
        duration_ms: f64,
        mut at: impl FnMut(f64) -> Result<Point, JsValue>,
    ) -> Result<Self, JsValue> {
        let count = sample_count(duration_ms);
        if !duration_ms.is_finite() || duration_ms <= 0.0 || count >= u32::MAX as f64 {
            return Err(JsValue::from_str(
                "Animated layout duration is not representable",
            ));
        }
        let mut points = Vec::new();
        points
            .try_reserve_exact(count as usize)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        for index in 0..count as usize {
            let point = at(index as f64 / (count - 1.0) * duration_ms)?;
            if !point.x.is_finite() || !point.y.is_finite() {
                return Err(JsValue::from_str(
                    "Animated layout produced a non-finite keyframe",
                ));
            }
            points.push(point);
        }
        Ok(Self {
            duration_ms,
            points: points.into(),
        })
    }

    pub(super) fn at(&self, elapsed: f64) -> Point {
        let position =
            (elapsed / self.duration_ms).clamp(0.0, 1.0) * (self.points.len() - 1) as f64;
        let index = (position.floor() as usize).min(self.points.len() - 2);
        let before = self.points[index];
        before + (self.points[index + 1] - before).times(position - index as f64)
    }

    fn frames(&self, property: &str, value: impl Fn(Point) -> String) -> Result<Array, JsValue> {
        let frames = Array::new();
        for (index, point) in self.points.iter().copied().enumerate() {
            let frame = Object::new();
            let offset = index as f64 / (self.points.len() - 1) as f64;
            set(&frame, "offset", &offset.into())?;
            set(&frame, property, &value(point).into())?;
            frames.push(&frame);
        }
        Ok(frames)
    }

    // A release spring can overshoot or momentarily reverse. Choose the
    // occurrence of an extent nearest the native clock, not an arbitrary root.
    fn time_for_extent(&self, extent: f64, current: f64) -> f64 {
        let step = self.duration_ms / (self.points.len() - 1) as f64;
        let mut best = (f64::INFINITY, f64::INFINITY, current);
        for (index, pair) in self.points.windows(2).enumerate() {
            let start = index as f64 * step;
            let delta = pair[1].x - pair[0].x;
            let fraction = if delta == 0.0 {
                ((current - start) / step).clamp(0.0, 1.0)
            } else {
                ((extent - pair[0].x) / delta).clamp(0.0, 1.0)
            };
            let time = start + step * fraction;
            let difference = (extent - (pair[0].x + fraction * delta)).abs();
            let distance = (current - time).abs();
            if difference + 1e-7 < best.0
                || ((difference - best.0).abs() <= 1e-7 && distance < best.1)
            {
                best = (difference, distance, time);
            }
        }
        best.2
    }
}

pub(super) enum Paint {
    Translate {
        scale: Point,
    },
    Clip {
        axes: Axes,
        edge: LayoutEdge,
        extent: f64,
        hold: Option<ExtentHold>,
    },
    Fade {
        extent: f64,
        easing: String,
    },
}

impl Paint {
    fn kind(&self) -> Kind {
        match self {
            Self::Translate { .. } => Kind::Translate,
            Self::Clip { .. } | Self::Fade { .. } => Kind::Pane,
        }
    }

    fn frames(&self, samples: &Samples) -> Result<Array, JsValue> {
        match self {
            Self::Translate { .. } => {
                samples.frames("translate", |point| format!("{}px {}px", point.x, point.y))
            }
            Self::Clip {
                axes, edge, extent, ..
            } => samples.frames("clipPath", |point| axes.clip(*edge, extent - point.x)),
            Self::Fade { .. } => {
                let frames = Array::new();
                for value in [0.0, 1.0] {
                    let frame = Object::new();
                    set(&frame, "opacity", &value.into())?;
                    frames.push(&frame);
                }
                Ok(frames)
            }
        }
    }
}

/// An element's lease is a realm object, not a Rust pointer. Another WASM
/// copy can sample the same native animation and call the lease's owner to
/// release it, even though the owner's hold and listener live in another heap.
#[derive(Clone)]
pub(super) struct Motion {
    element: Element,
    kind: Kind,
    record: Object,
}

impl Motion {
    pub(super) fn of(element: &Element, kind: Kind) -> Option<Self> {
        let record = kind.registry().get_checked(element)?;
        Some(Self {
            element: element.clone(),
            kind,
            record,
        })
    }

    pub(super) fn play(
        view: &Window,
        element: &Element,
        start: f64,
        samples: Samples,
        paint: Paint,
    ) -> Result<Self, JsValue> {
        let kind = paint.kind();
        let frames = paint.frames(&samples)?;
        let options = Object::new();
        set(&options, "duration", &samples.duration_ms.into())?;
        set(&options, "fill", &"both".into())?;
        set(&options, "composite", &"replace".into())?;
        if let Paint::Fade { easing, .. } = &paint {
            set(&options, "easing", &easing.as_str().into())?;
        }
        if let Some(previous) = Self::of(element, kind) {
            previous.release()?;
        }
        let animation =
            method(element.as_ref(), "animate")?.call2(element.as_ref(), &frames, &options)?;
        let active = Rc::new(Active {
            view: view.clone(),
            element: element.clone(),
            kind,
            animation,
            is_released: Cell::new(false),
            listener: RefCell::new(None),
            presented: RefCell::new(None),
            hold: RefCell::new(None),
        });
        let result = Self::install(&active, samples, paint, start);
        if result.is_err() {
            let _ = active.release();
        }
        result
    }

    fn install(
        active: &Rc<Active>,
        samples: Samples,
        paint: Paint,
        start: f64,
    ) -> Result<Self, JsValue> {
        let record = Object::new();
        let scale = match paint {
            Paint::Translate { scale } => Some(scale),
            Paint::Clip { extent, hold, .. } => {
                *active.hold.borrow_mut() = hold;
                set(&record, "box", &extent.into())?;
                let curve = samples.clone();
                let seek =
                    Closure::<dyn Fn(f64, f64) -> f64>::own_aborting(move |extent, current| {
                        curve.time_for_extent(extent, current)
                    });
                set(&record, "extentTime", &seek.into_js_value())?;
                None
            }
            Paint::Fade { extent, .. } => {
                set(&record, "box", &extent.into())?;
                None
            }
        };
        let weak = Rc::downgrade(active);
        let listener = Closure::<dyn FnMut(Event) -> Result<(), JsValue>>::own_aborting(
            move |event: Event| {
                if let Some(active) = weak.upgrade()
                    && (event.type_() != "finish"
                        || get(&active.animation, "playState")?.as_string().as_deref()
                            == Some("finished"))
                {
                    active.release()?;
                }
                Ok(())
            },
        );
        *active.listener.borrow_mut() = Some(listener);
        let target: &EventTarget = active.animation.unchecked_ref();
        if let Some(listener) = active.listener.borrow().as_ref() {
            for event in END_EVENTS {
                target.add_event_listener_with_callback(
                    event,
                    listener.as_js_value().unchecked_ref(),
                )?;
            }
        }
        set(&active.animation, "startTime", &start.into())?;
        set(&record, "animation", &active.animation)?;
        set(&record, "duration", &samples.duration_ms.into())?;
        let sample_curve = samples.clone();
        let sample = Closure::<dyn Fn(f64) -> Array>::own_aborting(move |elapsed| {
            array(sample_curve.at(elapsed))
        });
        set(&record, "sample", &sample.into_js_value())?;
        let owner = active.clone();
        let release =
            Closure::<dyn Fn() -> Result<(), JsValue>>::own_aborting(move || owner.release());
        set(&record, "release", &release.into_js_value())?;
        active.kind.registry().set(&active.element, &record);
        if let Some(scale) = scale
            && active.element.closest("[inert]")?.is_none()
            && active.element.dyn_ref::<HtmlElement>().is_some()
        {
            let owner = active.clone();
            defer_presented(&active.view, move || owner.present(samples, scale));
        }
        Ok(Self {
            element: active.element.clone(),
            kind: active.kind,
            record,
        })
    }

    pub(super) fn is_current(&self) -> bool {
        self.kind
            .registry()
            .get_checked(&self.element)
            .is_some_and(|current| Object::is(&current, &self.record))
    }

    pub(super) fn is_current_pane(&self) -> bool {
        matches!(self.kind, Kind::Pane) && self.is_current()
    }

    fn animation(&self) -> Result<JsValue, JsValue> {
        get(&self.record, "animation")
    }

    pub(super) fn current_time(&self) -> Result<f64, JsValue> {
        current_time(&self.animation()?)
    }

    pub(super) fn duration(&self) -> Result<f64, JsValue> {
        number(&self.record, "duration")
    }

    pub(super) fn has_extent_curve(&self) -> Result<bool, JsValue> {
        Ok(!get(&self.record, "extentTime")?.is_undefined())
    }

    pub(super) fn box_extent(&self) -> Result<f64, JsValue> {
        number(&self.record, "box")
    }

    pub(super) fn time_for_extent(&self, extent: f64) -> Result<Option<f64>, JsValue> {
        let seek = get(&self.record, "extentTime")?;
        if seek.is_undefined() {
            return Ok(None);
        }
        let seek: Function = seek.dyn_into()?;
        let elapsed = self.current_time()?;
        Ok(seek
            .call2(&self.record, &extent.into(), &elapsed.into())?
            .as_f64())
    }

    pub(super) fn offset(&self, elapsed: f64) -> Result<Point, JsValue> {
        let parts = method(&self.record, "sample")?.call1(&self.record, &elapsed.into())?;
        Ok(Point {
            x: number(&parts, "0")?,
            y: number(&parts, "1")?,
        })
    }

    pub(super) fn pause(&self, elapsed: f64) -> Result<(), JsValue> {
        let animation = self.animation()?;
        method(&animation, "pause")?.call0(&animation)?;
        set(&animation, "currentTime", &elapsed.into())
    }

    pub(super) fn seek(&self, elapsed: f64) -> Result<(), JsValue> {
        set(&self.animation()?, "currentTime", &elapsed.into())
    }

    pub(super) fn resume(&self, start: f64) -> Result<(), JsValue> {
        let animation = self.animation()?;
        method(&animation, "play")?.call0(&animation)?;
        set(&animation, "startTime", &start.into())
    }

    pub(super) fn release(&self) -> Result<(), JsValue> {
        method(&self.record, "release")?
            .call0(&self.record)
            .map(|_| ())
    }
}

fn current_time(animation: &JsValue) -> Result<f64, JsValue> {
    number(animation, "currentTime").map(|elapsed| elapsed.max(0.0))
}

fn array(point: Point) -> Array {
    Array::of2(&point.x.into(), &point.y.into())
}

const END_EVENTS: [&str; 3] = ["finish", "cancel", "remove"];
type EndListener = Closure<dyn FnMut(Event) -> Result<(), JsValue>>;

struct Active {
    view: Window,
    element: Element,
    kind: Kind,
    animation: JsValue,
    is_released: Cell<bool>,
    listener: RefCell<Option<EndListener>>,
    hold: RefCell<Option<ExtentHold>>,
    presented: RefCell<Option<PresentedOffset>>,
}

impl Active {
    fn release(&self) -> Result<(), JsValue> {
        if self.is_released.replace(true) {
            return Ok(());
        }
        let registry = self.kind.registry();
        if registry.get_checked(&self.element).is_some_and(|record| {
            get(&record, "animation").is_ok_and(|animation| Object::is(&animation, &self.animation))
        }) {
            registry.delete(&self.element);
        }
        let mut result = Ok(());
        let listener = self.listener.borrow_mut().take();
        if let Some(listener) = listener {
            let target: &EventTarget = self.animation.unchecked_ref();
            for event in END_EVENTS {
                result = result.and(target.remove_event_listener_with_callback(
                    event,
                    listener.as_js_value().unchecked_ref(),
                ));
            }
        }
        let cancel = method(&self.animation, "cancel")
            .and_then(|cancel| cancel.call0(&self.animation))
            .map(|_| ());
        result = result.and(cancel);
        let hold = self.hold.borrow_mut().take();
        if let Some(mut hold) = hold {
            result = result.and(hold.restore());
        }
        let presented = self.presented.borrow_mut().take();
        if let Some(presented) = presented {
            let element = self.element.clone().unchecked_into::<HtmlElement>();
            let token = self.animation.clone();
            defer_presented(&self.view, move || {
                PRESENTED.with(|owners| {
                    if owners
                        .get_checked(&element)
                        .is_some_and(|owner| Object::is(&owner, &token))
                    {
                        owners.delete(&element);
                        clear_presented_resolve(&element);
                    }
                });
                drop(presented);
            });
        }
        result
    }

    fn present(self: &Rc<Self>, samples: Samples, scale: Point) {
        if self.is_released.get() || !self.element.is_connected() {
            return;
        }
        let Some(elapsed) = presented_time(&self.view, &self.animation, None) else {
            return;
        };
        let element = self.element.clone().unchecked_into::<HtmlElement>();
        PRESENTED.with(|owners| owners.set(&self.element, self.animation.unchecked_ref()));
        let hit_tested = Rc::new(Cell::new(samples.at(elapsed).scaled(scale)));
        let baseline = hit_tested.clone();
        let owner = Rc::downgrade(self);
        let resolve_owner = owner.clone();
        let curve = samples.clone();
        let registration = register_presented_offset(
            self.element.clone(),
            move |time| {
                let Some(active) = owner.upgrade().filter(|active| !active.is_released.get())
                else {
                    return array(Point::default());
                };
                let elapsed = presented_time(&active.view, &active.animation, time.as_f64());
                match elapsed {
                    Some(elapsed) => array(curve.at(elapsed).scaled(scale) - baseline.get()),
                    _ => array(Point::default()),
                }
            },
            move || {
                if let Some(active) = resolve_owner
                    .upgrade()
                    .filter(|active| !active.is_released.get())
                    && let Some(elapsed) = presented_time(&active.view, &active.animation, None)
                {
                    write_presented_resolve(&element);
                    hit_tested.set(samples.at(elapsed).scaled(scale));
                }
            },
        );
        *self.presented.borrow_mut() = Some(registration);
    }
}

fn presented_time(view: &Window, animation: &JsValue, time: Option<f64>) -> Option<f64> {
    let play = get(animation, "playState").ok()?.as_string()?;
    match play.as_str() {
        "idle" => None,
        "running" | "finished" => {
            // Hit testing needs compositor time even when the document's last
            // frame is stale. Layout measurements still use currentTime.
            let time = time.or_else(|| performance_now(view).ok())?;
            let start = number(animation, "startTime").ok();
            let rate = number(animation, "playbackRate").ok();
            start
                .zip(rate)
                .map(|(start, rate)| (time - start) * rate)
                .or_else(|| current_time(animation).ok())
        }
        _ => current_time(animation).ok(),
    }
}

// Native animation and reported extents are installed synchronously. Only
// hit-test publication waits: a watcher can call back into a resize controller
// which is still mutably borrowed by measure/animate/land. Queue both adds and
// removes across copies and notify once, after all the registrations are set.
fn defer_presented(view: &Window, apply: impl FnOnce() + 'static) {
    let operation = Closure::<dyn FnMut()>::once_aborting(apply).into_js_value();
    let is_first = PRESENTATION_QUEUE.with(|queue| queue.push(&operation) == 1);
    if is_first {
        let flush = Closure::<dyn FnMut()>::once_aborting(|| {
            let operations = PRESENTATION_QUEUE.with(|queue| {
                let operations = queue.slice(0, queue.length());
                queue.set_length(0);
                operations
            });
            batch_presented(|| {
                for operation in operations.iter().map(JsCast::unchecked_into::<Function>) {
                    let _ = operation.call0(&JsValue::UNDEFINED);
                }
            });
        })
        .into_js_value();
        view.queue_microtask(flush.unchecked_ref());
    }
}
