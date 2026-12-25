// The renderer owns this surface; the controller only leases its anchor and visibility.
use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent, KeyboardEvent, Node, PointerEvent, Window,
};

use super::native::{
    IntentTimer, anchor_name, copy_theme, css, description, event_node, hide, inline_style,
    is_open, overlaps, position_fallback, show, supports_anchors, top_open, track_open,
};
use crate::layer::gesture_counter::TruncationTapRecognizer;
use crate::layer::layer_surface_press::{
    LayerSurfaceLease, LayerSurfaceScope, register_layer_surface,
};
use crate::layer::use_touch_trigger::{has_disabled_label_control, is_action_trigger};
use crate::private_attributes::layer_root::mark_layer_root;
use crate::utils::ime::is_ime_key_event;
use crate::utils::input_stream::{
    InputClaim, InputListenerOptions, InputSubscription, InputSubscriptionOptions, listen_input,
    subscribe_input,
};
use crate::utils::shared_resize_observer::{ResizeSubscription, observe_resize};
use crate::utils::trigger_focus::is_focus_on_trigger;

#[wasm_bindgen]
extern "C" {
    type ConfigObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &ConfigObserver, target: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &ConfigObserver);
}

#[derive(Clone, Copy)]
pub(super) enum Command {
    Show,
    Hide,
}

pub(super) struct Standalone {
    state: Rc<RefCell<State>>,
    _observe: Closure<dyn Fn()>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Availability {
    Disabled,
    Uncontrolled,
    Controlled(bool),
}

#[derive(PartialEq, Eq)]
struct IntentConfig {
    availability: Availability,
    is_enabled: bool,
    focus: String,
    touch: String,
    show_delay: i32,
    hide_delay: i32,
}

struct State {
    weak: Weak<RefCell<Self>>,
    document: Document,
    view: Window,
    tip: Element,
    anchor: Option<Element>,
    anchor_name: String,
    is_native_position: bool,
    is_initial: bool,
    is_disposed: bool,
    is_touch_interaction: bool,
    is_held: bool,
    is_tap_open: bool,
    owns_description: bool,
    owns_indication: bool,
    is_hold_reported: bool,
    counted_focus: Option<EventTarget>,
    tap: TruncationTapRecognizer<Element>,
    timer: Option<IntentTimer>,
    resize: Vec<ResizeSubscription>,
    lease: Option<LayerSurfaceLease>,
    observer: Option<ConfigObserver>,
    listeners: Vec<InputSubscription>,
    config: IntentConfig,
    report: Rc<dyn Fn(bool)>,
    report_hold: Rc<dyn Fn(bool)>,
}

impl Standalone {
    pub(super) fn mount(
        id: &str,
        report: impl Fn(bool) + 'static,
        report_hold: impl Fn(bool) + 'static,
    ) -> Option<Self> {
        let view = web_sys::window()?;
        let document = view.document()?;
        let tip = document.get_element_by_id(id)?;
        if !Reflect::get(tip.as_ref(), &"showPopover".into()).is_ok_and(|show| show.is_function()) {
            return None;
        }
        mark_layer_root(&tip).ok()?;
        let _ = tip.remove_attribute("data-tooltip-held-visible");
        let anchor_name = format!("--{id}");
        let is_native_position = supports_anchors(&view);
        if is_native_position && let Some(style) = inline_style(&tip) {
            let _ = tip.set_attribute("data-tooltip-native-position", "");
            let _ = style.set_property("position-anchor", &anchor_name);
        }
        let state = Rc::new_cyclic(|weak| {
            RefCell::new(State {
                weak: weak.clone(),
                document: document.clone(),
                view: view.clone(),
                tip: tip.clone(),
                anchor: None,
                anchor_name,
                is_native_position,
                is_initial: true,
                is_disposed: false,
                is_touch_interaction: false,
                is_held: false,
                is_tap_open: false,
                owns_description: false,
                owns_indication: false,
                is_hold_reported: false,
                counted_focus: None,
                tap: TruncationTapRecognizer::default(),
                timer: None,
                resize: Vec::new(),
                lease: None,
                observer: None,
                listeners: Vec::new(),
                config: read_config(&tip),
                report: Rc::new(report),
                report_hold: Rc::new(report_hold),
            })
        });
        let weak = Rc::downgrade(&state);
        let observe = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                let mut state = state.borrow_mut();
                let was_held = state.is_hold_reported;
                state.sync();
                let withdrawal = (was_held && state.is_disposed).then(|| state.report_hold.clone());
                drop(state);
                if let Some(withdrawal) = withdrawal {
                    withdrawal(false);
                }
            }
        });
        let observer = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let observer: ConfigObserver = Reflect::construct(&observer, &Array::of1(observe.as_ref()))
            .ok()?
            .unchecked_into();
        let subscriptions = listeners(&state, &document, &view, &tip)?;
        let result = Self {
            state,
            _observe: observe,
        };
        {
            let mut state = result.state.borrow_mut();
            state.listeners = subscriptions;
            state.observer = Some(observer);
            let observer = state.observer.as_ref()?;
            observer
                .observe(
                    &tip,
                    &observe_options(
                        false,
                        &[
                            "data-tooltip-anchor",
                            "data-tooltip-wraps-element",
                            "data-tooltip-indication",
                            "data-tooltip-enabled",
                            "data-tooltip-open",
                            "data-tooltip-focus",
                            "data-tooltip-touch",
                            "data-tooltip-delay",
                            "data-tooltip-hide-delay",
                            "data-placement",
                            "data-alignment",
                        ],
                    ),
                )
                .ok()?;
            observer
                .observe(
                    &document,
                    &observe_options(true, &["id", "dir", "aria-describedby"]),
                )
                .ok()?;
            state.sync();
        }
        Some(result)
    }

    pub(super) fn command(&self, command: Command) {
        let mut state = self.state.borrow_mut();
        if state.is_disposed {
            return;
        }
        match command {
            Command::Show if state.can_reveal() => {
                state.is_held = true;
                state.request(true, true);
            }
            Command::Show => {}
            Command::Hide => state.request(false, true),
        }
    }
}

