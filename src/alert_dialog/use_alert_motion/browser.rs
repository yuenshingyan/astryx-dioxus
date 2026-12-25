use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Element as DomElement, Event as DomEvent, EventTarget, FocusOptions, HtmlElement,
    KeyboardEvent as DomKeyboardEvent, MediaQueryList, MouseEvent as DomMouseEvent, PointerEvent,
    Window,
};

use crate::hooks::use_action_group_tracking::{ActionGroupTracking, is_action_group_pointer};
use crate::motion::theme_timing::{ThemeTiming, TimingFallback, read_theme_timing_tokens};
use crate::utils::touch_queries::TOUCH_QUERY;

const MOTION_ATTRIBUTE: &str = "data-alert-motion";
const BACKDROP_FROM: &str = "--_alert-backdrop-from";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = HtmlElement)]
    type AlertElement;
    #[wasm_bindgen(method, structural, catch, js_name = animate)]
    fn animate(
        this: &AlertElement,
        frames: &Array,
        options: &Object,
    ) -> Result<NativeAnimation, JsValue>;

    #[wasm_bindgen(extends = EventTarget)]
    type NativeAnimation;
    #[wasm_bindgen(method, structural)]
    fn cancel(this: &NativeAnimation);
}

pub(super) fn use_motion(
    media: Signal<(bool, bool)>,
    finished: Signal<Option<u32>>,
) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Binding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.take());
        if let Some(content) = event
            .data()
            .downcast::<DomElement>()
            .and_then(|node| node.dyn_ref::<HtmlElement>())
        {
            binding.replace(Binding::attach(content, media, finished));
        }
    })
}

type PresentationObserver = (MutationObserver, Closure<dyn FnMut(Array)>);

struct Binding {
    state: Rc<Alert>,
    observer: Option<PresentationObserver>,
    listeners: Vec<Listener>,
}

impl Binding {
    fn attach(
        content: &HtmlElement,
        media: Signal<(bool, bool)>,
        finished: Signal<Option<u32>>,
    ) -> Option<Self> {
        let document = content.owner_document()?;
        let view = document.default_view()?;
        let dialog = content
            .closest("dialog.astryx-alert-dialog")
            .ok()
            .flatten()
            .and_then(|dialog| dialog.dyn_into::<HtmlElement>().ok());
        let actions = content
            .query_selector(".astryx-alert-dialog__actions")
            .ok()
            .flatten();
        let narrow = view.match_media("(max-width: 640px)").ok().flatten();
        let coarse = view.match_media(TOUCH_QUERY).ok().flatten();
        let reduced = view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten();
        let state = Rc::new(Alert {
            content: content.clone(),
            dialog,
            view,
            narrow,
            coarse,
            reduced,
            media,
            finished,
            phase: Cell::new(Phase::Hidden),
            generation: Cell::new(0),
            playback: RefCell::default(),
            last_focus: RefCell::default(),
            tracking: RefCell::default(),
            blocked_pointer: Cell::new(None),
            has_legacy_click_tail: Cell::new(false),
        });
        let mut binding = Self {
            state,
            observer: None,
            listeners: Vec::new(),
        };
        binding.observe_media();
        binding.state.publish(None);
        if let Some(dialog) = binding.state.dialog.clone() {
            binding.bind_input();
            if let Some(actions) = &actions {
                let weak = Rc::downgrade(&binding.state);
                binding.state.tracking.replace(ActionGroupTracking::attach(
                    actions.clone(),
                    move || {
                        weak.upgrade().is_some_and(|state| {
                            state.coarse()
                                && state.phase.get() == Phase::Open
                                && state.dialog.as_ref().is_some_and(|dialog| {
                                    dialog.has_attribute("open") && wants_open(dialog)
                                })
                        })
                    },
                ));
            }
            binding.observer = binding.observe_presentation(&dialog, actions);
            binding.state.sync();
        }
        Some(binding)
    }

