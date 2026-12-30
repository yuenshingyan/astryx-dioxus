//! Browser lifecycle for the canonical motion model. The public factory and the fixture use this engine.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Function, Reflect};
use web_sys::{Document, Event, HtmlElement, Window};

use super::super::frame_block::{LATE_START_MS, call_time, frame_time};
#[cfg(feature = "motion-internals")]
use super::super::presentation::custom::CustomChannel;
use super::super::presentation::{
    EffectClock, EffectPlayState, Paint, PaintChannel, RenderPhase, now,
};
use super::super::reduced_motion_plan::{
    CrossfadeRole, ReducedMotionView, Reduction, plan_reduced_motion,
};
use super::super::resolve_motion::resolve_spring;
use super::super::role_value::browser::curve_points;
use super::super::theme_tempo::theme_tempo;
use super::super::uikit::springs::state_change;
use super::super::uikit::timing::{reduced_motion_cross_fade, register_reduced_motion_cross_fade};
use super::{
    Curve, Model, PROPERTY_COUNT, PartialValues, PlayCurve, Property, REST, Track, Values,
};
use crate::private_attributes::reduced_motion::theme_reduces_motion;

pub const PROMOTION_LINGER_MS: f64 = 500.0;
const LINGER: f64 = PROMOTION_LINGER_MS / 1000.0;
const FRAME: f64 = 1.0 / 60.0;
const OPACITY: usize = Property::Opacity as usize;
const LATE_START: f64 = LATE_START_MS / 1000.0;

thread_local! {
    static TASKS: RefCell<Vec<(Window, Rc<Task>)>> = const { RefCell::new(Vec::new()) };
    static FRAME_DEPTH: Cell<u32> = const { Cell::new(0) };
    static FRAME_NUMBER: Cell<u64> = const { Cell::new(0) };
    static WAITING: RefCell<Vec<(Weak<()>, f64)>> = const { RefCell::new(Vec::new()) };
    static WAITING_READ: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
    static WAITING_READ_ID: Cell<u64> = const { Cell::new(0) };
}

struct Task {
    first: f64,
    ended: Cell<Option<f64>>,
    at: Cell<Option<f64>>,
    next_frame: Cell<bool>,
}

struct Shown {
    track: Option<Track>,
    resting: f64,
    since: f64,
}

struct SpringStart {
    handed_velocity: Option<f64>,
    is_additive: bool,
}

pub type PropertyMask = [bool; PROPERTY_COUNT];
pub type Curves = [Option<PlayCurve>; PROPERTY_COUNT];
pub type Notification = Box<dyn FnOnce()>;
pub type Finished = Box<dyn FnOnce(Result<bool, JsValue>)>;
pub type Started = Box<dyn FnOnce(f64)>;
type Notifications = Vec<Notification>;

#[derive(Clone, Default)]
pub struct MotionEngine {
    shared: Rc<RefCell<State>>,
}

#[derive(Default)]
pub struct EngineOptions {
    pub initial: PartialValues,
    pub base: PartialValues,
    pub pseudo: Option<String>,
    pub clock: Option<Rc<dyn Fn() -> f64>>,
    pub request_frame: Option<Function>,
    #[cfg(feature = "motion-internals")]
    pub custom: Option<Rc<CustomChannel>>,
}

#[derive(Default)]
pub struct CallOptions {
    pub at: Option<f64>,
    pub is_additive: bool,
    pub is_touch_release: bool,
    pub crossfade_as: Option<CrossfadeRole>,
    pub start: StartMode,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum StartMode {
    #[default]
    Automatic,
    Commit,
    NextFrame,
    Presented,
}

pub enum Motion {
    Animate {
        targets: PartialValues,
        velocities: PartialValues,
        spring: Option<JsValue>,
    },
    Play {
        curves: Curves,
        is_decay: bool,
    },
}

pub struct Call {
    pub owner: u64,
    pub tracks: [Option<Track>; PROPERTY_COUNT],
    pub properties: PropertyMask,
}

struct Owner {
    started: Option<Started>,
    finished: Option<Finished>,
    pending: Option<f64>,
    joined: Option<u64>,
    carried_to: Option<u64>,
    names_opacity: bool,
    deferred: Option<DeferredStart>,
    task: Option<Rc<Task>>,
    has_framed: bool,
    made_in_frame: bool,
    created_frame: Option<u64>,
    latest: [Option<f64>; 4],
    released_channels: u8,
    awaiting_channels: u8,
    inherited_starts: Vec<Started>,
}

struct DeferredStart {
    frames: u8,
    channels: u8,
}

struct RestWait {
    properties: PropertyMask,
    notify: Notification,
}

#[derive(Default)]
struct State {
    model: Model,
    paint: Option<Paint>,
    pseudo: Option<String>,
    base: PartialValues,
    clock: Option<Rc<dyn Fn() -> f64>>,
    #[cfg(feature = "motion-internals")]
    custom: Option<Rc<CustomChannel>>,
    timer: Option<Timer>,
    frame_job: Option<FrameJob>,
    request_frame: Option<Function>,
    shown: [Option<Shown>; PROPERTY_COUNT],
    spring_starts: [Option<SpringStart>; PROPERTY_COUNT],
    visibility_watch: Option<VisibilityWatch>,
    waiting_key: Rc<()>,
    held_channels: [Option<f64>; 4],
    owners: HashMap<u64, Owner>,
    rest_waits: Vec<RestWait>,
    next_owner: u64,
    is_headless: bool,
    is_disposed: bool,
    owns_opacity: bool,
    borrowed_opacity: Option<f64>,
    opacity_restore: Option<(u64, f64)>,
    landing_due: Option<(u64, f64)>,
    promotion: u8,
    held_identities: u8,
    demote_at: Option<f64>,
}

struct VisibilityWatch {
    pages: Vec<Document>,
    callback: Closure<dyn FnMut(Event)>,
}

impl Drop for VisibilityWatch {
    fn drop(&mut self) {
        for page in &self.pages {
            let _ = page.remove_event_listener_with_callback(
                "visibilitychange",
                self.callback.as_ref().unchecked_ref(),
            );
        }
    }
}

struct Timer {
    view: Window,
    id: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}

enum FrameJob {
    Native {
        view: Window,
        id: i32,
        _callback: Closure<dyn FnMut(JsValue)>,
    },
    Custom(Rc<Cell<bool>>),
}

impl Drop for FrameJob {
    fn drop(&mut self) {
        match self {
            Self::Native { view, id, .. } => {
                let _ = view.cancel_animation_frame(*id);
            }
            Self::Custom(is_active) => is_active.set(false),
        }
    }
}

impl MotionEngine {
    pub fn new(element: Option<&HtmlElement>, options: EngineOptions) -> Result<Self, JsValue> {
        let EngineOptions {
            initial,
            base,
            pseudo,
            clock,
            request_frame,
            #[cfg(feature = "motion-internals")]
            custom,
        } = options;
        #[cfg(feature = "motion-internals")]
        if let Some(custom) = &custom {
            custom.register()?;
        }
        let shared = Rc::new(RefCell::new(State {
            pseudo,
            base,
            clock,
            request_frame,
            #[cfg(feature = "motion-internals")]
            custom,
            is_headless: true,
            ..Default::default()
        }));
        let engine = Self { shared };
        engine.attach(element)?;
        engine.set(initial, false)?;
        Ok(engine)
    }

    pub fn attach(&self, element: Option<&HtmlElement>) -> Result<(), JsValue> {
        self.update(|state, time, notifications| {
            if state.is_disposed || state.paint.as_ref().map(Paint::element) == element {
                return Ok(());
            }
            if let Some(paint) = &state.paint {
                state.held_identities = paint.inline_identities()?;
            }
            state.timer = None;
            state.frame_job = None;
            state.forget_shown();
            state.paint = element.cloned().map(|element| {
                #[cfg(feature = "motion-internals")]
                {
                    Paint::new(element, state.pseudo.clone(), state.base)
                        .with_custom(state.custom.clone())
                }
                #[cfg(not(feature = "motion-internals"))]
                {
                    Paint::new(element, state.pseudo.clone(), state.base)
                }
            });
            if !state.is_headless {
                state.settle_all(true, time, notifications);
                state.model = Model::default();
                state.owns_opacity = false;
                state.borrowed_opacity = None;
                state.opacity_restore = None;
                state.landing_due = None;
            }
            state.promotion = 0;
            state.demote_at = None;
            if state.paint.is_none() {
                return Ok(());
            }
            let mask = std::mem::take(&mut state.held_identities);
            let mask = mask
                | Property::ALL
                    .into_iter()
                    .filter(|property| {
                        let i = property.index();
                        state.model.resting[i] != REST[i] || state.model.tracks[i].is_some()
                    })
                    .fold(0, |mask, property| mask | paint_mask(property));
            state.render(mask, time, false)
        })
    }

    pub fn element(&self) -> Option<HtmlElement> {
        self.shared
            .borrow()
            .paint
            .as_ref()
            .map(|paint| paint.element().clone())
    }

    pub fn snapshot(&self, is_velocity: bool) -> Values {
        let mut notifications = Vec::new();
        let values = {
            let mut state = self.shared.borrow_mut();
            let time = state.now();
            state.sync_starts(&mut notifications);
            Property::ALL.map(|property| {
                let (value, velocity) = state.sample(property, time);
                if is_velocity { velocity } else { value }
            })
        };
        notify(notifications);
        values
    }

    pub fn sample(&self, property: Property, at: Option<f64>) -> (f64, f64) {
        let mut notifications = Vec::new();
        let value = {
            let mut state = self.shared.borrow_mut();
            let time = state.now();
            state.sync_starts(&mut notifications);
            state.sample_at(property, at.unwrap_or(time), at.is_none())
        };
        notify(notifications);
        value
    }

    pub fn set(&self, values: PartialValues, should_promote: bool) -> Result<(), JsValue> {
        self.update(|state, time, notifications| {
            if !state.is_active() {
                return Ok(());
            }
            state.flush_deferred(time)?;
            let mut mask = 0;
            for property in Property::ALL {
                if let Some(value) = values[property.index()].filter(|value| value.is_finite()) {
                    if property == Property::Opacity {
                        mask |= state.land_pending_travel(time, notifications);
                        state.claim_opacity();
                    }
                    state.replace(property, value, None, time, notifications);
                    mask |= paint_mask(property);
                }
            }
            state.commit(mask, time, false, should_promote)
        })
    }