impl Drop for Standalone {
    fn drop(&mut self) {
        self.state.borrow_mut().dispose();
    }
}

fn observe_options(is_document: bool, attributes: &[&str]) -> Object {
    let options = Object::new();
    let names: Array = attributes
        .iter()
        .map(|value| JsValue::from_str(value))
        .collect();
    let _ = Reflect::set(&options, &"attributes".into(), &JsValue::TRUE);
    let _ = Reflect::set(&options, &"attributeFilter".into(), &names);
    if is_document {
        let _ = Reflect::set(&options, &"subtree".into(), &JsValue::TRUE);
        let _ = Reflect::set(&options, &"childList".into(), &JsValue::TRUE);
    }
    options
}

fn read_config(tip: &Element) -> IntentConfig {
    let is_enabled = tip.get_attribute("data-tooltip-enabled").as_deref() == Some("true");
    IntentConfig {
        availability: match tip.get_attribute("data-tooltip-open") {
            Some(value) => Availability::Controlled(value == "true"),
            None if is_enabled => Availability::Uncontrolled,
            None => Availability::Disabled,
        },
        is_enabled,
        focus: tip.get_attribute("data-tooltip-focus").unwrap_or_default(),
        touch: tip.get_attribute("data-tooltip-touch").unwrap_or_default(),
        show_delay: tip
            .get_attribute("data-tooltip-delay")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        hide_delay: tip
            .get_attribute("data-tooltip-hide-delay")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
    }
}