    fn observe_media(&mut self) {
        for (query, should_sync) in [(&self.state.narrow, false), (&self.state.coarse, true)] {
            if let Some(query) = query {
                let weak = Rc::downgrade(&self.state);
                if let Some(listener) = Listener::attach(query, "change", false, move |_| {
                    if let Some(state) = weak.upgrade() {
                        state.publish(None);
                        if should_sync {
                            state.sync();
                        }
                    }
                }) {
                    self.listeners.push(listener);
                }
            }
        }
    }

    fn bind_input(&mut self) {
        // Register these guards before the shared tracker can capture a press.
        for (kind, handler) in [
            ("keydown", Alert::keydown as fn(&Alert, &DomEvent)),
            ("pointerdown", Alert::pointerdown),
            ("click", Alert::click),
        ] {
            let weak = Rc::downgrade(&self.state);
            if let Some(listener) = Listener::attach(&self.state.view, kind, true, move |event| {
                if let Some(state) = weak.upgrade() {
                    handler(&state, &event);
                }
            }) {
                self.listeners.push(listener);
            }
        }
    }

    fn observe_presentation(
        &self,
        dialog: &DomElement,
        actions: Option<DomElement>,
    ) -> Option<PresentationObserver> {
        let weak = Rc::downgrade(&self.state);
        let observed_actions = actions.clone();
        let callback = Closure::<dyn FnMut(Array)>::own_aborting(move |records: Array| {
            if let Some(state) = weak.upgrade() {
                state.sync();
                if records.iter().any(|record| {
                    property(&record, "type").as_string().as_deref() == Some("childList")
                }) && let Some(actions) = &observed_actions
                {
                    state.restore_breakpoint_focus(actions);
                }
            }
        });
        let observer = MutationObserver::new(callback.as_ref().unchecked_ref()).ok()?;
        let options = Object::new();
        let attributes = ["open", "data-alert-open", "data-alert-cycle"]
            .into_iter()
            .map(JsValue::from_str)
            .collect::<Array>();
        Reflect::set(&options, &"attributes".into(), &true.into()).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &attributes).ok()?;
        observer.observe(dialog, &options).ok()?;
        if let Some(actions) = actions {
            let options = Object::new();
            if Reflect::set(&options, &"childList".into(), &true.into()).is_err()
                || observer.observe(&actions, &options).is_err()
            {
                observer.disconnect();
                return None;
            }
        }
        Some((observer, callback))
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        if let Some((observer, _)) = &self.observer {
            observer.disconnect();
        }
        self.listeners.clear();
        self.state.tracking.take();
        self.state.stop_motion();
        self.state.content.set_inert(false);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Hidden,
    Entering,
    Open,
    Leaving,
}

#[derive(Clone, Copy)]
enum Leg {
    Entrance,
    Exit(Option<u32>),
}

struct Alert {
    content: HtmlElement,
    dialog: Option<HtmlElement>,
    view: Window,
    narrow: Option<MediaQueryList>,
    coarse: Option<MediaQueryList>,
    reduced: Option<MediaQueryList>,
    media: Signal<(bool, bool)>,
    finished: Signal<Option<u32>>,
    phase: Cell<Phase>,
    generation: Cell<u32>,
    playback: RefCell<Option<Playback>>,
    last_focus: RefCell<Option<DomElement>>,
    tracking: RefCell<Option<ActionGroupTracking>>,
    blocked_pointer: Cell<Option<i32>>,
    has_legacy_click_tail: Cell<bool>,
}

impl Alert {
    fn coarse(&self) -> bool {
        self.coarse.as_ref().is_some_and(MediaQueryList::matches)
    }

    fn publish(&self, exit: Option<u32>) {
        if let Some(cycle) = exit {
            let mut finished = self.finished;
            finished.set(Some(cycle));
        }
        let mut media = self.media;
        let value = (
            self.dialog.is_some() && self.coarse(),
            self.narrow.as_ref().is_some_and(MediaQueryList::matches),
        );
        if *media.peek() != value {
            media.set(value);
        }
    }