    pub fn start(
        &self,
        motion: Motion,
        options: CallOptions,
        started: Started,
        finished: Finished,
    ) -> Result<Call, JsValue> {
        self.update(|state, time, notifications| {
            let owner = state.next_owner;
            state.next_owner += 1;
            let call = Call {
                owner,
                tracks: Default::default(),
                properties: [false; PROPERTY_COUNT],
            };
            if !state.is_active() {
                notifications.push(Box::new(move || {
                    started(time);
                    finished(Ok(true));
                }));
                return Ok(call);
            }
            if options.start != StartMode::Presented || options.at.is_some() {
                state.flush_deferred(time)?;
            }
            let origin = options
                .at
                .unwrap_or_else(|| call_time(state.window(), time));
            state.owners.insert(
                owner,
                Owner {
                    started: Some(started),
                    finished: Some(finished),
                    pending: None,
                    joined: None,
                    carried_to: None,
                    names_opacity: false,
                    deferred: None,
                    task: None,
                    has_framed: false,
                    made_in_frame: FRAME_DEPTH.get() > 0,
                    created_frame: (FRAME_DEPTH.get() > 0).then(|| FRAME_NUMBER.get()),
                    latest: [None; 4],
                    released_channels: 0,
                    awaiting_channels: 0,
                    inherited_starts: Vec::new(),
                },
            );
            let result = state.start(motion, options, call, origin, notifications);
            if let Err(error) = &result {
                state.settle(owner, Err(error.clone()), time, notifications);
            }
            result
        })
    }

    pub fn stop(&self, properties: PropertyMask, owner: Option<u64>) -> Result<(), JsValue> {
        self.update(|state, time, notifications| {
            state.flush_deferred(time)?;
            state.stop(properties, owner, time, notifications)
        })
    }

    pub fn rebase(
        &self,
        deltas: PartialValues,
        towards: PartialValues,
        at: Option<f64>,
    ) -> Result<(), JsValue> {
        self.update(|state, now, _| {
            if !state.is_active() {
                return Ok(());
            }
            state.flush_deferred(now)?;
            let time = at.unwrap_or(now);
            let mut mask = 0;
            for property in Property::ALL {
                let i = property.index();
                let Some(delta) = deltas[i].filter(|delta| delta.is_finite() && *delta != 0.0)
                else {
                    continue;
                };
                if let Some(entry) = &mut state.shown[i] {
                    entry.resting += delta;
                    if let Some(track) = entry.track.take() {
                        let to = track.target + delta;
                        entry.track = Some(track.rebase(property, time, delta, Some(to)));
                    }
                }
                if let Some(mut track) = state.model.tracks[i].take() {
                    if at.is_none()
                        && let Some(paused_at) = state
                            .paint
                            .as_ref()
                            .and_then(|paint| paint.paused_sample_time(property, &track))
                    {
                        // Rebase the frame from the frozen pose, not elapsed wall time.
                        track.shift_start(time - paused_at);
                    }
                    let sample_at = state
                        .pending_clock(property, &track)
                        .and_then(|(owner, origin)| {
                            owner.latest[clock_channel(property, &track) as usize]
                                .map(|latest| origin + time - latest)
                        })
                        .unwrap_or(time);
                    let track = track.rebase(property, sample_at, delta, towards[i]);
                    state.model.resting[i] = track.target;
                    state.model.tracks[i] = Some(track);
                } else {
                    state.model.resting[i] += delta;
                }
                mask |= paint_mask(property);
            }
            let held = PaintChannel::ALL
                .into_iter()
                .filter(|channel| state.held_channels[*channel as usize].is_some())
                .fold(0, |mask, channel| mask | channel.flag());
            state.render(mask & !held, now, false)?;
            if mask & held != 0 {
                let mut shown = Model {
                    resting: state.model.resting,
                    tracks: state.model.tracks.clone(),
                };
                for property in Property::ALL {
                    let i = property.index();
                    if let Some(entry) = &state.shown[i] {
                        shown.resting[i] = entry.resting;
                        shown.tracks[i] = entry.track.clone();
                    }
                }
                if let Some(paint) = &mut state.paint {
                    paint.render(&shown, mask & held, now, false)?;
                }
            }
            Ok(())
        })
    }

    pub fn at_rest(&self, properties: PropertyMask, notify: Notification) -> Result<(), JsValue> {
        self.update(|state, time, notifications| {
            state.rest_waits.push(RestWait { properties, notify });
            state.settle_rest_waits(time, notifications);
            Ok(())
        })
    }

    pub fn reduced_motion(&self) -> Reduction {
        self.shared.borrow().reduction(false)
    }

    pub fn dispose(&self, should_freeze: bool) -> Result<(), JsValue> {
        self.update(|state, time, notifications| {
            let result = if should_freeze {
                state.stop([true; PROPERTY_COUNT], None, time, notifications)
            } else {
                state.finish_landings(time)
            };
            state.settle_all(false, time, notifications);
            notifications.extend(state.rest_waits.drain(..).map(|wait| wait.notify));
            state.model.tracks = Default::default();
            state.forget_shown();
            state.timer = None;
            state.frame_job = None;
            state.paint = None;
            state.is_disposed = should_freeze;
            result
        })
    }

    fn update<T>(
        &self,
        apply: impl FnOnce(&mut State, f64, &mut Notifications) -> Result<T, JsValue>,
    ) -> Result<T, JsValue> {
        let mut notifications = Vec::new();
        let result = {
            let mut state = self.shared.borrow_mut();
            let time = state.now();
            let result = state
                .refresh(time, &mut notifications)
                .and_then(|()| apply(&mut state, time, &mut notifications));
            match schedule(&self.shared, &mut state, time)
                .and_then(|()| schedule_frame(&self.shared, &mut state))
            {
                Ok(()) => result,
                Err(error) => {
                    state.fail_all(&error, time, &mut notifications);
                    Err(error)
                }
            }
        };
        notify(notifications);
        result
    }
}

impl State {
    fn window(&self) -> Option<Window> {
        self.paint.as_ref().and_then(Paint::window)
    }

    fn now(&self) -> f64 {
        self.clock
            .as_ref()
            .map_or_else(|| now(self.window().as_ref()), |clock| clock())
    }

    fn timeline_time(&self) -> Option<f64> {
        let page = web_sys::window().or_else(|| self.window())?.document()?;
        let timeline = Reflect::get(page.as_ref(), &JsValue::from_str("timeline")).ok()?;
        Reflect::get(&timeline, &JsValue::from_str("currentTime"))
            .ok()?
            .as_f64()
            .map(|time| time / 1000.0)
    }

    fn is_active(&self) -> bool {
        !self.is_disposed && (self.paint.is_some() || self.is_headless)
    }

    fn native_channels(&self, owner: u64) -> u8 {
        let released = self
            .owners
            .get(&owner)
            .map_or(0, |owner| owner.released_channels);
        Property::ALL
            .into_iter()
            .filter(|property| {
                released & paint_mask(*property) == 0
                    && self.model.tracks[property.index()]
                        .as_ref()
                        .is_some_and(|track| track.clock_owner == owner && !track.is_jump())
            })
            .fold(0, |mask, property| mask | paint_mask(property))
    }

    fn pending_clock(&self, property: Property, track: &Track) -> Option<(&Owner, f64)> {
        let owner = self.owners.get(&track.clock_owner)?;
        let channel = clock_channel(property, track);
        (owner.released_channels & channel.flag() == 0)
            .then_some(owner)
            .and_then(|owner| owner.pending.map(|origin| (owner, origin)))
    }

    fn dated_track(&self, property: Property) -> Option<Track> {
        let mut track = self.model.tracks[property.index()].clone()?;
        if let Some((owner, origin)) = self.pending_clock(property, &track)
            && let Some(latest) = owner.latest[clock_channel(property, &track) as usize]
        {
            track.shift_start(latest - origin);
        }
        Some(track)
    }

    fn end_of(&self, property: Property, track: &Track) -> f64 {
        self.pending_clock(property, track)
            .and_then(|(owner, origin)| {
                owner.latest[clock_channel(property, track) as usize]
                    .map(|latest| track.end() + latest - origin)
            })
            .unwrap_or_else(|| track.end())
    }

    fn is_page_hidden(&self) -> bool {
        self.window()
            .and_then(|view| view.document())
            .is_some_and(|page| page.hidden())
            || (self.request_frame.is_none()
                && web_sys::window()
                    .and_then(|view| view.document())
                    .is_some_and(|page| page.hidden()))
    }

    fn sync_waiting(&self) {
        let first = self
            .shown
            .iter()
            .flatten()
            .map(|entry| entry.since)
            .reduce(f64::min);
        let key = Rc::downgrade(&self.waiting_key);
        WAITING.with_borrow_mut(|waiting| {
            waiting.retain(|(owner, _)| owner.strong_count() > 0 && !owner.ptr_eq(&key));
            if let Some(first) = first {
                waiting.push((key, first));
            }
        });
    }

    fn forget_shown(&mut self) {
        self.shown = Default::default();
        self.sync_waiting();
        self.held_channels = Default::default();
        self.visibility_watch = None;
    }

    fn mark_task(&self, time: f64, next_frame: bool) -> Option<Rc<Task>> {
        let view = web_sys::window().or_else(|| self.window())?;
        let task = TASKS.with_borrow_mut(|tasks| {
            if let Some((_, task)) = tasks.iter().find(|(window, _)| *window == view) {
                return task.clone();
            }
            let task = Rc::new(Task {
                first: time,
                ended: Cell::new(None),
                at: Cell::new(None),
                next_frame: Cell::new(false),
            });
            tasks.push((view.clone(), task.clone()));
            let closing = task.clone();
            let window = view.clone();
            let clock = self.clock.clone();
            let close = Closure::once_into_js(move || {
                closing.ended.set(Some(
                    clock
                        .as_ref()
                        .map_or_else(|| now(Some(&window)), |clock| clock()),
                ));
                TASKS.with_borrow_mut(|tasks| {
                    tasks.retain(|(_, task)| !Rc::ptr_eq(task, &closing));
                });
            });
            view.queue_microtask(close.unchecked_ref());
            task
        });
        if next_frame {
            task.next_frame.set(true);
        }
        Some(task)
    }

