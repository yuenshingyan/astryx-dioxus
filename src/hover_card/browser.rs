use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::EventHandler;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    CssStyleDeclaration, Document, Element, Event, EventTarget, FocusEvent, FocusOptions,
    KeyboardEvent, Node, PointerEvent, Window,
};

use super::use_hover_card::{HoverCardFocusTrigger, HoverCardTouchTrigger};
use crate::layer::anchor_name::{ANCHOR_NAME, add_anchor_name, anchor_names, remove_anchor_name};
use crate::layer::gesture_counter::TruncationTapRecognizer;
use crate::layer::layer_host::resolve_layer_portal_target;
use crate::layer::layer_surface_press::{
    LayerSurfaceLease, LayerSurfaceScope, layer_surface_owner, register_layer_surface,
};
use crate::layer::popover_operations::{
    BrowserHide, after_popover_operations, has_popover_operations, run_popover_operation,
};
use crate::layer::use_touch_trigger::{has_disabled_label_control, is_action_trigger};
use crate::layer::{EscapeBehavior, LayerDismissal};
use crate::private_attributes::layer_root::mark_layer_root;
use crate::utils::flat_tree::{contains_along_flat_tree, parent_across_shadow};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::trigger_focus::is_focus_on_trigger;

const CONTROL: &str = "button,a[href],area[href],input,select,textarea,summary,label,[role],[contenteditable],[aria-disabled]";
const OPEN_SURFACE: &str = ":popover-open,dialog[open]";