    fn sync(self: &Rc<Self>) {
        let Some(dialog) = &self.dialog else { return };
        let is_open = dialog.has_attribute("open");
        let wants_open = wants_open(dialog);
        let phase = self.phase.get();
        if !is_open || !self.coarse() {
            self.reset_tracking();
            self.stop_motion();
            self.content.set_inert(false);
            if phase == Phase::Leaving && wants_open {
                self.restore_focus();
            }
            self.last_focus.take();
            self.phase
                .set(if is_open { Phase::Open } else { Phase::Hidden });
        } else if wants_open {
            if matches!(phase, Phase::Hidden | Phase::Leaving) {
                self.content.set_inert(false);
                if phase == Phase::Leaving {
                    self.restore_focus();
                }
                self.play(dialog, Leg::Entrance, phase == Phase::Hidden);
            }
        } else if phase != Phase::Leaving {
            self.last_focus.replace(
                dialog
                    .owner_document()
                    .and_then(|document| document.active_element())
                    .filter(|node| self.content.contains(Some(node))),
            );
            self.content.set_inert(true);
            self.reset_tracking();
            let cycle = dialog
                .get_attribute("data-alert-cycle")
                .and_then(|value| value.parse().ok());
            self.play(dialog, Leg::Exit(cycle), false);
        }
    }

    fn reset_tracking(&self) {
        if let Some(tracking) = self.tracking.borrow().as_ref() {
            tracking.reset();
        }
    }

    fn restore_focus(&self) {
        if let Some(last) = self.last_focus.take() {
            focus(&last);
        }
    }

    fn restore_breakpoint_focus(&self, actions: &DomElement) {
        let Some(dialog) = self
            .dialog
            .as_ref()
            .filter(|dialog| dialog.has_attribute("open") && wants_open(dialog))
        else {
            return;
        };
        let Some(document) = dialog.owner_document() else {
            return;
        };
        let active = document.active_element();
        if (active.as_ref() == Some(dialog.as_ref())
            || document
                .body()
                .as_ref()
                .is_some_and(|body| active.as_ref() == Some(body.as_ref())))
            && let Ok(Some(action)) = actions.query_selector("[data-autofocus]")
        {
            focus(&action);
        }
    }