    fn flush_waiting(
        &mut self,
        time: f64,
        is_frame: bool,
        frame: Option<f64>,
    ) -> Result<(), JsValue> {
        let channels = std::mem::take(&mut self.held_channels);
        let shown = std::mem::take(&mut self.shown);
        let first = shown
            .iter()
            .flatten()
            .map(|entry| entry.since)
            .reduce(f64::min);
        let mut should_clear_read = false;
        let first = first.map(|own| {
            if !is_frame {
                return own;
            }
            if let Some((read_frame, first)) = WAITING_READ.get()
                && Some(read_frame) == frame
            {
                return first.min(own);
            }
            let first = WAITING.with_borrow_mut(|waiting| {
                let first = waiting
                    .iter()
                    .filter(|(owner, _)| owner.strong_count() > 0)
                    .map(|(_, first)| *first)
                    .fold(own, f64::min);
                waiting.clear();
                first
            });
            WAITING_READ.set(frame.map(|frame| (frame, first)));
            should_clear_read = frame.is_some();
            first
        });
        if should_clear_read && let Some(view) = web_sys::window().or_else(|| self.window()) {
            let id = WAITING_READ_ID.get().wrapping_add(1);
            WAITING_READ_ID.set(id);
            let clear = Closure::once_into_js(move || {
                if WAITING_READ_ID.get() == id {
                    WAITING_READ.set(None);
                }
            });
            view.set_timeout_with_callback_and_timeout_and_arguments_0(clear.unchecked_ref(), 0)?;
        }
        self.sync_waiting();
        let is_late = is_frame && first.is_some_and(|first| time - first > LATE_START);
        let mut restarted = 0;
        if is_late {
            for property in Property::ALL {
                let i = property.index();
                let Some(entry) = &shown[i] else { continue };
                let Some(track) = self.model.tracks[i].as_ref() else {
                    continue;
                };
                let Some(spring) = track.spring else { continue };
                if track.is_fade() || self.pending_clock(property, track).is_some() {
                    continue;
                }
                let (value, velocity) = entry
                    .track
                    .as_ref()
                    .map_or((entry.resting, 0.0), |track| track.sample(time, false));
                let start = self.spring_starts[i].as_ref();
                let velocity = start
                    .and_then(|start| start.handed_velocity)
                    .unwrap_or_else(|| {
                        if entry.track.is_none() {
                            track.sample(track.origin(), false).1
                        } else {
                            velocity
                        }
                    });
                let mut next = Track::spring(
                    track.owner,
                    time,
                    spring,
                    property,
                    value,
                    track.target,
                    velocity,
                );
                if start.is_some_and(|start| start.is_additive)
                    && let Some(old) = &entry.track
                {
                    next = Track::spring(
                        track.owner,
                        time,
                        spring,
                        property,
                        old.target,
                        track.target,
                        0.0,
                    )
                    .additive(old.clone());
                }
                self.model.tracks[i] = Some(next);
                restarted |= paint_mask(property);
            }
        }
        self.commit(restarted, time, false, true)?;
        for channel in PaintChannel::ALL {
            if restarted & channel.flag() == 0
                && let Some(origin) = channels[channel as usize]
            {
                self.commit(channel.flag(), origin, false, true)?;
            }
        }
        Ok(())
    }

    fn flush_deferred(&mut self, time: f64) -> Result<(), JsValue> {
        for owner in self.owners.values_mut() {
            if let Some(deferred) = &mut owner.deferred {
                deferred.frames = 0;
            }
        }
        self.commit_deferred(time)
    }

    fn commit_deferred(&mut self, time: f64) -> Result<(), JsValue> {
        let mut ready: Vec<_> = self
            .owners
            .iter_mut()
            .filter_map(|(id, owner)| {
                let origin = owner.pending?;
                if owner.deferred.as_ref()?.frames > 0 {
                    return None;
                }
                let deferred = owner.deferred.take()?;
                owner.pending = Some(time);
                Some((*id, origin, deferred.channels))
            })
            .collect();
        ready.sort_unstable_by_key(|(id, _, _)| *id);
        let mut channels = 0;
        for (id, origin, mask) in ready {
            let task = self.mark_task(time, false);
            if let Some(owner) = self.owners.get_mut(&id) {
                owner.task = task;
                owner.made_in_frame = FRAME_DEPTH.get() > 0;
                owner.created_frame = (FRAME_DEPTH.get() > 0).then(|| FRAME_NUMBER.get());
            }
            self.shift_clock(id, time - origin);
            channels |= mask;
        }
        self.commit(channels, time, true, true)
    }

    fn on_frame(&mut self, time: f64, frame: Option<f64>) -> Result<(), JsValue> {
        self.flush_waiting(time, true, frame)?;
        for owner in self.owners.values_mut() {
            if let Some(deferred) = &mut owner.deferred {
                deferred.frames = deferred.frames.saturating_sub(1);
            }
        }
        self.commit_deferred(time)?;
        let mut next_frame = Vec::new();
        for (id, owner) in &mut self.owners {
            if owner.pending.is_some()
                && !owner.has_framed
                && owner.deferred.is_none()
                && owner.created_frame != Some(FRAME_NUMBER.get())
            {
                let is_next_frame = owner
                    .task
                    .as_ref()
                    .is_some_and(|task| task.next_frame.get());
                let first = owner.task.as_ref().map_or(time, |task| task.first);
                if !owner.made_in_frame && (is_next_frame || time - first <= LATE_START) {
                    next_frame.push(*id);
                }
                owner.has_framed = true;
                owner.awaiting_channels |= PaintChannel::ALL
                    .into_iter()
                    .fold(0, |mask, channel| mask | channel.flag());
            }
        }
        if let Some(paint) = &self.paint {
            for id in next_frame {
                let channels = self.native_channels(id);
                let channels = PaintChannel::ALL
                    .into_iter()
                    .filter(|channel| {
                        channels & channel.flag() != 0
                            && paint.effect_clock(*channel).is_some_and(|clock| {
                                clock.state == Some(EffectPlayState::Running)
                                    && should_set_start(clock, false)
                            })
                    })
                    .fold(0, |mask, channel| mask | channel.flag());
                paint.start_pending_on_frame(channels, time)?;
            }
            for (id, owner) in &mut self.owners {
                if owner.pending.is_none() || owner.deferred.is_some() {
                    continue;
                }
                for channel in PaintChannel::ALL {
                    if owner.released_channels & channel.flag() != 0 {
                        continue;
                    }
                    if owner.awaiting_channels & channel.flag() != 0
                        && self.model.tracks.iter().enumerate().any(|(i, track)| {
                            track.as_ref().is_some_and(|track| {
                                track.clock_owner == *id
                                    && clock_channel(Property::ALL[i], track) == channel
                            })
                        })
                        && paint.effect_clock(channel).is_some_and(|clock| {
                            clock.start.is_none() && clock.state == Some(EffectPlayState::Running)
                        })
                    {
                        owner.latest[channel as usize] = Some(time);
                    }
                }
                owner.awaiting_channels = 0;
            }
        }
        Ok(())
    }

    fn sync_starts(&mut self, notifications: &mut Notifications) {
        let starts: Vec<_> = self
            .owners
            .iter()
            .filter_map(|(id, owner)| {
                if owner.deferred.is_some()
                    || (FRAME_DEPTH.get() == 0
                        && owner
                            .task
                            .as_ref()
                            .is_some_and(|task| task.ended.get().is_none()))
                {
                    return None;
                }
                let origin = owner.pending?;
                let mask = self.native_channels(*id);
                let start = if mask == 0 && owner.carried_to.is_none() {
                    owner.latest.into_iter().flatten().reduce(f64::max)?
                } else {
                    let paint = self.paint.as_ref()?;
                    paint
                        .start_time(mask)
                        .or_else(|| paint.finished_before_start(mask).then_some(origin))?
                };
                Some((*id, origin, start))
            })
            .collect();
        for (id, origin, mut start) in starts {
            let time = self.now();
            let mask = self.native_channels(id);
            let timeline = self.timeline_time();
            let corrected = self.owners.get(&id).and_then(|owner| {
                let timeline = timeline?;
                let task = owner.task.as_ref()?;
                let ended = if task.next_frame.get() {
                    time
                } else {
                    task.ended.get().unwrap_or(time)
                };
                (!owner.has_framed
                    && start <= task.first + LATE_START
                    && ended - task.first > LATE_START)
                    .then(|| task.at.get().unwrap_or(time.max(timeline)))
                    .filter(|at| *at - start > LATE_START)
            });
            if let Some(at) = corrected {
                if let Some(task) = self.owners.get(&id).and_then(|owner| owner.task.as_ref()) {
                    task.at.set(Some(at));
                }
                start = at;
            }
            self.shift_clock(id, start - origin);
            if let Some(paint) = &self.paint {
                for channel in PaintChannel::ALL {
                    if mask & channel.flag() == 0 {
                        continue;
                    }
                    let Some(clock) = paint.effect_clock(channel) else {
                        continue;
                    };
                    if should_set_start(clock, corrected.is_some())
                        && let Err(error) = paint.set_effect_start(channel, start)
                    {
                        self.fail_all(&error, time, notifications);
                        return;
                    }
                }
            }
            for (&owner_id, owner) in &mut self.owners {
                if owner_id == id || owner.carried_to == Some(id) {
                    owner.pending = None;
                    for started in owner
                        .started
                        .take()
                        .into_iter()
                        .chain(owner.inherited_starts.drain(..))
                    {
                        notifications.push(Box::new(move || started(start)));
                    }
                }
            }
        }
        self.owners.retain(|_, owner| {
            owner.finished.is_some() || owner.pending.is_some() || owner.carried_to.is_some()
        });
    }

    fn shift_clock(&mut self, id: u64, delta: f64) {
        let released = self
            .owners
            .get(&id)
            .map_or(0, |owner| owner.released_channels);
        for property in Property::ALL {
            if let Some(track) = &mut self.model.tracks[property.index()]
                && track.clock_owner == id
                && released & clock_channel(property, track).flag() == 0
            {
                track.shift_start(delta);
            }
        }
        if let Some((owner, due)) = &mut self.landing_due
            && *owner == id
            && released & paint_mask(Property::Opacity) == 0
        {
            *due += delta;
        }
    }

    fn sample(&self, property: Property, time: f64) -> (f64, f64) {
        self.sample_at(property, time, true)
    }

    fn sample_at(&self, property: Property, time: f64, uses_presentation: bool) -> (f64, f64) {
        if let Some(track) = self.model.tracks[property.index()].as_ref() {
            if uses_presentation
                && let Some(paused_at) = self
                    .paint
                    .as_ref()
                    .and_then(|paint| paint.paused_sample_time(property, track))
            {
                return (track.sample(paused_at, false).0, 0.0);
            }
            if track.is_jump() {
                return track.sample(track.origin(), true);
            }
            if self
                .paint
                .as_ref()
                .is_some_and(|paint| paint.is_finished(property))
            {
                return (track.target, 0.0);
            }
            if let Some((owner, origin)) = self.pending_clock(property, track) {
                let latest = owner.latest[PaintChannel::for_property(property) as usize];
                let value = if let Some(latest) = latest {
                    track.sample(origin + (time - latest).max(0.0), false).0
                } else if time <= self.now() {
                    track.sample(track.origin(), false).0
                } else {
                    track.sample(time, false).0
                };
                let sample_at = latest
                    .filter(|latest| time > *latest)
                    .map_or(time, |latest| origin + time - latest);
                return (value, track.sample(sample_at, false).1);
            }
        }
        self.model.sample(property, time, false)
    }

    fn reduction(&self, is_touch_release: bool) -> Reduction {
        let query = |query: &str| {
            self.window()
                .or_else(web_sys::window)
                .and_then(|view| view.match_media(query).ok().flatten())
                .is_some_and(|result| result.matches())
        };
        let is_reduced = query("(prefers-reduced-motion: reduce)")
            || theme_reduces_motion(self.paint.as_ref().map(|paint| paint.element().as_ref()));
        if !is_reduced {
            Reduction::Off
        } else if is_touch_release || query("(pointer: coarse)") {
            Reduction::CrossFade
        } else {
            Reduction::Instant
        }
    }