#[wasm_bindgen]
extern "C" {
    type NativePopover;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show(this: &NativePopover, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide(this: &NativePopover) -> Result<(), JsValue>;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) struct Controller(Rc<State>);

struct State {
    id: String,
    marker: Element,
    card: Element,
    origin: Node,
    document: Document,
    view: Window,
    request: EventHandler<bool>,
    report: EventHandler<bool>,
    trigger: RefCell<Option<Trigger>>,
    position: RefCell<Option<Position>>,
    layer: RefCell<Option<LayerSurfaceLease>>,
    dismissal: RefCell<LayerDismissal>,
    depth: Cell<usize>,
    browser_hide: RefCell<Option<BrowserHide>>,
    is_replay_pending: Cell<bool>,
    last_focused: RefCell<Option<Element>>,
    tap: RefCell<TruncationTapRecognizer<Element>>,
    timer: RefCell<Option<IntentTimer>>,
    is_hovering_trigger: Cell<bool>,
    is_hovering_card: Cell<bool>,
    is_focus_counted: Cell<bool>,
    is_restoring_focus: Cell<bool>,
    is_tap_open: Cell<bool>,
    is_touch_interaction: Cell<bool>,
    is_disposed: Cell<bool>,
    listeners: RefCell<Vec<InputSubscription>>,
    observer: RefCell<Option<Observer>>,
    direction: RefCell<Option<Observer>>,
    direction_ancestors: RefCell<Vec<Node>>,
}

struct Trigger {
    element: Element,
    _listeners: Vec<InputSubscription>,
}

struct Position {
    element: Element,
    name: String,
    anchor: Option<PositionAnchor>,
}

struct PositionAnchor {
    style: CssStyleDeclaration,
    previous: String,
    installed: String,
    priority: String,
}

impl Position {
    fn new(element: Element, id: &str) -> Self {
        let name = format!("--{id}");
        let anchor = PositionAnchor::install(&element, &name);
        Self {
            element,
            name,
            anchor,
        }
    }
}

impl Drop for Position {
    fn drop(&mut self) {
        if let Some(anchor) = &self.anchor {
            anchor.remove(&self.name);
        }
    }
}

impl PositionAnchor {
    fn install(element: &Element, name: &str) -> Option<Self> {
        let style: CssStyleDeclaration = field(element.as_ref(), "style").dyn_into().ok()?;
        let previous = style.get_property_value(ANCHOR_NAME).ok()?;
        if anchor_names(&previous).any(|existing| existing == name) {
            return None;
        }
        let priority = style.get_property_priority(ANCHOR_NAME);
        add_anchor_name(&style, name).ok()?;
        let installed = style.get_property_value(ANCHOR_NAME).ok()?;
        Some(Self {
            style,
            previous,
            installed,
            priority,
        })
    }

    fn remove(&self, name: &str) {
        // Restore the original declaration only if no other layer or caller edited it.
        if self
            .style
            .get_property_value(ANCHOR_NAME)
            .is_ok_and(|value| value == self.installed)
            && self.style.get_property_priority(ANCHOR_NAME) == self.priority
        {
            let _ =
                self.style
                    .set_property_with_priority(ANCHOR_NAME, &self.previous, &self.priority);
        } else {
            let _ = remove_anchor_name(&self.style, name);
        }
    }
}

struct Observer {
    native: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observer {
    fn new(view: &Window, callback: impl Fn() + 'static) -> Result<Self, JsValue> {
        let callback = Closure::<dyn Fn()>::own_aborting(callback);
        let constructor: Function = field(view.as_ref(), "MutationObserver").dyn_into()?;
        let native =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        Ok(Self {
            native,
            _callback: callback,
        })
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

struct IntentTimer {
    view: Window,
    handle: i32,
    _callback: Closure<dyn Fn()>,
}

impl IntentTimer {
    fn start(view: &Window, delay: i32, callback: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::<dyn Fn()>::own_aborting(callback);
        let handle = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}

impl Drop for IntentTimer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}

impl Controller {
    pub(super) fn mount(
        marker: Element,
        id: &str,
        depth: usize,
        request: EventHandler<bool>,
        report: EventHandler<bool>,
    ) -> Option<Self> {
        let card = marker.first_element_child().or_else(|| {
            let content = field(marker.as_ref(), "content");
            field(&content, "firstElementChild").dyn_into().ok()
        })?;
        if !field(card.as_ref(), "showPopover").is_function() {
            return None;
        }
        let origin = card.parent_node()?;
        let document = marker.owner_document()?;
        let view = document.default_view()?;
        mark_layer_root(&card).ok()?;
        let controller = Self(Rc::new_cyclic(|weak: &Weak<State>| {
            let presence = weak.clone();
            let dismiss = weak.clone();
            let escape_target = weak.clone();
            let dismissal = LayerDismissal::new(
                move || {
                    presence
                        .upgrade()
                        .is_some_and(|state| state.card.is_connected() && state.is_open())
                },
                move || {
                    if let Some(state) = dismiss.upgrade() {
                        state.request(false);
                    }
                },
            )
            .with_escape_target(move |event| {
                escape_target
                    .upgrade()
                    .is_some_and(|state| state.owns_escape_target(&event))
            });
            State {
                id: id.to_owned(),
                marker,
                card,
                origin,
                document,
                view,
                request,
                report,
                trigger: RefCell::new(None),
                position: RefCell::new(None),
                layer: RefCell::new(None),
                depth: Cell::new(depth),
                dismissal: RefCell::new(dismissal),
                browser_hide: RefCell::new(None),
                is_replay_pending: Cell::new(false),
                last_focused: RefCell::new(None),
                tap: RefCell::new(TruncationTapRecognizer::default()),
                timer: RefCell::new(None),
                is_hovering_trigger: Cell::new(false),
                is_hovering_card: Cell::new(false),
                is_focus_counted: Cell::new(false),
                is_restoring_focus: Cell::new(false),
                is_tap_open: Cell::new(false),
                is_touch_interaction: Cell::new(false),
                is_disposed: Cell::new(false),
                listeners: RefCell::new(Vec::new()),
                observer: RefCell::new(None),
                direction: RefCell::new(None),
                direction_ancestors: RefCell::new(Vec::new()),
            }
        }));
        let state = &controller.0;
        state.host_surface().ok()?;
        *state.listeners.borrow_mut() = state.listen().ok()?;
        *state.observer.borrow_mut() = Some(state.observe().ok()?);
        let weak = Rc::downgrade(state);
        *state.direction.borrow_mut() = Some(
            Observer::new(&state.view, move || {
                if let Some(state) = weak
                    .upgrade()
                    .filter(|state| !state.is_disposed.get() && state.is_open())
                {
                    state.sync_direction();
                }
            })
            .ok()?,
        );
        state.sync();
        Some(controller)
    }

    pub(super) fn set_depth(&self, depth: usize) {
        self.0.depth.set(depth);
        self.0.set_dismissal(self.0.is_open());
    }

    // False means the render host has not mounted or has already gone away.
    pub(super) fn command(&self, next: bool) -> bool {
        if self.0.is_disposed.get() {
            return false;
        }
        if !self.0.is_controlled() {
            self.0.request(next);
        }
        true
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.0.dispose();
    }
}

impl State {
    fn host_surface(&self) -> Result<(), JsValue> {
        // Reparent the actual mounted node, not a copy: Dioxus keeps its node
        // ID and the delegated listeners stay within the renderer's root.
        if let Some(target) = resolve_layer_portal_target(self.marker.parent_element()) {
            target.append_child(&self.card)?;
        } else {
            let parent = self
                .marker
                .parent_node()
                .ok_or_else(|| JsValue::from_str("Hover card marker has no parent"))?;
            parent.insert_before(&self.card, Some(&self.marker))?;
        }
        Ok(())
    }

    fn observe(self: &Rc<Self>) -> Result<Observer, JsValue> {
        let weak = Rc::downgrade(self);
        let observer = Observer::new(&self.view, move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        })?;
        observer
            .native
            .observe(&self.card, &observer_options(false, &["data-open"])?)?;
        observer.native.observe(
            &self.document,
            &observer_options(
                true,
                &[
                    "id",
                    "data-hover-text",
                    "data-hover-anchor",
                    "data-hover-wrapped",
                ],
            )?,
        )?;
        Ok(observer)
    }

    fn listen(self: &Rc<Self>) -> Result<Vec<InputSubscription>, JsValue> {
        let capture = InputListenerOptions {
            is_capture: true,
            ..Default::default()
        };
        let capture_passive = InputListenerOptions {
            is_passive: true,
            ..capture
        };
        let bubble = InputListenerOptions::default();
        let mut listeners = Vec::new();
        for (kind, options) in [
            ("pointerdown", capture),
            ("pointerup", capture),
            ("pointercancel", capture),
            ("pointermove", capture_passive),
            ("scroll", capture_passive),
            ("keydown", capture),
            ("click", capture),
            ("click", bubble),
        ] {
            let weak = Rc::downgrade(self);
            listeners.push(listen_input(
                self.document.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade().filter(|state| !state.is_disposed.get()) {
                        state.on_document_event(kind, &event, options.is_capture);
                    }
                    Ok(())
                },
                options,
            )?);
        }
        for kind in [
            "pointerenter",
            "pointerleave",
            "focusin",
            "focusout",
            "beforetoggle",
            "toggle",
        ] {
            let weak = Rc::downgrade(self);
            listeners.push(listen_input(
                self.card.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade().filter(|state| !state.is_disposed.get()) {
                        state.on_surface_event(kind, &event);
                    }
                    Ok(())
                },
                bubble,
            )?);
        }
        Ok(listeners)
    }

    fn trigger(&self) -> Option<Element> {
        self.trigger
            .borrow()
            .as_ref()
            .map(|trigger| trigger.element.clone())
    }

    fn position(&self) -> Option<Element> {
        self.position
            .borrow()
            .as_ref()
            .map(|position| position.element.clone())
    }

    fn contains(&self, target: Option<&EventTarget>) -> bool {
        owns(&self.card, target) || self.trigger().is_some_and(|trigger| owns(&trigger, target))
    }

    fn is_open(&self) -> bool {
        matches(&self.card, ":popover-open")
    }

    fn is_controlled(&self) -> bool {
        yes(&self.card, "data-hover-controlled")
    }

    fn can_reveal(&self) -> bool {
        !self.is_controlled() && yes(&self.card, "data-hover-enabled")
    }

    fn focus_policy(&self) -> HoverCardFocusTrigger {
        match self.card.get_attribute("data-hover-focus").as_deref() {
            Some("always") => HoverCardFocusTrigger::Always,
            Some("never") => HoverCardFocusTrigger::Never,
            _ => HoverCardFocusTrigger::Auto,
        }
    }

    fn touch_policy(&self) -> HoverCardTouchTrigger {
        match self.card.get_attribute("data-hover-touch").as_deref() {
            Some("tap") => HoverCardTouchTrigger::Tap,
            Some("none") => HoverCardTouchTrigger::None,
            _ => HoverCardTouchTrigger::Auto,
        }
    }

    fn request(&self, open: bool) {
        self.cancel_intent();
        if !open {
            self.is_tap_open.set(false);
        }
        self.request.call(open);
    }

    fn cancel_intent(&self) {
        self.timer.borrow_mut().take();
    }

    fn schedule(self: &Rc<Self>, open: bool) {
        self.cancel_intent();
        if if open {
            !self.can_reveal()
        } else {
            self.is_controlled() || self.is_tap_open.get()
        } {
            return;
        }
        let attribute = if open {
            "data-hover-delay"
        } else {
            "data-hide-delay"
        };
        let delay = self
            .card
            .get_attribute(attribute)
            .and_then(|delay| delay.parse::<u32>().ok())
            .unwrap_or_default() as i32;
        let weak = Rc::downgrade(self);
        *self.timer.borrow_mut() = IntentTimer::start(&self.view, delay, move || {
            if let Some(state) = weak.upgrade().filter(|state| !state.is_disposed.get()) {
                state.cancel_intent();
                let still_pending = if open {
                    state.can_reveal() && state.is_hovering_trigger.get()
                } else {
                    !state.is_controlled()
                        && !state.is_tap_open.get()
                        && !state.is_hovering_trigger.get()
                        && !state.is_hovering_card.get()
                        && !state.has_focus_inside()
                };
                if still_pending {
                    state.request(open);
                }
            }
        });
    }

    fn has_focus_inside(&self) -> bool {
        self.document
            .active_element()
            .is_some_and(|focused| contains_along_flat_tree(&self.card, &focused))
    }

    fn bind_trigger(self: &Rc<Self>, element: Option<Element>) {
        if element == self.trigger() {
            return;
        }
        self.trigger.borrow_mut().take();
        self.tap.borrow_mut().forget();
        self.cancel_intent();
        self.is_hovering_trigger.set(false);
        self.is_focus_counted.set(false);
        self.last_focused.borrow_mut().take();
        let Some(element) = element else { return };
        let mut listeners = Vec::new();
        for kind in ["pointerenter", "pointerleave", "focusin", "focusout"] {
            let weak = Rc::downgrade(self);
            let target = element.clone();
            let Ok(listener) = listen_input(
                element.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade().filter(|state| !state.is_disposed.get()) {
                        state.on_trigger_event(kind, &event, &target);
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            ) else {
                return;
            };
            listeners.push(listener);
        }
        *self.trigger.borrow_mut() = Some(Trigger {
            element,
            _listeners: listeners,
        });
    }

    fn bind_position(&self, element: Option<Element>) {
        if element != self.position() {
            self.position.borrow_mut().take();
            *self.position.borrow_mut() = element.map(|element| Position::new(element, &self.id));
        }
    }

    fn source(&self) -> Option<Element> {
        self.position().or_else(|| self.trigger())
    }

    fn sync_direction(&self) {
        let direction = self
            .source()
            .and_then(|source| self.view.get_computed_style(&source).ok().flatten())
            .and_then(|style| style.get_property_value("direction").ok())
            .unwrap_or_default();
        if self.card.get_attribute("dir").as_deref() != Some(&direction) {
            let _ = self.card.set_attribute("dir", &direction);
        }
    }

    fn bind_direction(&self) {
        let ancestors: Vec<_> = std::iter::successors(
            self.source().map(|node| node.unchecked_into::<Node>()),
            parent_across_shadow,
        )
        .collect();
        if *self.direction_ancestors.borrow() == ancestors {
            return;
        }
        if let Some(direction) = self.direction.borrow().as_ref() {
            direction.native.disconnect();
            if let Ok(options) = observer_options(false, &["dir", "class", "style"]) {
                for ancestor in &ancestors {
                    let _ = direction.native.observe(ancestor, &options);
                }
            }
        }
        *self.direction_ancestors.borrow_mut() = ancestors;
        if self.is_open() {
            self.sync_direction();
        }
    }

    fn register_surface(&self) {
        let owner = self.trigger().or_else(|| self.position());
        *self.layer.borrow_mut() =
            register_layer_surface(&self.card, owner.as_ref(), LayerSurfaceScope::ElementOnly);
    }

    fn set_dismissal(&self, is_open: bool) {
        self.dismissal.borrow_mut().set_options(
            &self.card,
            is_open,
            self.depth.get(),
            EscapeBehavior::Close,
        );
    }

    fn sync(self: &Rc<Self>) {
        if self.is_disposed.get() {
            return;
        }
        if !self.marker.is_connected() || !self.card.is_connected() {
            self.dispose();
            return;
        }
        let combined = self
            .marker
            .get_attribute("data-hover-anchor")
            .and_then(|id| self.document.get_element_by_id(&id))
            .and_then(|anchor| {
                if yes(&self.marker, "data-hover-wrapped") && !yes(&anchor, "data-hover-text") {
                    anchor.first_element_child()
                } else {
                    Some(anchor)
                }
            });
        let previous_owner = self.trigger().or_else(|| self.position());
        self.bind_trigger(
            self.document
                .get_element_by_id(&format!("{}-interaction", self.id))
                .or_else(|| combined.clone()),
        );
        self.bind_position(
            self.document
                .get_element_by_id(&format!("{}-position", self.id))
                .or(combined),
        );
        self.bind_direction();
        let should_show = yes(&self.card, "data-open") && self.source().is_some();
        match (should_show, self.is_open()) {
            (true, false) => {
                if has_popover_operations(&self.document) {
                    if !self.is_replay_pending.replace(true) {
                        let state = Rc::downgrade(self);
                        after_popover_operations(&self.document, move || {
                            if let Some(state) = state.upgrade() {
                                state.is_replay_pending.set(false);
                                state.sync();
                            }
                        });
                    }
                    return;
                }
                self.sync_direction();
                let options = Object::new();
                if let Some(source) = self.position().filter(is_html_element) {
                    let _ = Reflect::set(options.as_ref(), &"source".into(), source.as_ref());
                }
                let shown = run_popover_operation(&self.document, || {
                    self.card.unchecked_ref::<NativePopover>().show(&options)
                });
                if shown.is_ok() && self.is_open() {
                    self.register_surface();
                    self.set_dismissal(true);
                    self.report.call(true);
                }
            }
            (false, true) => self.close_surface(),
            (true, true) if previous_owner != self.trigger().or_else(|| self.position()) => {
                self.register_surface()
            }
            _ => {}
        }
    }

    fn close_surface(&self) {
        self.cancel_intent();
        self.is_tap_open.set(false);
        self.is_hovering_trigger.set(false);
        self.is_hovering_card.set(false);
        let should_restore = self.has_focus_inside();
        self.is_restoring_focus.set(true);
        let _ = run_popover_operation(&self.document, || {
            self.card.unchecked_ref::<NativePopover>().hide()
        });
        self.layer.borrow_mut().take();
        self.set_dismissal(false);
        if should_restore && let Some(trigger) = self.trigger() {
            let last_focused = self.last_focused.borrow().clone();
            focus(&trigger);
            if self.document.active_element().as_ref() != Some(&trigger)
                && let Some(fallback) =
                    last_focused.filter(|node| contains_along_flat_tree(&trigger, node))
            {
                focus(&fallback);
            }
        }
        self.is_restoring_focus.set(false);
        if !self.is_open() && !self.is_disposed.get() {
            self.report.call(false);
        }
    }

    fn on_trigger_event(self: &Rc<Self>, kind: &str, event: &Event, trigger: &Element) {
        match kind {
            "pointerenter" if !is_touch(event) => {
                self.is_touch_interaction.set(false);
                self.is_hovering_trigger.set(true);
                self.schedule(true);
            }
            "pointerleave" if !is_touch(event) => {
                self.is_hovering_trigger.set(false);
                if !self.contains(related_target(event).as_ref()) {
                    self.schedule(false);
                }
            }
            "focusin" => {
                let target = event.target();
                *self.last_focused.borrow_mut() =
                    target.clone().and_then(|target| target.dyn_into().ok());
                let counts = !self.is_touch_interaction.get()
                    && match self.focus_policy() {
                        HoverCardFocusTrigger::Always => true,
                        HoverCardFocusTrigger::Auto => {
                            is_focus_on_trigger(target.as_ref(), trigger)
                        }
                        HoverCardFocusTrigger::Never => false,
                    };
                self.is_focus_counted.set(counts);
                if counts && !self.is_restoring_focus.get() && self.can_reveal() {
                    self.request(true);
                }
            }
            "focusout"
                if self.is_focus_counted.replace(false)
                    && !self.contains(related_target(event).as_ref()) =>
            {
                self.schedule(false);
            }
            _ => {}
        }
    }

    fn on_surface_event(self: &Rc<Self>, kind: &str, event: &Event) {
        match kind {
            "pointerenter" if !is_touch(event) => {
                self.is_hovering_card.set(true);
                self.cancel_intent();
            }
            "pointerleave" if !is_touch(event) => {
                self.is_hovering_card.set(false);
                if !self.contains(related_target(event).as_ref()) {
                    self.schedule(false);
                }
            }
            "focusin" => self.cancel_intent(),
            "focusout" if !self.contains(related_target(event).as_ref()) => self.schedule(false),
            "beforetoggle"
                if yes(&self.card, "data-open")
                    && field(event.as_ref(), "newState").as_string().as_deref()
                        == Some("closed") =>
            {
                if let Some(hide) = BrowserHide::observe(&self.card) {
                    *self.browser_hide.borrow_mut() = Some(hide);
                }
            }
            "toggle" if !self.is_open() => {
                self.layer.borrow_mut().take();
                self.set_dismissal(false);
            }
            _ => {}
        }
    }

    fn on_document_event(&self, kind: &str, event: &Event, is_capture: bool) {
        let target = event
            .composed_path()
            .get(0)
            .dyn_into::<EventTarget>()
            .ok()
            .or_else(|| event.target());
        match (kind, is_capture) {
            ("pointerdown" | "pointermove" | "pointerup" | "pointercancel", _) => {
                if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
                    self.on_pointer(kind, pointer, target.as_ref());
                }
            }
            ("keydown", true) => {
                self.is_touch_interaction.set(false);
                self.tap.borrow_mut().forget();
            }
            ("scroll", _) => self.tap.borrow_mut().forget(),
            ("click", true) => self.on_tap(target.as_ref()),
            ("click", false)
                if self.is_controlled()
                    && self.is_open()
                    && !self.contains(target.as_ref())
                    && !event.default_prevented()
                    && self.dismissal.borrow().is_topmost() =>
            {
                self.request(false)
            }
            _ => {}
        }
    }

    fn on_pointer(&self, kind: &str, pointer: &PointerEvent, target: Option<&EventTarget>) {
        let pointer_id = pointer.pointer_id();
        let point = || {
            let coordinate = |name| field(pointer.as_ref(), name).as_f64().unwrap_or_default();
            (coordinate("clientX"), coordinate("clientY"))
        };
        match kind {
            "pointerdown" => {
                let is_tap_pointer = matches!(pointer.pointer_type().as_str(), "touch" | "pen");
                self.is_touch_interaction.set(is_tap_pointer);
                self.tap.borrow_mut().forget();
                if is_tap_pointer
                    && let Some(trigger) = self.trigger().filter(|trigger| owns(trigger, target))
                {
                    self.cancel_intent();
                    self.is_hovering_trigger.set(false);
                    if self.can_reveal() {
                        self.tap.borrow_mut().press(
                            trigger,
                            pointer_id,
                            point(),
                            pointer.is_primary(),
                            pointer.button(),
                        );
                    }
                }
            }
            "pointermove" => self.tap.borrow_mut().move_pointer(pointer_id, point()),
            "pointerup" | "pointercancel" => {
                let is_canceled = kind == "pointercancel";
                if is_canceled {
                    self.tap.borrow_mut().cancel(pointer_id);
                } else {
                    self.tap
                        .borrow_mut()
                        .release(pointer_id, |trigger| owns(trigger, target));
                }
                if self.is_tap_open.get()
                    && !owns(&self.card, target)
                    && (is_canceled
                        || !self.trigger().is_some_and(|trigger| owns(&trigger, target)))
                    && self.dismissal.borrow().is_topmost()
                {
                    self.request(false);
                }
            }
            _ => {}
        }
    }

    fn on_tap(&self, target: Option<&EventTarget>) {
        let tap = self
            .tap
            .borrow_mut()
            .click(|trigger| trigger.is_connected() && owns(trigger, target));
        if tap.is_none()
            || !self.can_reveal()
            || match self.touch_policy() {
                HoverCardTouchTrigger::None => true,
                HoverCardTouchTrigger::Auto => is_working_control(target),
                HoverCardTouchTrigger::Tap => false,
            }
        {
            return;
        }
        let show = !self.is_open() && !self.is_tap_open.get();
        self.is_tap_open.set(show);
        self.request(show);
    }

    fn owns_escape_target(&self, key: &KeyboardEvent) -> bool {
        let target = key
            .composed_path()
            .get(0)
            .dyn_into::<EventTarget>()
            .ok()
            .or_else(|| key.target());
        let target = target.as_ref();
        if !self.contains(target) {
            return false;
        }
        !self
            .document
            .query_selector_all(OPEN_SURFACE)
            .ok()
            .is_some_and(|surfaces| {
                (0..surfaces.length())
                    .filter_map(|index| surfaces.get(index))
                    .any(|node| {
                        let surface = node.unchecked_ref::<Element>();
                        surface != &self.card
                            && (contains_along_flat_tree(&self.card, surface)
                                || layer_surface_owner(surface).is_some_and(|owner| {
                                    contains_along_flat_tree(&self.card, &owner)
                                }))
                            && (owns(surface, target)
                                || layer_surface_owner(surface)
                                    .is_some_and(|owner| owns(&owner, target)))
                    })
            })
    }

    fn dispose(&self) {
        if self.is_disposed.replace(true) {
            return;
        }
        self.cancel_intent();
        self.tap.borrow_mut().forget();
        self.listeners.borrow_mut().clear();
        self.observer.borrow_mut().take();
        self.direction.borrow_mut().take();
        self.direction_ancestors.borrow_mut().clear();
        self.trigger.borrow_mut().take();
        self.position.borrow_mut().take();
        self.layer.borrow_mut().take();
        self.set_dismissal(false);
        self.browser_hide.borrow_mut().take();
        self.last_focused.borrow_mut().take();
        if self.is_open() {
            let _ = run_popover_operation(&self.document, || {
                self.card.unchecked_ref::<NativePopover>().hide()
            });
        }
        // Give the node back to the marker, including when the marker was
        // detached first. A remount can reclaim the same renderer-owned child.
        if self.card.parent_node().as_ref() != Some(&self.origin)
            && self.origin.append_child(&self.card).is_err()
        {
            self.card.remove();
        }
    }
}

fn is_html_element(element: &Element) -> bool {
    element
        .owner_document()
        .and_then(|doc| doc.default_view())
        .is_some_and(|view| {
            let constructor = field(view.as_ref(), "HTMLElement");
            field(&constructor, "prototype")
                .dyn_into::<Object>()
                .is_ok_and(|prototype| prototype.is_prototype_of(element.as_ref()))
        })
}

fn observer_options(is_tree: bool, attributes: &[&str]) -> Result<Object, JsValue> {
    let options = Object::new();
    let names: Array = attributes
        .iter()
        .map(|name| JsValue::from_str(name))
        .collect();
    Reflect::set(&options, &"attributeFilter".into(), names.as_ref())?;
    if is_tree {
        Reflect::set(&options, &"childList".into(), &JsValue::TRUE)?;
        Reflect::set(&options, &"subtree".into(), &JsValue::TRUE)?;
    }
    Ok(options)
}

fn field(value: &JsValue, property: &str) -> JsValue {
    Reflect::get(value, &property.into()).unwrap_or(JsValue::UNDEFINED)
}

fn yes(element: &Element, attribute: &str) -> bool {
    element.get_attribute(attribute).as_deref() == Some("true")
}

fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn owns(element: &Element, target: Option<&EventTarget>) -> bool {
    target
        .and_then(|target| target.dyn_ref::<Node>())
        .is_some_and(|node| contains_along_flat_tree(element, node))
}

fn focus(element: &Element) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    if let Ok(focus) = field(element.as_ref(), "focus").dyn_into::<Function>() {
        let _ = focus.call1(element.as_ref(), options.as_ref());
    }
}

fn related_target(event: &Event) -> Option<EventTarget> {
    event
        .dyn_ref::<FocusEvent>()
        .and_then(FocusEvent::related_target)
        .or_else(|| {
            event
                .dyn_ref::<PointerEvent>()
                .and_then(|pointer| pointer.related_target())
        })
}

fn is_touch(event: &Event) -> bool {
    event
        .dyn_ref::<PointerEvent>()
        .is_some_and(|pointer| pointer.pointer_type() == "touch")
}

fn is_working_control(target: Option<&EventTarget>) -> bool {
    let target = target.and_then(|target| target.dyn_ref::<Element>());
    let mut current = target.and_then(|target| target.closest(CONTROL).ok().flatten());
    while let Some(node) = current {
        if matches(&node, ":disabled,[aria-disabled=true]") || has_disabled_label_control(&node) {
            return false;
        }
        if is_action_trigger(&node) {
            return true;
        }
        current = node
            .parent_element()
            .and_then(|parent| parent.closest(CONTROL).ok().flatten());
    }
    false
}