    fn play(self: &Rc<Self>, dialog: &HtmlElement, leg: Leg, is_from_rest: bool) {
        let is_opening = matches!(leg, Leg::Entrance);
        let is_reduced = self.reduced.as_ref().is_some_and(MediaQueryList::matches);
        let style = self.view.get_computed_style(dialog).ok().flatten();
        let from = if is_from_rest {
            0.0
        } else {
            style
                .as_ref()
                .and_then(|style| style.get_property_value("opacity").ok())
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(1.0)
        };
        let backdrop_from = if is_from_rest {
            0.0
        } else {
            self.view
                .get_computed_style_with_pseudo_elt(dialog, "::backdrop")
                .ok()
                .flatten()
                .and_then(|style| style.get_property_value("opacity").ok())
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite())
                .unwrap_or(1.0)
        };
        let scale = if is_from_rest {
            let width = dialog
                .owner_document()
                .and_then(|document| document.document_element())
                .map_or(0, |root| root.client_width());
            (f64::from(width) / f64::from(dialog.offset_width().max(1)))
                .clamp(1.0, 1.2)
                .to_string()
        } else {
            style
                .and_then(|style| style.get_property_value("scale").ok())
                .unwrap_or_else(|| "1".to_owned())
        };
        self.stop_motion();
        let generation = self.generation.get();
        let timing = alert_timing(dialog, is_opening, is_reduced);
        self.phase.set(if is_opening {
            Phase::Entering
        } else {
            Phase::Leaving
        });
        let to = if is_opening { 1.0 } else { 0.0 };
        let panel = animate(
            dialog,
            &timing,
            from,
            to,
            (!is_reduced).then_some((&scale, if is_opening { "1" } else { &scale })),
            false,
        );
        let backdrop = animate(dialog, &timing, backdrop_from, to, None, true);
        if backdrop.is_none() && panel.is_some() {
            let _ = dialog
                .style()
                .set_property(BACKDROP_FROM, &backdrop_from.to_string());
            let _ =
                dialog.set_attribute(MOTION_ATTRIBUTE, if is_opening { "enter" } else { "exit" });
        }
        if panel.is_none() {
            self.complete(generation, leg);
            return;
        }
        let weak = Rc::downgrade(self);
        let finish = panel.as_ref().and_then(|panel| {
            Listener::attach(&panel.0, "finish", false, move |_| {
                if let Some(state) = weak.upgrade() {
                    state.complete(generation, leg);
                }
            })
        });
        let weak = Rc::downgrade(self);
        let timeout = Timeout::attach(&self.view, timing.duration_ms + 100.0, move || {
            if let Some(state) = weak.upgrade() {
                state.complete(generation, leg);
            }
        });
        self.playback.replace(Some(Playback {
            finish,
            timeout,
            _panel: panel,
            _backdrop: backdrop,
        }));
    }

    fn complete(&self, generation: u32, leg: Leg) {
        if self.generation.get() != generation {
            return;
        }
        if let Some(playback) = self.playback.borrow_mut().as_mut() {
            playback.finish.take();
            playback.timeout.take();
        }
        match leg {
            Leg::Entrance => {
                self.phase.set(Phase::Open);
                self.stop_motion();
            }
            Leg::Exit(cycle) => {
                // Leave the native modal transparent and inert until Dialog closes it.
                if self
                    .dialog
                    .as_ref()
                    .is_some_and(|dialog| !wants_open(dialog))
                {
                    self.publish(cycle);
                }
            }
        }
    }

    fn stop_motion(&self) {
        self.generation.set(self.generation.get().wrapping_add(1));
        self.playback.take();
        if let Some(dialog) = &self.dialog {
            let _ = dialog.remove_attribute(MOTION_ATTRIBUTE);
            let _ = dialog.style().remove_property(BACKDROP_FROM);
        }
    }

    fn keydown(&self, event: &DomEvent) {
        if self
            .dialog
            .as_ref()
            .is_some_and(|dialog| !wants_open(dialog) && dialog.matches(":modal").unwrap_or(false))
            && event
                .dyn_ref::<DomKeyboardEvent>()
                .is_some_and(|key| key.key() == "Escape")
        {
            block(event);
        }
    }

    fn pointerdown(&self, event: &DomEvent) {
        let Some(dialog) = self.owned_dialog(event) else {
            return;
        };
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        let should_block = !wants_open(dialog)
            || (self.phase.get() == Phase::Entering && is_action_group_pointer(event));
        if pointer.is_primary() {
            self.has_legacy_click_tail.set(should_block);
            if should_block || self.blocked_pointer.get() == Some(pointer.pointer_id()) {
                self.blocked_pointer
                    .set(should_block.then_some(pointer.pointer_id()));
            }
        }
        if should_block {
            block(event);
        }
    }

    fn click(&self, event: &DomEvent) {
        let Some(dialog) = self.owned_dialog(event) else {
            return;
        };
        if !wants_open(dialog) {
            block(event);
            return;
        }
        if !event
            .dyn_ref::<DomMouseEvent>()
            .is_some_and(|mouse| mouse.detail() > 0)
        {
            return;
        }
        let is_blocked_tail = if let Some(id) = property(event.as_ref(), "pointerId").as_f64() {
            self.blocked_pointer.get() == Some(id as i32)
        } else {
            self.has_legacy_click_tail.get()
        };
        if is_blocked_tail
            || (self.phase.get() == Phase::Entering && is_action_group_pointer(event))
        {
            block(event);
        }
        if is_blocked_tail {
            self.blocked_pointer.set(None);
            self.has_legacy_click_tail.set(false);
        }
    }

    fn owned_dialog(&self, event: &DomEvent) -> Option<&HtmlElement> {
        let dialog = self
            .dialog
            .as_ref()
            .filter(|dialog| dialog.has_attribute("open"))?;
        let target = event.target()?.dyn_into::<DomElement>().ok()?;
        (target.closest("dialog").ok().flatten().as_ref() == Some(dialog.as_ref()))
            .then_some(dialog)
    }
}