    fn start(
        &mut self,
        motion: Motion,
        options: CallOptions,
        mut call: Call,
        time: f64,
        notifications: &mut Notifications,
    ) -> Result<Call, JsValue> {
        let reduction = self.reduction(options.is_touch_release);
        let requested_channels = Property::ALL
            .into_iter()
            .filter(|property| {
                let i = property.index();
                match &motion {
                    Motion::Animate { targets, .. } => targets[i].is_some_and(f64::is_finite),
                    Motion::Play { curves, is_decay } => {
                        curves[i].is_some() && (!*is_decay || property.is_translate())
                    }
                }
            })
            .fold(0, |mask, property| mask | paint_mask(property));
        let joined_clock = options.at.and_then(|explicit| {
            Property::ALL
                .into_iter()
                .filter(|property| requested_channels & paint_mask(*property) != 0)
                .filter_map(|property| {
                    let track = self.model.tracks[property.index()].as_ref()?;
                    self.pending_clock(property, track)
                        .map(|(_, origin)| origin)
                        .filter(|origin| explicit <= *origin)
                })
                .reduce(f64::min)
        });
        let provisional = joined_clock.unwrap_or(time);
        let mut mask = 0;
        let mut reduced = [None; PROPERTY_COUNT];
        let active = Property::ALL
            .into_iter()
            .filter(|property| {
                self.model.tracks[property.index()]
                    .as_ref()
                    .is_some_and(|track| {
                        if track.is_jump()
                            || self.end_of(*property, track) <= time
                            || self
                                .pending_clock(*property, track)
                                .is_some_and(|(owner, _)| {
                                    owner.latest[PaintChannel::for_property(*property) as usize]
                                        .is_none()
                                })
                        {
                            return false;
                        }
                        let (value, velocity) = self.sample(*property, time);
                        (value - track.target).abs() > property.tolerance() * 2.0
                            || velocity.abs() > property.tolerance() * 60.0
                    })
            })
            .fold(0, |mask, property| mask | paint_mask(property));
        let waits_for_frame = options.at.is_none()
            && options.start != StartMode::Commit
            && active & requested_channels != 0
            && FRAME_DEPTH.get() == 0
            && !self.is_page_hidden()
            && self.paint.as_ref().is_some_and(Paint::can_animate)
            && !Property::ALL.into_iter().any(|property| {
                requested_channels & paint_mask(property) != 0
                    && self.model.tracks[property.index()]
                        .as_ref()
                        .is_some_and(|track| {
                            self.pending_clock(property, track)
                                .is_some_and(|(owner, _)| {
                                    owner.latest[PaintChannel::for_property(property) as usize]
                                        .is_none()
                                })
                        })
            });
        if waits_for_frame {
            for property in Property::ALL {
                let i = property.index();
                let is_requested = match &motion {
                    Motion::Animate { targets, .. } => targets[i].is_some(),
                    Motion::Play { curves, .. } => curves[i].is_some(),
                };
                if is_requested && self.shown[i].is_none() {
                    self.shown[i] = Some(Shown {
                        track: self.dated_track(property),
                        resting: self.model.resting[i],
                        since: time,
                    });
                }
            }
        }
        self.sync_waiting();
        match motion {
            Motion::Animate {
                targets,
                velocities,
                spring,
            } => {
                if reduction == Reduction::Off {
                    let tempo = || {
                        let computed = self.paint.as_ref().and_then(Paint::element_style);
                        theme_tempo(computed.as_ref())
                    };
                    let spring = if let Some(spring) = spring {
                        resolve_spring(&spring, tempo)
                            .map_err(|error| JsValue::from_str(&error.to_string()))?
                    } else {
                        state_change(tempo())?
                    };
                    for property in Property::ALL {
                        let i = property.index();
                        let Some(to) = targets[i].filter(|value| value.is_finite()) else {
                            continue;
                        };
                        let (from, current) = self.sample(property, time);
                        let handed = velocities[i].filter(|value| value.is_finite());
                        let old = self
                            .dated_track(property)
                            .filter(|track| track.end() > time && !track.is_jump());
                        let track = if let Some(old) =
                            old.filter(|_| options.is_additive && handed.is_none())
                        {
                            Track::spring(call.owner, time, spring, property, old.target, to, 0.0)
                                .additive(old)
                        } else {
                            Track::spring(
                                call.owner,
                                time,
                                spring,
                                property,
                                from,
                                to,
                                handed.unwrap_or(current),
                            )
                        };
                        self.spring_starts[i] = Some(SpringStart {
                            handed_velocity: handed.filter(|velocity| {
                                (*velocity - current).abs() > property.tolerance() * 60.0
                            }),
                            is_additive: options.is_additive && handed.is_none(),
                        });
                        self.start_track(property, track, time, notifications);
                        call.properties[i] = true;
                        mask |= paint_mask(property);
                    }
                } else {
                    reduced = targets.map(|value| value.filter(|value| value.is_finite()));
                }
            }
            Motion::Play { curves, is_decay } => {
                for property in Property::ALL {
                    if is_decay && !property.is_translate() {
                        continue;
                    }
                    let i = property.index();
                    let Some(curve) = curves[i].clone() else {
                        continue;
                    };
                    let should_reduce =
                        reduction != Reduction::Off && (!is_decay || curve.is_transition);
                    let mut track = Track::play(call.owner, time, curve);
                    if should_reduce {
                        reduced[i] = Some(track.target);
                        continue;
                    }
                    if let Some(old) = self.dated_track(property).filter(|track| {
                        options.is_additive && track.end() > time && !track.is_jump()
                    }) {
                        track = track.additive(old);
                    }
                    self.start_track(property, track, time, notifications);
                    call.properties[i] = true;
                    mask |= paint_mask(property);
                }
            }
        }
        if reduced.iter().any(Option::is_some)
            || (reduction != Reduction::Off && options.crossfade_as.is_some())
        {
            mask |= self.reduce(
                reduced,
                &mut call,
                time,
                reduction,
                options.crossfade_as,
                notifications,
            )?;
        }
        let is_browser_start = (options.at.is_none() || joined_clock.is_some())
            && self.paint.as_ref().is_some_and(Paint::can_animate)
            && self.model.tracks.iter().flatten().any(|track| {
                track.owner == call.owner && !track.is_jump() && track.end() > provisional
            })
            && (active & mask == 0 || options.start == StartMode::Commit || joined_clock.is_some())
            && mask != 0;
        if is_browser_start && provisional != time {
            for track in self
                .model
                .tracks
                .iter_mut()
                .flatten()
                .filter(|track| track.clock_owner == call.owner)
            {
                track.shift_start(provisional - time);
            }
            if let Some((owner, due)) = &mut self.landing_due
                && *owner == call.owner
            {
                *due += provisional - time;
            }
        }
        let is_deferred =
            is_browser_start && options.at.is_none() && options.start == StartMode::Presented;
        if waits_for_frame && !is_browser_start {
            for channel in PaintChannel::ALL {
                if mask & channel.flag() != 0 {
                    self.held_channels[channel as usize] = Some(time);
                }
            }
        } else if !is_deferred {
            self.commit(
                mask,
                if is_browser_start {
                    provisional
                } else {
                    self.now().min(time)
                },
                is_browser_start,
                true,
            )?;
        }
        for (i, track) in self.model.tracks.iter().enumerate() {
            call.tracks[i] = track
                .as_ref()
                .filter(|track| track.owner == call.owner)
                .cloned();
        }
        let is_running = self.owns_track(call.owner);
        let task = (is_browser_start && !is_deferred)
            .then(|| self.mark_task(self.now(), options.start == StartMode::NextFrame))
            .flatten();
        if let Some(owner) = self.owners.get_mut(&call.owner) {
            if is_browser_start {
                owner.pending = Some(provisional);
                owner.task = task;
                owner.deferred = is_deferred.then_some(DeferredStart {
                    frames: 2,
                    channels: mask,
                });
            } else if owner.pending.is_none() {
                for started in owner
                    .started
                    .take()
                    .into_iter()
                    .chain(owner.inherited_starts.drain(..))
                {
                    notifications.push(Box::new(move || started(time)));
                }
            }
            if !is_running && owner.joined.is_none() && owner.carried_to.is_none() {
                self.settle(call.owner, Ok(true), time, notifications);
            }
        }
        Ok(call)
    }

    fn start_track(
        &mut self,
        property: Property,
        track: Track,
        time: f64,
        notifications: &mut Notifications,
    ) {
        if property == Property::Opacity {
            self.claim_opacity();
        }
        self.replace(
            property,
            track.target,
            (track.end() > time).then_some(track),
            time,
            notifications,
        );
    }