fn listeners(
    state: &Rc<RefCell<State>>,
    document: &Document,
    view: &Window,
    tip: &Element,
) -> Option<Vec<InputSubscription>> {
    let mut held = Vec::new();
    let capture = InputListenerOptions {
        is_capture: true,
        ..Default::default()
    };
    let passive = InputListenerOptions {
        is_passive: true,
        ..Default::default()
    };
    let capture_passive = InputListenerOptions {
        is_passive: true,
        ..capture
    };
    let viewport = Reflect::get(view.as_ref(), &"visualViewport".into())
        .ok()
        .and_then(|value| value.dyn_into::<EventTarget>().ok());
    let entries: [(&EventTarget, &str, InputListenerOptions<'_>); 14] = [
        (document.as_ref(), "pointerover", capture),
        (document.as_ref(), "pointerout", capture),
        (document.as_ref(), "focusin", capture),
        (document.as_ref(), "focusout", capture),
        (document.as_ref(), "pointerdown", capture_passive),
        (document.as_ref(), "pointerup", capture_passive),
        (document.as_ref(), "pointermove", capture_passive),
        (document.as_ref(), "pointercancel", capture_passive),
        (document.as_ref(), "click", capture),
        (document.as_ref(), "scroll", capture_passive),
        (tip.as_ref(), "pointerenter", Default::default()),
        (tip.as_ref(), "pointerleave", Default::default()),
        (tip.as_ref(), "click", Default::default()),
        (view.as_ref(), "resize", passive),
    ];
    for (target, kind, options) in entries.into_iter().chain(
        viewport
            .iter()
            .flat_map(|viewport| [(viewport, "resize", passive), (viewport, "scroll", passive)]),
    ) {
        let weak = Rc::downgrade(state);
        let tip_target: &EventTarget = tip.as_ref();
        let is_surface = target == tip_target;
        let is_viewport = viewport.as_ref() == Some(target);
        held.push(
            listen_input(
                target,
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        state
                            .borrow_mut()
                            .event(kind, event, is_surface, is_viewport);
                    }
                    Ok(())
                },
                options,
            )
            .ok()?,
        );
    }
    let weak = Rc::downgrade(state);
    held.push(
        subscribe_input(
            view,
            "keydown",
            move |event| {
                Ok(weak.upgrade().map_or(InputClaim::Continue, |state| {
                    state.borrow_mut().keydown(&event)
                }))
            },
            InputSubscriptionOptions {
                can_cancel: true,
                is_first: true,
            },
        )
        .ok()?,
    );
    Some(held)
}

fn is_contact(event: &PointerEvent) -> bool {
    matches!(event.pointer_type().as_str(), "touch" | "pen")
}
fn working_control(target: Option<&Node>) -> bool {
    let selector = "button,a[href],area[href],input,select,textarea,summary,label,[role],[contenteditable],[aria-disabled]";
    let mut control = target
        .and_then(|target| target.dyn_ref::<Element>())
        .and_then(|target| target.closest(selector).ok().flatten());
    while let Some(node) = control {
        if node
            .matches(":disabled,[aria-disabled=\"true\"]")
            .unwrap_or(false)
            || has_disabled_label_control(&node)
        {
            return false;
        }
        if is_action_trigger(&node) {
            return true;
        }
        control = node
            .parent_element()
            .and_then(|parent| parent.closest(selector).ok().flatten());
    }
    false
}

impl State {
    fn can_reveal(&self) -> bool {
        !self.is_disposed
            && self.config.is_enabled
            && self
                .anchor
                .as_ref()
                .is_some_and(|anchor| anchor.is_connected())
    }
    fn is_controlled(&self) -> bool {
        matches!(self.config.availability, Availability::Controlled(_))
    }
    fn inside_anchor(&self, node: Option<&Node>) -> bool {
        self.anchor
            .as_ref()
            .is_some_and(|anchor| anchor.contains(node))
    }
    fn inside(&self, node: Option<&Node>) -> bool {
        self.inside_anchor(node) || self.tip.contains(node)
    }

    fn notify(&self, value: bool, is_hold: bool) {
        let weak = self.weak.clone();
        let callback = if is_hold {
            self.report_hold.clone()
        } else {
            self.report.clone()
        };
        let task = Closure::once_into_js(move || {
            if weak
                .upgrade()
                .is_some_and(|state| !state.borrow().is_disposed)
            {
                callback(value);
            }
        });
        self.view.queue_microtask(task.unchecked_ref());
    }

    fn update_hold(&mut self) {
        let next = self.is_held && self.can_reveal() && is_open(&self.tip);
        if !self.is_disposed && next != self.is_hold_reported {
            self.is_hold_reported = next;
            let _ = self.tip.set_attribute(
                "data-tooltip-held-visible",
                if next { "true" } else { "false" },
            );
            self.notify(next, true);
        }
    }