fn wants_open(dialog: &HtmlElement) -> bool {
    dialog.get_attribute("data-alert-open").as_deref() == Some("true")
}

fn focus(element: &DomElement) {
    if let Some(element) = element.dyn_ref::<HtmlElement>() {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
    }
}

fn block(event: &DomEvent) {
    event.prevent_default();
    event.stop_immediate_propagation();
}

fn alert_timing(dialog: &HtmlElement, is_opening: bool, is_reduced: bool) -> ThemeTiming {
    let (duration, easing, fallback) = if is_opening {
        (
            "--duration-medium-max",
            "--ease-entrance",
            TimingFallback {
                duration: "400ms",
                milliseconds: 400.0,
                missing_duration: None,
                easing: "cubic-bezier(0.24, 1, 0.4, 1)",
            },
        )
    } else {
        (
            "--duration-exit",
            "--ease-exit",
            TimingFallback {
                duration: "200ms",
                milliseconds: 200.0,
                missing_duration: None,
                easing: "cubic-bezier(0.3, 0, 0.6, 0.6)",
            },
        )
    };
    let mut timing = read_theme_timing_tokens(dialog, duration, easing, Some(fallback));
    if is_reduced {
        timing.duration_ms = timing.duration_ms.min(200.0);
        timing.easing = "ease-in-out".to_owned();
    }
    timing
}

fn animate(
    dialog: &HtmlElement,
    timing: &ThemeTiming,
    from: f64,
    to: f64,
    scale: Option<(&str, &str)>,
    is_backdrop: bool,
) -> Option<Animation> {
    let frame = |opacity: f64, scale: Option<&str>| {
        let frame = Object::new();
        Reflect::set(&frame, &"opacity".into(), &opacity.into()).ok()?;
        if let Some(scale) = scale {
            Reflect::set(&frame, &"scale".into(), &scale.into()).ok()?;
        }
        Some(frame)
    };
    let first = frame(from, scale.map(|(from, _)| from))?;
    let last = frame(to, scale.map(|(_, to)| to))?;
    let frames = Array::of2(first.as_ref(), last.as_ref());
    let options = Object::new();
    Reflect::set(&options, &"duration".into(), &timing.duration_ms.into()).ok()?;
    Reflect::set(
        &options,
        &"easing".into(),
        &JsValue::from_str(&timing.easing),
    )
    .ok()?;
    Reflect::set(&options, &"fill".into(), &"both".into()).ok()?;
    if is_backdrop {
        Reflect::set(&options, &"pseudoElement".into(), &"::backdrop".into()).ok()?;
    }
    let effect = Animation(
        dialog
            .unchecked_ref::<AlertElement>()
            .animate(&frames, &options)
            .ok()?,
    );
    if is_backdrop
        && property(&property(effect.0.as_ref(), "effect"), "pseudoElement")
            .as_string()
            .as_deref()
            != Some("::backdrop")
    {
        return None;
    }
    Some(effect)
}

fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

struct Playback {
    finish: Option<Listener>,
    timeout: Option<Timeout>,
    _panel: Option<Animation>,
    _backdrop: Option<Animation>,
}

struct Animation(NativeAnimation);
impl Drop for Animation {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    is_capture: bool,
    callback: Closure<dyn FnMut(DomEvent)>,
}
impl Listener {
    fn attach(
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: impl FnMut(DomEvent) + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        target
            .add_event_listener_with_callback_and_bool(
                name,
                callback.as_ref().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture,
            callback,
        })
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_ref().unchecked_ref(),
            self.is_capture,
        );
    }
}

struct Timeout {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}
impl Timeout {
    fn attach(view: &Window, delay: f64, callback: impl FnMut() + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        let handle = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay as i32,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}
impl Drop for Timeout {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}