    fn reduce(
        &mut self,
        target: PartialValues,
        call: &mut Call,
        time: f64,
        reduction: Reduction,
        role: Option<CrossfadeRole>,
        notifications: &mut Notifications,
    ) -> Result<u8, JsValue> {
        let heading = self
            .opacity_restore
            .map(|(_, value)| value)
            .or_else(|| self.model.tracks[OPACITY].as_ref().map(Track::fade_heading))
            .unwrap_or(self.model.resting[OPACITY]);
        let names_opacity = target[OPACITY].is_some();
        let drives_opacity = names_opacity || role.is_some();
        for property in Property::ALL {
            let i = property.index();
            if property != Property::Opacity
                && target[i].is_some()
                && self.model.tracks[i].as_ref().is_some_and(Track::is_jump)
                && let Some(track) = self.model.tracks[i].take()
            {
                self.model.resting[i] = track.sample(track.origin(), true).0;
                self.adopt_clock(track.clock_owner, call.owner, time);
                self.settle(track.owner, Ok(false), time, notifications);
            }
        }
        let has_travel = self.model.tracks.iter().flatten().any(Track::is_jump);
        let mut landed = 0;
        if !has_travel {
            if let Some(track) = self.model.tracks[OPACITY]
                .as_ref()
                .filter(|track| track.is_waiting_dip())
            {
                if drives_opacity {
                    // Only the pending return is replaced; its fade-out remains the on-screen curve.
                    let mut fade = track.clone();
                    if let Curve::Fade { return_to, .. } = &mut fade.curve {
                        *return_to = None;
                    }
                    self.model.tracks[OPACITY] = Some(fade);
                } else if let Curve::Fade {
                    return_to: Some((to, duration)),
                    ..
                } = track.curve
                {
                    let owner = track.owner;
                    let from = self.sample(Property::Opacity, time).0;
                    self.model.resting[OPACITY] = to;
                    self.model.tracks[OPACITY] =
                        Some(reduced_fade(owner, time, duration, from, to, None)?);
                    landed |= paint_mask(Property::Opacity);
                }
                self.landing_due = None;
            }
            if drives_opacity {
                self.opacity_restore = None;
            }
        }
        let opacity_track = self.model.tracks[OPACITY].as_ref();
        let previous_opacity_owner = opacity_track.map(|track| track.owner);
        let values = Property::ALL.map(|property| self.sample(property, time).0);
        let own_opacity = self
            .borrowed_opacity
            .unwrap_or_else(|| self.paint.as_ref().map_or(1.0, Paint::own_opacity));
        let view = ReducedMotionView {
            values,
            opacity_heading: heading,
            own_opacity,
            writes_own_opacity: self
                .paint
                .as_ref()
                .map_or(self.owns_opacity, Paint::writes_own_opacity),
            borrowed_opacity: self.borrowed_opacity,
            has_opacity_curve: opacity_track.is_some(),
            resting_opacity: self.model.resting[OPACITY],
            has_pending_landing: self.opacity_restore.is_some()
                || self.model.tracks.iter().flatten().any(Track::is_jump),
            has_waiting_dip: opacity_track.is_some_and(Track::is_waiting_dip),
        };
        let plan = plan_reduced_motion(&view, target, reduction == Reduction::CrossFade, role);
        if plan.joins {
            if let Some(previous) = previous_opacity_owner {
                let origin = self
                    .owners
                    .get(&previous)
                    .and_then(|owner| owner.pending)
                    .unwrap_or(time);
                self.adopt_clock(previous, call.owner, origin);
                let pending = self.owners.get_mut(&previous).map(|owner| {
                    owner.carried_to = Some(call.owner);
                    (
                        owner.pending.take(),
                        owner.task.clone(),
                        owner.has_framed,
                        owner.latest,
                        owner.released_channels,
                        owner.awaiting_channels,
                        owner.deferred.take(),
                        owner.made_in_frame,
                        owner.created_frame,
                    )
                });
                if let Some(owner) = self.owners.get_mut(&call.owner) {
                    owner.names_opacity = true;
                    if let Some((
                        origin,
                        task,
                        has_framed,
                        latest,
                        released,
                        awaiting,
                        deferred,
                        made_in_frame,
                        created_frame,
                    )) = pending
                    {
                        owner.pending = origin;
                        owner.task = task;
                        owner.has_framed = has_framed;
                        owner.latest = latest;
                        owner.released_channels = released;
                        owner.awaiting_channels = awaiting;
                        owner.deferred = deferred;
                        owner.made_in_frame = made_in_frame;
                        owner.created_frame = created_frame;
                    }
                }
                for owner in self.owners.values_mut() {
                    if owner.carried_to == Some(previous) {
                        owner.carried_to = Some(call.owner);
                    }
                }
                if let Some(track) = &mut self.model.tracks[OPACITY] {
                    track.owner = call.owner;
                }
                if let Some((owner, _)) = &mut self.opacity_restore {
                    *owner = call.owner;
                }
                if let Some((owner, _)) = &mut self.landing_due {
                    *owner = call.owner;
                }
                if self
                    .owners
                    .get(&previous)
                    .is_some_and(|owner| owner.names_opacity)
                {
                    self.settle(previous, Ok(false), time, notifications);
                }
            }
            call.properties[OPACITY] = true;
            return Ok(landed);
        }
        if names_opacity {
            self.claim_opacity();
        }
        if let Some(owner) = self.owners.get_mut(&call.owner) {
            owner.names_opacity = names_opacity;
        }
        if let Some(landing) = &plan.landing {
            self.landing_due = Some((call.owner, time + landing.delay));
        }
        let mut mask = landed;
        for property in Property::ALL {
            let i = property.index();
            let Some(to) = plan.at_once[i] else {
                continue;
            };
            let jump = plan.landing.as_ref().and_then(|landing| {
                Some(Track::jump(
                    call.owner,
                    time,
                    landing.delay,
                    plan.holds[i]?,
                    landing.values[i]?,
                ))
            });
            self.replace(property, to, jump, time, notifications);
            call.properties[i] = true;
            mask |= paint_mask(property);
        }
        if let Some(fade) = plan.opacity_fade {
            let landing = plan.landing.as_ref();
            if let Some(landing) = landing {
                let mut carried: Vec<_> = self
                    .model
                    .tracks
                    .iter_mut()
                    .flatten()
                    .filter(|track| track.is_jump() && track.owner != call.owner)
                    .map(|track| {
                        track.shift_start(time + landing.delay - track.end());
                        track.clock_owner = call.owner;
                        track.owner
                    })
                    .collect();
                if view.has_pending_landing {
                    carried.extend(previous_opacity_owner);
                    carried.extend(self.owners.iter().filter_map(|(id, owner)| {
                        owner
                            .carried_to
                            .filter(|ancestor| Some(*ancestor) == previous_opacity_owner)
                            .map(|_| *id)
                    }));
                }
                carried.sort_unstable();
                carried.dedup();
                for id in carried {
                    self.adopt_clock(id, call.owner, time);
                    if let Some(owner) = self.owners.get_mut(&id) {
                        if owner.names_opacity && (names_opacity || role.is_some()) {
                            self.settle(id, Ok(false), time, notifications);
                        } else {
                            owner.carried_to = Some(call.owner);
                            owner.pending = None;
                        }
                    }
                }
            }
            let return_to = landing
                .and_then(|landing| landing.fade_in.as_ref())
                .map(|fade| (fade.to, fade.duration));
            let borrowed = plan.borrowed.or_else(|| {
                landing.and_then(|landing| {
                    if landing.restore_is_borrowed {
                        landing.restore
                    } else {
                        landing
                            .fade_in
                            .as_ref()
                            .filter(|fade| fade.is_borrowed)
                            .map(|fade| fade.to)
                    }
                })
            });
            if borrowed.is_some() {
                if let Some(paint) = &mut self.paint {
                    paint.borrow_opacity();
                }
                self.borrowed_opacity = borrowed;
            }
            self.opacity_restore = landing
                .and_then(|landing| landing.restore)
                .map(|value| (call.owner, value));
            let track = reduced_fade(
                call.owner,
                time,
                fade.duration,
                fade.from,
                fade.to,
                return_to,
            )?;
            self.replace(
                Property::Opacity,
                track.target,
                Some(track),
                time,
                notifications,
            );
            call.properties[OPACITY] = true;
            mask |= paint_mask(Property::Opacity);
        }
        Ok(mask)
    }

    fn claim_opacity(&mut self) {
        self.owns_opacity = true;
        self.borrowed_opacity = None;
        self.opacity_restore = None;
        self.landing_due = None;
        if let Some(paint) = &mut self.paint {
            paint.claim_opacity();
        }
    }

    fn release_opacity(&mut self) -> Result<(), JsValue> {
        if self.borrowed_opacity.take().is_some() {
            self.model.resting[OPACITY] = REST[OPACITY];
            if let Some(paint) = &mut self.paint {
                paint.release_opacity()?;
            }
        }
        Ok(())
    }

    fn adopt_clock(&mut self, previous: u64, next: u64, time: f64) {
        if previous == next {
            return;
        }
        let Some(origin) = self.owners.get(&previous).and_then(|owner| owner.pending) else {
            return;
        };
        let mut starts = Vec::new();
        if let Some(owner) = self.owners.get_mut(&previous) {
            starts.extend(owner.started.take());
            starts.append(&mut owner.inherited_starts);
        }
        if let Some(owner) = self.owners.get_mut(&next) {
            owner.inherited_starts.extend(starts);
        }
        let released = self
            .owners
            .get(&previous)
            .map_or(0, |owner| owner.released_channels);
        for property in Property::ALL {
            if let Some(track) = &mut self.model.tracks[property.index()]
                && track.clock_owner == previous
                && released & clock_channel(property, track).flag() == 0
            {
                track.shift_start(time - origin);
                track.clock_owner = next;
            }
        }
    }

    fn adopt_channel_clock(&mut self, previous: u64, next: u64, time: f64, channel: PaintChannel) {
        if self.native_channels(previous) & !channel.flag() == 0 {
            self.adopt_clock(previous, next, time);
            return;
        }
        let Some(origin) = self.owners.get(&previous).and_then(|owner| owner.pending) else {
            return;
        };
        for property in Property::ALL {
            if let Some(track) = &mut self.model.tracks[property.index()]
                && track.clock_owner == previous
                && clock_channel(property, track) == channel
            {
                track.shift_start(time - origin);
                track.clock_owner = next;
            }
        }
    }

    fn replace(
        &mut self,
        property: Property,
        value: f64,
        track: Option<Track>,
        time: f64,
        notifications: &mut Notifications,
    ) {
        let i = property.index();
        if let Some(old) = self.model.tracks[i].take() {
            if let Some(next) = &track
                && self
                    .pending_clock(property, &old)
                    .is_some_and(|(owner, _)| {
                        owner.latest[clock_channel(property, &old) as usize].is_none()
                    })
            {
                self.adopt_channel_clock(
                    old.clock_owner,
                    next.owner,
                    time,
                    clock_channel(property, &old),
                );
            }
            let is_adopted_fade = property == Property::Opacity
                && track.as_ref().is_some_and(|next| {
                    self.owners
                        .get(&old.owner)
                        .is_some_and(|owner| owner.carried_to == Some(next.owner))
                });
            if !is_adopted_fade {
                if property == Property::Opacity {
                    let carried: Vec<_> = self
                        .owners
                        .iter()
                        .filter_map(|(id, owner)| {
                            (owner.carried_to == Some(old.owner)).then_some(*id)
                        })
                        .collect();
                    for id in carried {
                        self.settle(id, Ok(false), time, notifications);
                    }
                }
                self.settle(
                    old.owner,
                    Ok(old.end() <= time && !old.is_jump()),
                    time,
                    notifications,
                );
            }
        }
        self.model.resting[i] = value;
        self.model.tracks[i] = track;
    }

    fn settle(
        &mut self,
        id: u64,
        result: Result<bool, JsValue>,
        time: f64,
        notifications: &mut Notifications,
    ) {
        // A handle can be interrupted while another channel still waits for this clock.
        // Keep that clock alive independently of the handle's finished callback.
        let keeps_clock = self
            .owners
            .get(&id)
            .is_some_and(|owner| owner.pending.is_some())
            && self.model.tracks.iter().enumerate().any(|(i, track)| {
                track.as_ref().is_some_and(|track| {
                    track.clock_owner == id && self.pending_clock(Property::ALL[i], track).is_some()
                })
            });
        if keeps_clock {
            if let Some(finished) = self
                .owners
                .get_mut(&id)
                .and_then(|owner| owner.finished.take())
            {
                notifications.push(Box::new(move || finished(result)));
            }
        } else if let Some(mut owner) = self.owners.remove(&id) {
            if owner.pending.is_some()
                && let Some(latest) = owner.latest.into_iter().flatten().reduce(f64::max)
            {
                owner.pending = Some(latest);
            }
            finish_owner(owner, result, time, notifications);
        }
    }

    fn settle_all(&mut self, is_success: bool, time: f64, notifications: &mut Notifications) {
        for (_, owner) in self.owners.drain() {
            finish_owner(owner, Ok(is_success), time, notifications);
        }
    }

    fn fail_all(&mut self, error: &JsValue, time: f64, notifications: &mut Notifications) {
        for (_, owner) in self.owners.drain() {
            finish_owner(owner, Err(error.clone()), time, notifications);
        }
    }

    fn owns_track(&self, owner: u64) -> bool {
        self.model
            .tracks
            .iter()
            .flatten()
            .any(|track| track.owner == owner)
    }