    fn set_visible(&mut self, next: bool, should_notify: bool) {
        if !next {
            self.is_held = false;
            self.is_tap_open = false;
            self.lease = None;
            track_open(&self.tip, false);
            if self.is_native_position
                && let Some(anchor) = &self.anchor
            {
                anchor_name(anchor, &self.anchor_name, false);
            }
        }
        if next != is_open(&self.tip) {
            if next {
                let Some(anchor) = self.anchor.as_ref().filter(|anchor| anchor.is_connected())
                else {
                    return;
                };
                self.update_theme();
                if self.is_native_position {
                    anchor_name(anchor, &self.anchor_name, true);
                }
                if !show(&self.tip) {
                    if self.is_native_position {
                        anchor_name(anchor, &self.anchor_name, false);
                    }
                    return;
                }
                self.lease =
                    register_layer_surface(&self.tip, Some(anchor), LayerSurfaceScope::ElementOnly);
                track_open(&self.tip, true);
                self.position();
            } else {
                hide(&self.tip);
            }
            if should_notify {
                self.notify(next, false);
            }
        }
        self.update_hold();
    }

    fn request(&mut self, next: bool, should_report_controlled: bool) {
        self.timer = None;
        if next && !self.can_reveal() {
            return;
        }
        if !next {
            self.is_tap_open = false;
            self.is_held = false;
        }
        if !self.is_controlled() {
            self.set_visible(next, true);
        } else if should_report_controlled {
            self.notify(next, false);
        }
        self.update_hold();
    }