    fn remaining(&self, property: Property, track: &Track, time: f64) -> f64 {
        let channel = if track.is_jump() {
            if !self.model.tracks[OPACITY].as_ref().is_some_and(|opacity| {
                opacity.clock_owner == track.clock_owner && opacity.end() <= track.end() + 1e-9
            }) {
                return 0.0;
            }
            Property::Opacity
        } else {
            property
        };
        self.paint.as_ref().map_or(0.0, |paint| {
            paint.remaining(channel, time, track.is_fade() || track.is_jump())
        })
    }

    fn refresh(&mut self, time: f64, notifications: &mut Notifications) -> Result<(), JsValue> {
        self.sync_starts(notifications);
        if self.is_page_hidden() {
            self.flush_waiting(time, false, None)?;
        }
        if let Some(track) = self.model.tracks[OPACITY].as_ref()
            && track.end() <= time
        {
            let held = self.remaining(Property::Opacity, track, time);
            if held > 0.0
                && let Some((_, due)) = &mut self.landing_due
            {
                *due = time + held;
            }
        }
        let mut mask = 0;
        let mut retired = Vec::new();
        for property in Property::ALL {
            let i = property.index();
            let Some(track) = self.model.tracks[i].as_ref().filter(|track| {
                let is_externally_finished = !track.is_fade()
                    && !track.is_jump()
                    && self
                        .paint
                        .as_ref()
                        .is_some_and(|paint| paint.is_finished(property));
                (track.end() <= time || is_externally_finished)
                    && self.held_channels[PaintChannel::for_property(property) as usize].is_none()
                    && self.pending_clock(property, track).is_none()
                    && self.remaining(property, track, time) <= 0.0
            }) else {
                continue;
            };
            let returning = if i == OPACITY {
                let mut fade = track.clone();
                if let Some((_, due)) = self.landing_due.take() {
                    fade.shift_start(due - fade.end());
                }
                fade.dip_return(time)
            } else {
                None
            };
            if let Some(returning) = &returning {
                self.model.resting[i] = returning.target;
            } else if i == OPACITY
                && let Some((_, value)) = self
                    .opacity_restore
                    .take()
                    .filter(|(owner, _)| *owner == track.owner)
            {
                self.model.resting[i] = value;
            }
            retired.push(track.owner);
            self.model.tracks[i] = returning.filter(|track| track.end() > time);
            mask |= paint_mask(property);
        }
        let opacity = paint_mask(Property::Opacity);
        self.render_phase(mask & !opacity, time, false, RenderPhase::Retirement)?;
        self.render_phase(mask & opacity, time, false, RenderPhase::Retirement)?;
        if mask & opacity != 0 && self.model.tracks[OPACITY].is_none() {
            self.release_opacity()?;
        }
        let carried: Vec<_> = self
            .owners
            .iter()
            .filter_map(|(id, owner)| {
                (mask & opacity != 0 && owner.carried_to.is_some_and(|id| retired.contains(&id)))
                    .then_some(*id)
            })
            .collect();
        for owner in carried {
            self.settle(owner, Ok(true), time, notifications);
        }
        for owner in retired {
            if !self.owns_track(owner)
                && !self
                    .owners
                    .get(&owner)
                    .is_some_and(|owner| owner.carried_to.is_some())
            {
                self.settle(owner, Ok(true), time, notifications);
            }
        }
        let joined: Vec<_> = self
            .owners
            .iter()
            .filter_map(|(id, owner)| {
                owner
                    .joined
                    .is_some_and(|ancestor| !self.owns_track(ancestor))
                    .then_some(*id)
            })
            .collect();
        for owner in joined {
            self.settle(owner, Ok(true), time, notifications);
        }
        self.settle_rest_waits(time, notifications);
        if self.model.tracks.iter().all(Option::is_none)
            && self.demote_at.is_some_and(|end| end <= time + 1e-9)
        {
            self.promotion = 0;
            self.demote_at = None;
            if let Some(paint) = &mut self.paint {
                paint.demote()?;
            }
        }
        Ok(())
    }

    fn settle_rest_waits(&mut self, time: f64, notifications: &mut Notifications) {
        let has_landing = self.model.tracks.iter().flatten().any(Track::is_jump);
        let (waiting, arrived): (Vec<_>, Vec<_>) = self.rest_waits.drain(..).partition(|wait| {
            has_landing
                || self
                    .model
                    .tracks
                    .iter()
                    .zip(wait.properties)
                    .enumerate()
                    .any(|(i, (track, selected))| {
                        selected
                            && track.as_ref().is_some_and(|track| {
                                track.end() > time
                                    || self.owners.get(&track.clock_owner).is_some_and(|owner| {
                                        owner.pending.is_some()
                                            && owner.released_channels
                                                & clock_channel(Property::ALL[i], track).flag()
                                                == 0
                                    })
                            })
                    })
        });
        self.rest_waits = waiting;
        notifications.extend(arrived.into_iter().map(|wait| wait.notify));
    }

    fn stop(
        &mut self,
        properties: PropertyMask,
        owner: Option<u64>,
        time: f64,
        notifications: &mut Notifications,
    ) -> Result<(), JsValue> {
        let mut mask = 0;
        for property in Property::ALL
            .into_iter()
            .filter(|property| properties[property.index()])
        {
            let i = property.index();
            let Some(track) = self.model.tracks[i]
                .as_ref()
                .filter(|track| owner.is_none_or(|id| id == track.owner))
            else {
                continue;
            };
            let value = if track.is_fade() {
                if self.borrowed_opacity.is_some() {
                    REST[i]
                } else {
                    self.opacity_restore
                        .take()
                        .map_or_else(|| track.fade_heading(), |(_, value)| value)
                }
            } else if let Some(entry) = self.shown[i]
                .as_ref()
                .filter(|entry| time - entry.since > LATE_START)
            {
                entry
                    .track
                    .as_ref()
                    .map_or(entry.resting, |track| track.sample(time, false).0)
            } else {
                self.sample(property, time).0
            };
            self.replace(property, value, None, time, notifications);
            mask |= paint_mask(property);
        }
        if mask & paint_mask(Property::Opacity) != 0 {
            mask |= self.land_pending_travel(time, notifications);
        }
        self.commit(mask, time, false, true)?;
        if mask & paint_mask(Property::Opacity) != 0 {
            self.release_opacity()?;
        }
        self.settle_rest_waits(time, notifications);
        Ok(())
    }

    fn land_pending_travel(&mut self, time: f64, notifications: &mut Notifications) -> u8 {
        let has_landing = self.landing_due.take().is_some()
            || self.opacity_restore.is_some()
            || self.model.tracks.iter().flatten().any(Track::is_jump);
        if has_landing
            && let Some(owner) = self.model.tracks[OPACITY].as_ref().map(|track| track.owner)
        {
            let carried: Vec<_> = self
                .owners
                .iter()
                .filter_map(|(id, state)| (state.carried_to == Some(owner)).then_some(*id))
                .collect();
            for id in carried {
                self.settle(id, Ok(false), time, notifications);
            }
            self.settle(owner, Ok(false), time, notifications);
        }
        let mut mask = 0;
        for property in Property::ALL {
            let i = property.index();
            if let Some(track) = self.model.tracks[i].take() {
                if track.is_jump() {
                    self.settle(track.owner, Ok(false), time, notifications);
                    mask |= paint_mask(property);
                } else {
                    self.model.tracks[i] = Some(track);
                }
            }
        }
        mask
    }

    fn finish_landings(&mut self, time: f64) -> Result<(), JsValue> {
        let mut mask = 0;
        for property in Property::ALL {
            let i = property.index();
            if self.model.tracks[i].as_ref().is_some_and(Track::is_jump) {
                self.model.tracks[i] = None;
                mask |= paint_mask(property);
            }
        }
        if mask != 0
            || self.opacity_restore.is_some()
            || self.model.tracks[OPACITY]
                .as_ref()
                .is_some_and(Track::is_waiting_dip)
        {
            self.landing_due = None;
            if let Some(track) = self.model.tracks[OPACITY].take() {
                self.model.resting[OPACITY] = self
                    .opacity_restore
                    .take()
                    .map_or_else(|| track.fade_heading(), |(_, value)| value);
                mask |= paint_mask(Property::Opacity);
            }
        }
        self.render(mask, time, false)?;
        self.release_opacity()
    }

    fn commit(
        &mut self,
        mask: u8,
        time: f64,
        is_browser_start: bool,
        should_promote: bool,
    ) -> Result<(), JsValue> {
        if mask != 0 && should_promote && self.paint.is_some() {
            self.promotion |= mask;
            let end = self
                .model
                .tracks
                .iter()
                .flatten()
                .fold(time, |end, track| end.max(track.end()));
            self.demote_at = Some(end + LINGER);
            if let Some(paint) = &mut self.paint {
                paint.promote(self.promotion)?;
            }
        }
        self.render(mask, time, is_browser_start)
    }

    fn prepare_channel_clocks(&mut self, mask: u8, is_browser_start: bool) {
        for channel in PaintChannel::ALL {
            if mask & channel.flag() == 0 {
                continue;
            }
            for property in Property::ALL {
                let i = property.index();
                let Some(track) = self.model.tracks[i].as_mut() else {
                    continue;
                };
                if clock_channel(property, track) != channel {
                    continue;
                }
                let Some(owner) = self.owners.get_mut(&track.clock_owner) else {
                    continue;
                };
                let Some(origin) = owner.pending else {
                    continue;
                };
                if owner.released_channels & channel.flag() != 0 {
                    continue;
                }
                if is_browser_start {
                    owner.latest[channel as usize] = None;
                    owner.awaiting_channels |= channel.flag();
                } else if let Some(latest) = owner.latest[channel as usize] {
                    track.shift_start(latest - origin);
                }
            }
            if !is_browser_start {
                for (id, owner) in &mut self.owners {
                    if owner.released_channels & channel.flag() == 0
                        && let Some(latest) = owner.latest[channel as usize]
                    {
                        if channel == PaintChannel::Opacity
                            && let Some(origin) = owner.pending
                            && let Some((landing_owner, due)) = &mut self.landing_due
                            && *landing_owner == *id
                        {
                            *due += latest - origin;
                        }
                        owner.released_channels |= channel.flag();
                    }
                }
            }
        }
    }

    fn render(&mut self, mask: u8, time: f64, is_browser_start: bool) -> Result<(), JsValue> {
        self.render_phase(mask, time, is_browser_start, RenderPhase::Rebuild)
    }

    fn render_phase(
        &mut self,
        mask: u8,
        time: f64,
        is_browser_start: bool,
        phase: RenderPhase,
    ) -> Result<(), JsValue> {
        if mask != 0 {
            self.prepare_channel_clocks(mask, is_browser_start);
            for property in Property::ALL {
                if mask & paint_mask(property) != 0 {
                    self.shown[property.index()] = None;
                    self.held_channels[PaintChannel::for_property(property) as usize] = None;
                }
            }
            self.sync_waiting();
            let mut releases = Vec::new();
            for channel in PaintChannel::ALL {
                if mask & channel.flag() == 0 {
                    continue;
                }
                let mut presented = Model {
                    resting: self.model.resting,
                    tracks: self.model.tracks.clone(),
                };
                let mut is_pending = is_browser_start;
                for property in Property::ALL {
                    if let Some(track) = &mut presented.tracks[property.index()]
                        && clock_channel(property, track) == channel
                        && let Some((_, origin)) = self.pending_clock(property, track)
                    {
                        // A rebuilt pending effect opens at its first keyframe. The model
                        // keeps the original group clock until the browser reports its start.
                        track.shift_start(time - origin);
                        is_pending = true;
                    }
                }
                if let Some(paint) = &mut self.paint {
                    match phase {
                        RenderPhase::Rebuild if mask.count_ones() == 1 => {
                            paint.render(&presented, channel.flag(), time, is_pending)?
                        }
                        RenderPhase::Rebuild => {
                            match paint.render_deferred(
                                &presented,
                                channel.flag(),
                                time,
                                is_pending,
                            ) {
                                Ok(channels) => releases.extend(channels),
                                Err(err) => {
                                    paint.release_identities(&releases)?;
                                    return Err(err);
                                }
                            }
                        }
                        RenderPhase::Retirement => {
                            paint.retire(&presented, channel.flag(), time, is_pending)?
                        }
                    }
                }
            }
            if let Some(paint) = &self.paint {
                // Rebuild every channel before reading stylesheet identities.
                // A mixed start pose must not force an intermediate style pass.
                paint.release_identities(&releases)?;
            }
        }
        Ok(())
    }
}

fn schedule(shared: &Rc<RefCell<State>>, state: &mut State, time: f64) -> Result<(), JsValue> {
    state.timer = None;
    if !state.is_active() {
        return Ok(());
    }
    let Some(view) = state.window().or_else(web_sys::window) else {
        return Ok(());
    };
    let next = Property::ALL
        .into_iter()
        .filter_map(|property| {
            let track = state.model.tracks[property.index()].as_ref()?;
            Some(if state.pending_clock(property, track).is_some() {
                time + FRAME
            } else if track.end() <= time {
                time + state.remaining(property, track, time).clamp(FRAME, 0.1)
            } else if track.end() - time > FRAME + 1e-9 {
                track.end() - FRAME
            } else {
                track.end()
            })
        })
        .reduce(f64::min)
        .or(state.demote_at);
    let Some(next) = next else {
        return Ok(());
    };
    let shared = Rc::downgrade(shared);
    let callback = Closure::<dyn FnMut()>::own_aborting(move || {
        let Some(shared) = shared.upgrade() else {
            return;
        };
        let mut notifications = Vec::new();
        {
            let mut state = shared.borrow_mut();
            let time = state.now();
            if let Err(error) = state
                .refresh(time, &mut notifications)
                .and_then(|()| schedule(&shared, &mut state, time))
                .and_then(|()| schedule_frame(&shared, &mut state))
            {
                state.fail_all(&error, time, &mut notifications);
            }
        }
        notify(notifications);
    });
    let delay = ((next - time) * 1000.0).max(1.0);
    // A whole browser millisecond expressed on the seconds clock can be slightly above an integer.
    let milliseconds = if (delay - delay.round()).abs() < 1e-7 {
        delay.round()
    } else {
        delay.ceil()
    };
    let id = view.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.as_ref().unchecked_ref(),
        milliseconds as i32,
    )?;
    state.timer = Some(Timer {
        view,
        id,
        _callback: callback,
    });
    Ok(())
}

fn reduced_fade(
    owner: u64,
    start: f64,
    duration: f64,
    from: f64,
    to: f64,
    return_to: Option<(f64, f64)>,
) -> Result<Track, JsValue> {
    register_reduced_motion_cross_fade().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let fade =
        reduced_motion_cross_fade().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let points = curve_points(&Reflect::get(&fade, &JsValue::from_str("curve"))?)
        .ok_or_else(|| JsValue::from_str("Reduced-motion fade has an invalid easing curve"))?;
    Ok(Track::fade(
        owner, start, duration, from, to, return_to, points,
    ))
}

fn schedule_frame(shared: &Rc<RefCell<State>>, state: &mut State) -> Result<(), JsValue> {
    watch_visibility(shared, state)?;
    let time = state.now();
    let has_end_look = Property::ALL.into_iter().any(|property| {
        let Some(track) = state.model.tracks[property.index()].as_ref() else {
            return false;
        };
        let channel = clock_channel(property, track);
        let is_running = state
            .paint
            .as_ref()
            .and_then(|paint| paint.effect_clock(channel))
            .is_some_and(|clock| clock.state == Some(EffectPlayState::Running));
        if !is_running {
            return false;
        }
        let until = track.end() - time;
        let remaining = state.remaining(property, track, time);
        (until > 0.0 && until <= FRAME + 1e-9) || (remaining > 0.0 && remaining <= 2.0 * FRAME)
    });
    let has_work = state.owners.values().any(|owner| owner.pending.is_some())
        || state.held_channels.iter().any(Option::is_some)
        || has_end_look;
    if !has_work {
        state.frame_job = None;
        return Ok(());
    }
    if state.frame_job.is_some() {
        return Ok(());
    }
    let Some(view) = web_sys::window().or_else(|| state.window()) else {
        return Ok(());
    };
    // The canonical optional frame source is absent in structural/SSR hosts.
    // Compositor completion still has its independent timer in those hosts.
    if state.request_frame.is_none()
        && !Reflect::get(&view, &JsValue::from_str("requestAnimationFrame"))?.is_function()
    {
        return Ok(());
    }
    // A supplied frame source can keep drawing while its page is hidden.
    if state.request_frame.is_none() && state.is_page_hidden() {
        state.flush_waiting(state.now(), false, None)?;
        return Ok(());
    }
    let weak = Rc::downgrade(shared);
    let frame_view = view.clone();
    let is_active = Rc::new(Cell::new(true));
    let active = is_active.clone();
    let run = move |stamp: JsValue| {
        if !active.replace(false) {
            return;
        }
        let Some(shared) = weak.upgrade() else { return };
        let mut notifications = Vec::new();
        FRAME_DEPTH.set(FRAME_DEPTH.get() + 1);
        FRAME_NUMBER.set(FRAME_NUMBER.get().wrapping_add(1));
        {
            let mut state = shared.borrow_mut();
            state.frame_job = None;
            let time = stamp
                .as_f64()
                .filter(|stamp| stamp.is_finite())
                .map_or_else(
                    || state.now(),
                    |stamp| frame_time(&frame_view, stamp, || state.now()),
                );
            state.sync_starts(&mut notifications);
            let result = state
                .on_frame(time, stamp.as_f64())
                .and_then(|()| state.refresh(time, &mut notifications))
                .and_then(|()| schedule(&shared, &mut state, time))
                .and_then(|()| schedule_frame(&shared, &mut state));
            if let Err(error) = result {
                state.fail_all(&error, time, &mut notifications);
            }
        }
        notify(notifications);
        FRAME_DEPTH.set(FRAME_DEPTH.get() - 1);
    };
    if let Some(request) = &state.request_frame {
        let callback = Closure::once_into_js(run);
        request.call1(&JsValue::UNDEFINED, &callback)?;
        state.frame_job = Some(FrameJob::Custom(is_active));
    } else {
        let callback = Closure::<dyn FnMut(JsValue)>::own_aborting(run);
        let id = view.request_animation_frame(callback.as_ref().unchecked_ref())?;
        state.frame_job = Some(FrameJob::Native {
            view,
            id,
            _callback: callback,
        });
    }
    Ok(())
}

fn watch_visibility(shared: &Rc<RefCell<State>>, state: &mut State) -> Result<(), JsValue> {
    if state.shown.iter().all(Option::is_none) {
        state.visibility_watch = None;
        return Ok(());
    }
    if state.visibility_watch.is_some() {
        return Ok(());
    }
    let mut pages: Vec<_> = state
        .window()
        .and_then(|view| view.document())
        .into_iter()
        .collect();
    if state.request_frame.is_none()
        && let Some(page) = web_sys::window().and_then(|view| view.document())
        && !pages.contains(&page)
    {
        pages.push(page);
    }
    let weak = Rc::downgrade(shared);
    let callback = Closure::<dyn FnMut(Event)>::own_aborting(move |_| {
        let Some(shared) = weak.upgrade() else { return };
        let engine = MotionEngine { shared };
        // update delivers any rendering failure through the affected owners' finished callbacks.
        if let Err(error) = engine.update(|state, time, _| {
            if state.is_page_hidden() {
                state.flush_waiting(time, false, None)?;
            }
            Ok(())
        }) {
            let mut notifications = Vec::new();
            {
                let mut state = engine.shared.borrow_mut();
                let time = state.now();
                state.fail_all(&error, time, &mut notifications);
            }
            notify(notifications);
        }
    });
    let mut watch = VisibilityWatch {
        pages: Vec::new(),
        callback,
    };
    for page in pages {
        page.add_event_listener_with_callback(
            "visibilitychange",
            watch.callback.as_ref().unchecked_ref(),
        )?;
        watch.pages.push(page);
    }
    state.visibility_watch = Some(watch);
    Ok(())
}

fn should_set_start(clock: EffectClock, is_corrected: bool) -> bool {
    // Setting startTime on a paused animation clears its hold; setting it on a pending,
    // sought animation discards the seek. Neither is ours to restart.
    if matches!(
        clock.state,
        Some(EffectPlayState::Idle | EffectPlayState::Paused | EffectPlayState::Finished)
    ) || (clock.is_pending && clock.current.is_some_and(|time| time != 0.0))
    {
        return false;
    }
    is_corrected || clock.start.is_none()
}

fn clock_channel(property: Property, track: &Track) -> PaintChannel {
    if track.is_jump() {
        PaintChannel::for_property(Property::Opacity)
    } else {
        PaintChannel::for_property(property)
    }
}

fn paint_mask(property: Property) -> u8 {
    PaintChannel::for_property(property).flag()
}

fn finish_owner(
    owner: Owner,
    result: Result<bool, JsValue>,
    time: f64,
    notifications: &mut Notifications,
) {
    notifications.push(Box::new(move || {
        let start = owner.pending.unwrap_or(time);
        for started in owner.started.into_iter().chain(owner.inherited_starts) {
            started(start);
        }
        if let Some(finished) = owner.finished {
            finished(result);
        }
    }));
}