    fn later(&mut self, next: bool, delay: i32) {
        let weak = self.weak.clone();
        self.timer = IntentTimer::new(&self.view, delay, move || {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().request(next, false);
            }
        });
    }

    fn schedule_hide(&mut self, related: Option<&Node>, is_focus: bool) {
        if self.is_controlled() || self.is_tap_open || self.is_held || self.inside(related) {
            return;
        }
        self.timer = None;
        if is_open(&self.tip) {
            let delay = if self.config.hide_delay != 0 {
                self.config.hide_delay
            } else if is_focus {
                0
            } else {
                100
            };
            self.later(false, delay);
        }
    }

    fn update_theme(&self) {
        if let Some(anchor) = &self.anchor {
            copy_theme(
                anchor,
                &self.tip,
                &[
                    "direction",
                    "color-scheme",
                    "--color-background-inverted",
                    "--color-background-surface",
                    "--radius-container",
                    "--font-family-body",
                    "--text-body-size",
                    "--text-body-leading",
                    "--spacing-1",
                    "--spacing-2",
                ],
            );
        }
    }

    fn position(&mut self) {
        let Some(anchor) = self.anchor.as_ref().filter(|anchor| anchor.is_connected()) else {
            return;
        };
        if !is_open(&self.tip) {
            return;
        }
        if self.is_native_position && overlaps(anchor, &self.tip) {
            anchor_name(anchor, &self.anchor_name, false);
            self.is_native_position = false;
            let _ = self.tip.remove_attribute("data-tooltip-native-position");
            let _ = self
                .tip
                .set_attribute("data-tooltip-position-fallback", "trigger-overlap");
            if let Some(style) = inline_style(&self.tip) {
                for (name, value) in [
                    ("position-anchor", "auto"),
                    ("position-area", "none"),
                    ("position-try-fallbacks", "none"),
                    ("place-self", "auto"),
                    ("margin", "0"),
                ] {
                    let _ = style.set_property(name, value);
                }
            }
            self.observe_size();
        }
        if !self.is_native_position
            && let Some(anchor) = &self.anchor
        {
            let gap = self
                .view
                .get_computed_style(&self.tip)
                .ok()
                .flatten()
                .and_then(|style| {
                    css(&style, "padding-block-start")
                        .trim_end_matches("px")
                        .parse()
                        .ok()
                })
                .unwrap_or(0.0);
            position_fallback(
                anchor,
                &self.tip,
                &self.tip.get_attribute("data-placement").unwrap_or_default(),
                &self.tip.get_attribute("data-alignment").unwrap_or_default(),
                gap,
            );
        }
    }

    fn observe_size(&mut self) {
        if self.is_native_position {
            return;
        }
        let Some(anchor) = &self.anchor else { return };
        let weak = self.weak.clone();
        let callback = Rc::new(move |_| {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().position();
            }
        });
        self.resize = [anchor, &self.tip]
            .into_iter()
            .filter_map(|element| observe_resize(element, callback.clone(), true))
            .collect();
    }

    fn detach(&mut self) {
        self.timer = None;
        self.tap.forget();
        self.counted_focus = None;
        self.set_visible(false, false);
        if let Some(anchor) = &self.anchor {
            if self.owns_description {
                description(anchor, &self.tip.id(), false);
            }
            if self.owns_indication {
                let _ = anchor.remove_attribute("data-astryx-tooltip-indication");
            }
        }
        self.owns_description = false;
        self.owns_indication = false;
        self.resize.clear();
    }

    fn dispose(&mut self) {
        if !self.is_disposed {
            self.is_disposed = true;
            self.is_hold_reported = false;
            if let Some(observer) = self.observer.take() {
                observer.disconnect();
            }
            self.listeners.clear();
            self.detach();
            self.anchor = None;
            if let Some(style) = inline_style(&self.tip) {
                for name in [
                    "position-anchor",
                    "position-area",
                    "position-try-fallbacks",
                    "place-self",
                    "margin",
                    "left",
                    "top",
                ] {
                    let _ = style.remove_property(name);
                }
            }
            for name in [
                "data-tooltip-held-visible",
                "data-tooltip-native-position",
                "data-tooltip-position-fallback",
            ] {
                let _ = self.tip.remove_attribute(name);
            }
        }
    }

    fn sync(&mut self) {
        if !self.tip.is_connected() {
            self.dispose();
        }
        if self.is_disposed {
            return;
        }
        let host = self
            .tip
            .get_attribute("data-tooltip-anchor")
            .unwrap_or_else(|| format!("{}-host", self.tip.id()));
        let anchor = self.document.get_element_by_id(&host).and_then(|host| {
            if self.tip.has_attribute("data-tooltip-wraps-element") {
                host.first_element_child()
            } else {
                Some(host)
            }
        });
        if anchor != self.anchor {
            self.detach();
            self.anchor = anchor;
            self.observe_size();
        }
        let Some(anchor) = &self.anchor else { return };
        let config = read_config(&self.tip);
        if self.config != config {
            self.timer = None;
            self.tap.forget();
            self.config = config;
        }
        if self.can_reveal() || self.config.availability == Availability::Controlled(true) {
            self.owns_description |= description(anchor, &self.tip.id(), true);
        } else if self.owns_description {
            description(anchor, &self.tip.id(), false);
            self.owns_description = false;
        }
        let indication = "data-astryx-tooltip-indication";
        if self.tip.has_attribute("data-tooltip-indication") {
            if !anchor.has_attribute(indication) && anchor.set_attribute(indication, "").is_ok() {
                self.owns_indication = true;
            }
        } else if self.owns_indication {
            let _ = anchor.remove_attribute(indication);
            self.owns_indication = false;
        }
        match self.config.availability {
            Availability::Controlled(next) if next != is_open(&self.tip) => {
                self.set_visible(next, true)
            }
            Availability::Controlled(_) => self.update_hold(),
            Availability::Disabled => self.set_visible(false, true),
            Availability::Uncontrolled
                if self.is_initial && self.tip.has_attribute("data-tooltip-default-open") =>
            {
                self.set_visible(true, true)
            }
            Availability::Uncontrolled => {}
        }
        if is_open(&self.tip) {
            self.update_theme();
            self.position();
        }
        self.is_initial = false;
    }

    fn keydown(&mut self, event: &Event) -> InputClaim {
        self.is_touch_interaction = false;
        self.tap.forget();
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return InputClaim::Continue;
        };
        if key.key() != "Escape"
            || is_ime_key_event(key)
            || event.default_prevented()
            || !top_open(&self.tip)
        {
            return InputClaim::Continue;
        }
        self.request(false, true);
        event.prevent_default();
        event.stop_propagation();
        InputClaim::Claim
    }

    fn event(&mut self, kind: &str, event: Event, is_surface: bool, is_viewport: bool) {
        if self.is_disposed {
            return;
        }
        if is_viewport || kind == "resize" {
            self.position();
            return;
        }
        let node = event_node(event.target());
        let inside = self.inside_anchor(node.as_ref());
        if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
            let contact = is_contact(pointer);
            let related = event_node(pointer.related_target());
            let coordinate = |key: &str| {
                Reflect::get(pointer.as_ref(), &key.into())
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or_default()
            };
            let point = (coordinate("clientX"), coordinate("clientY"));
            match kind {
                "pointerover" if inside && !self.inside_anchor(related.as_ref()) && !contact => {
                    self.timer = None;
                    if self.can_reveal() && !self.is_controlled() && !is_open(&self.tip) {
                        self.later(true, self.config.show_delay);
                    }
                }
                "pointerout" if inside && !contact => self.schedule_hide(related.as_ref(), false),
                "pointerenter" if !contact => self.timer = None,
                "pointerleave" if !contact => self.schedule_hide(related.as_ref(), false),
                "pointerdown" => {
                    self.is_touch_interaction = contact;
                    self.tap.forget();
                    if inside && pointer.is_primary() && pointer.button() == 0 {
                        self.timer = None;
                        if contact {
                            if let Some(anchor) = &self.anchor {
                                self.tap.press(
                                    anchor.clone(),
                                    pointer.pointer_id(),
                                    point,
                                    true,
                                    0,
                                );
                            }
                        } else if !self.is_held && !self.is_controlled() {
                            self.request(false, false);
                        }
                    }
                }
                "pointerup" => {
                    self.tap.release(pointer.pointer_id(), |anchor| {
                        anchor.contains(node.as_ref())
                    });
                    if pointer.is_primary()
                        && pointer.button() == 0
                        && !self.inside(node.as_ref())
                        && (self.is_tap_open || self.is_held)
                    {
                        self.request(false, self.is_held);
                    }
                }
                "pointermove" => self.tap.move_pointer(pointer.pointer_id(), point),
                "pointercancel" => self.tap.cancel(pointer.pointer_id()),
                _ => {}
            }
        }
        match kind {
            "click" if is_surface => {
                event.prevent_default();
                event.stop_propagation();
            }
            "click" => {
                let did_tap = self
                    .tap
                    .click(|anchor| anchor.is_connected() && anchor.contains(node.as_ref()))
                    .is_some();
                if did_tap
                    && self.can_reveal()
                    && !self.is_controlled()
                    && !self.is_held
                    && self.config.touch != "none"
                    && (self.config.touch != "auto" || !working_control(node.as_ref()))
                {
                    self.request(!self.is_tap_open, false);
                    self.is_tap_open = is_open(&self.tip);
                }
            }
            "focusin"
                if inside
                    && self.can_reveal()
                    && !self.is_touch_interaction
                    && self.config.focus != "never" =>
            {
                let is_focus = node
                    .as_ref()
                    .and_then(|target| target.dyn_ref::<Element>())
                    .is_some_and(|target| target.matches(":focus-visible").unwrap_or(false));
                let counts = self.config.focus == "always"
                    || self
                        .anchor
                        .as_ref()
                        .is_some_and(|anchor| is_focus_on_trigger(event.target().as_ref(), anchor));
                if is_focus && counts {
                    self.counted_focus = event.target();
                    if !self.is_controlled() || !is_open(&self.tip) {
                        self.request(true, true);
                    }
                }
            }
            "focusout" if inside => {
                let was_counted =
                    self.counted_focus.is_some() && self.counted_focus == event.target();
                if was_counted {
                    self.counted_focus = None;
                }
                let related = event_node(
                    event
                        .dyn_ref::<FocusEvent>()
                        .and_then(FocusEvent::related_target),
                );
                if !self.inside(related.as_ref()) {
                    if self.is_held && related.is_some() {
                        self.request(false, true);
                    } else if was_counted {
                        self.schedule_hide(related.as_ref(), true);
                    }
                }
            }
            "scroll" => {
                self.tap.forget();
                if (self.is_tap_open || self.is_held) && !self.inside(node.as_ref()) {
                    self.request(false, self.is_held);
                } else {
                    self.position();
                }
            }
            _ => {}
        }
    }
}