fn notify(notifications: Notifications) {
    for notify in notifications {
        notify();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::{
        Call, DeferredStart, EffectClock, EffectPlayState, Notifications, OPACITY, Owner,
        PaintChannel, Property, Reduction, State, notify, should_set_start,
    };
    use crate::motion::animator::{PROPERTY_COUNT, PartialValues, PlayCurve, Track};

    fn call(state: &mut State, id: u64, results: &Rc<RefCell<Vec<(u64, bool)>>>) -> Call {
        let results = results.clone();
        state.owners.insert(
            id,
            Owner {
                started: None,
                finished: Some(Box::new(move |result| {
                    results.borrow_mut().push((id, result.unwrap()));
                })),
                pending: None,
                joined: None,
                carried_to: None,
                names_opacity: false,
                deferred: None,
                task: None,
                has_framed: false,
                made_in_frame: false,
                created_frame: None,
                latest: [None; 4],
                released_channels: 0,
                awaiting_channels: 0,
                inherited_starts: Vec::new(),
            },
        );
        Call {
            owner: id,
            tracks: Default::default(),
            properties: [false; PROPERTY_COUNT],
        }
    }

    fn reduce(state: &mut State, call: &mut Call, targets: PartialValues, time: f64) {
        let mut notifications: Notifications = Vec::new();
        state
            .reduce(
                targets,
                call,
                time,
                Reduction::CrossFade,
                None,
                &mut notifications,
            )
            .unwrap();
        notify(notifications);
    }

    fn refresh(state: &mut State, time: f64) {
        let mut notifications = Vec::new();
        state.refresh(time, &mut notifications).unwrap();
        notify(notifications);
    }

    fn accelerating_track(owner: u64, start: f64) -> Track {
        Track::play(
            owner,
            start,
            PlayCurve::new(10.0, Rc::new(|time| (time * time, 2.0 * time))).unwrap(),
        )
    }

    #[test]
    fn pending_channels_keep_distinct_dates_after_a_late_takeover() {
        let mut state = State {
            clock: Some(Rc::new(|| 1.0)),
            ..Default::default()
        };
        let results = Rc::new(RefCell::new(Vec::new()));
        call(&mut state, 1, &results);
        let x = Property::X.index();
        let scale = Property::ScaleX.index();
        state.model.tracks[x] = Some(accelerating_track(1, 0.0));
        state.model.tracks[scale] = Some(accelerating_track(1, 0.0));
        let owner = state.owners.get_mut(&1).unwrap();
        owner.pending = Some(0.0);

        assert_eq!(state.sample(Property::X, 0.5), (0.0, 1.0));
        let owner = state.owners.get_mut(&1).unwrap();
        owner.latest[PaintChannel::Translate as usize] = Some(0.2);
        owner.latest[PaintChannel::Scale as usize] = Some(0.35);
        assert!((state.sample(Property::X, 0.5).0 - 0.09).abs() < 1e-12);
        assert!((state.sample(Property::ScaleX, 0.5).0 - 0.0225).abs() < 1e-12);
        // Future samples use the same channel date, not the provisional clock.
        assert!((state.sample(Property::X, 1.5).0 - 1.69).abs() < 1e-12);

        state.prepare_channel_clocks(PaintChannel::Translate.flag(), false);
        assert_eq!(state.model.tracks[x].as_ref().unwrap().origin(), 0.2);
        state.shift_clock(1, 0.7);
        assert_eq!(state.model.tracks[x].as_ref().unwrap().origin(), 0.2);
        assert_eq!(state.model.tracks[scale].as_ref().unwrap().origin(), 0.7);
        assert_eq!(state.native_channels(1), PaintChannel::Scale.flag());
    }

    #[test]
    fn a_same_task_replacement_adopts_only_the_rebuilt_channel() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        call(&mut state, 1, &results);
        call(&mut state, 2, &results);
        state.owners.get_mut(&1).unwrap().pending = Some(0.0);
        for property in [Property::X, Property::Y, Property::ScaleX] {
            state.model.tracks[property.index()] = Some(accelerating_track(1, 0.0));
        }
        let mut notifications = Vec::new();
        state.replace(
            Property::X,
            100.0,
            Some(accelerating_track(2, 0.1)),
            0.1,
            &mut notifications,
        );
        notify(notifications);
        let y = state.model.tracks[Property::Y.index()].as_ref().unwrap();
        let scale = state.model.tracks[Property::ScaleX.index()]
            .as_ref()
            .unwrap();
        assert_eq!((y.clock_owner, y.origin()), (2, 0.1));
        assert_eq!((scale.clock_owner, scale.origin()), (1, 0.0));
        assert_eq!(state.owners.get(&1).unwrap().pending, Some(0.0));
        assert_eq!(*results.borrow(), vec![(1, false)]);
    }

    #[test]
    fn interrupting_one_channel_keeps_the_other_channels_pending_clock() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        call(&mut state, 1, &results);
        call(&mut state, 2, &results);
        state.model.tracks[Property::X.index()] = Some(accelerating_track(1, 0.0));
        state.model.tracks[Property::ScaleX.index()] = Some(accelerating_track(1, 0.0));
        let owner = state.owners.get_mut(&1).unwrap();
        owner.pending = Some(0.0);
        owner.latest[PaintChannel::Translate as usize] = Some(0.2);
        owner.latest[PaintChannel::Scale as usize] = Some(0.2);
        let mut notifications = Vec::new();
        state.replace(
            Property::X,
            100.0,
            Some(accelerating_track(2, 0.5)),
            0.5,
            &mut notifications,
        );
        notify(notifications);
        assert_eq!(*results.borrow(), vec![(1, false)]);
        assert_eq!(state.owners.get(&1).unwrap().pending, Some(0.0));
        assert_eq!(
            state.model.tracks[Property::ScaleX.index()]
                .as_ref()
                .unwrap()
                .clock_owner,
            1
        );
        state.shift_clock(1, 0.8);
        assert_eq!(
            state.model.tracks[Property::ScaleX.index()]
                .as_ref()
                .unwrap()
                .origin(),
            0.8
        );
        assert_eq!(
            state.model.tracks[Property::X.index()]
                .as_ref()
                .unwrap()
                .origin(),
            0.5
        );
    }

    #[test]
    fn blocked_start_correction_leaves_pauses_seeks_and_cancellations_alone() {
        let running = EffectClock {
            state: Some(EffectPlayState::Running),
            start: Some(0.0),
            current: Some(0.0),
            is_pending: false,
        };
        assert!(should_set_start(running, true));
        assert!(!should_set_start(running, false));
        assert!(!should_set_start(
            EffectClock {
                state: Some(EffectPlayState::Paused),
                current: Some(0.04),
                ..running
            },
            true
        ));
        assert!(!should_set_start(
            EffectClock {
                is_pending: true,
                current: Some(0.04),
                ..running
            },
            true
        ));
        assert!(!should_set_start(
            EffectClock {
                state: Some(EffectPlayState::Idle),
                ..running
            },
            true
        ));
        assert!(!should_set_start(
            EffectClock {
                state: Some(EffectPlayState::Finished),
                ..running
            },
            true
        ));
    }

    #[test]
    fn joining_a_pending_dip_preserves_its_frame_and_channel_clock() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        let mut first = call(&mut state, 1, &results);
        let mut targets = [None; PROPERTY_COUNT];
        targets[Property::X.index()] = Some(100.0);
        targets[OPACITY] = Some(0.6);
        reduce(&mut state, &mut first, targets, 0.0);
        let owner = state.owners.get_mut(&1).unwrap();
        owner.pending = Some(0.0);
        owner.latest[PaintChannel::Opacity as usize] = Some(0.02);
        owner.has_framed = true;
        owner.made_in_frame = true;
        owner.created_frame = Some(7);
        owner.awaiting_channels = PaintChannel::Opacity.flag();
        owner.deferred = Some(DeferredStart {
            frames: 1,
            channels: PaintChannel::Opacity.flag(),
        });
        let mut second = call(&mut state, 2, &results);
        targets = [None; PROPERTY_COUNT];
        targets[OPACITY] = Some(0.6);
        reduce(&mut state, &mut second, targets, 0.01);
        let owner = state.owners.get(&2).unwrap();
        assert_eq!(owner.pending, Some(0.0));
        assert_eq!(owner.latest[PaintChannel::Opacity as usize], Some(0.02));
        assert!(owner.has_framed);
        assert!(owner.made_in_frame);
        assert_eq!(owner.created_frame, Some(7));
        assert_eq!(owner.awaiting_channels, PaintChannel::Opacity.flag());
        assert_eq!(owner.deferred.as_ref().unwrap().frames, 1);
        assert_eq!(*results.borrow(), vec![(1, false)]);
    }

    #[test]
    fn overlapping_travel_lands_together_and_settles_carried_calls_at_landing() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        let mut first = call(&mut state, 1, &results);
        let mut targets = [None; PROPERTY_COUNT];
        targets[Property::X.index()] = Some(100.0);
        reduce(&mut state, &mut first, targets, 0.0);
        assert_eq!(state.sample(Property::X, 0.05).0, 0.0);

        let mut second = call(&mut state, 2, &results);
        targets = [None; PROPERTY_COUNT];
        targets[Property::ScaleX.index()] = Some(1.2);
        reduce(&mut state, &mut second, targets, 0.0);
        assert!(results.borrow().is_empty());
        refresh(&mut state, 0.1);
        assert_eq!(state.sample(Property::X, 0.1).0, 100.0);
        assert_eq!(state.sample(Property::ScaleX, 0.1).0, 1.2);
        assert_eq!(*results.borrow(), vec![(1, true)]);
        refresh(&mut state, 0.2);
        assert_eq!(*results.borrow(), vec![(1, true), (2, true)]);
        assert_eq!(state.borrowed_opacity, None);
    }

    #[test]
    fn joining_a_named_dip_interrupts_the_previous_opacity_owner_not_its_travel() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        let mut first = call(&mut state, 1, &results);
        let mut targets = [None; PROPERTY_COUNT];
        targets[Property::X.index()] = Some(100.0);
        targets[OPACITY] = Some(0.6);
        reduce(&mut state, &mut first, targets, 0.0);
        let mut second = call(&mut state, 2, &results);
        targets = [None; PROPERTY_COUNT];
        targets[OPACITY] = Some(0.6);
        reduce(&mut state, &mut second, targets, 0.0);
        assert_eq!(*results.borrow(), vec![(1, false)]);
        refresh(&mut state, 0.1);
        assert_eq!(state.sample(Property::X, 0.1).0, 100.0);
        assert_eq!(results.borrow().len(), 1);
        refresh(&mut state, 0.2);
        assert_eq!(*results.borrow(), vec![(1, false), (2, true)]);
        assert_eq!(state.sample(Property::Opacity, 0.2).0, 0.6);
    }

    #[test]
    fn taking_back_the_last_waiting_move_returns_without_a_second_dip() {
        let mut state = State::default();
        let results = Rc::new(RefCell::new(Vec::new()));
        let mut first = call(&mut state, 1, &results);
        let mut targets = [None; PROPERTY_COUNT];
        targets[Property::X.index()] = Some(100.0);
        reduce(&mut state, &mut first, targets, 0.0);
        let mut second = call(&mut state, 2, &results);
        targets[Property::X.index()] = Some(0.0);
        reduce(&mut state, &mut second, targets, 0.02);
        assert_eq!(*results.borrow(), vec![(1, false)]);
        assert_eq!(state.sample(Property::X, 0.02).0, 0.0);
        assert!(
            !state.model.tracks[OPACITY]
                .as_ref()
                .unwrap()
                .is_waiting_dip()
        );
        assert!(
            state
                .model
                .tracks
                .iter()
                .flatten()
                .all(|track| !track.is_jump())
        );
    }
}
