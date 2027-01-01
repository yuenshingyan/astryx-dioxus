use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::EventHandler;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Promise, Reflect};
use web_sys::{
    CssStyleDeclaration, Document, Element, Event, EventTarget, FocusOptions, HtmlElement,
    KeyboardEvent, MouseEvent, Node, Window,
};

use crate::layer::hold_entrance_input::{EntranceInputHold, hold_entrance_input};
use crate::layer::input_hold::InputHoldScope;
use crate::layer::layer_surface_press::{
    LayerSurfaceLease, LayerSurfaceScope, layer_surface_owner, register_layer_surface,
};
use crate::layer::{EscapeBehavior, LayerDismissal};
use crate::private_attributes::layer_root::mark_layer_root;
use crate::utils::coarse_pointer::is_coarse_pointer;
use crate::utils::flat_tree::contains_along_flat_tree;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const BUTTON_SELECTOR: &str = "button,[role=button]";
const CONTROL_SELECTOR: &str = "a[href],button,input:not([type=hidden]),select,textarea,summary,iframe,audio[controls],video[controls],[tabindex],[contenteditable]:not([contenteditable=false])";
const OPEN_SURFACE: &str = ":popover-open,dialog[open]";
const TRIGGER_ARIA: [&str; 3] = ["aria-haspopup", "aria-expanded", "aria-controls"];

#[wasm_bindgen]
extern "C" {
    type NativePopover;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show(this: &NativePopover) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide(this: &NativePopover) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &NativePopover) -> Result<Array, JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativePopover) -> JsValue;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &NativePopover) -> JsValue;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, node: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type Completion;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(this: &Completion, fulfilled: &JsValue, rejected: &JsValue)
    -> Result<(), JsValue>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Presentation {
    Component,
    Hook,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum TriggerMode {
    Explicit,
    Automatic,
    Hook,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visibility {
    Hidden,
    Shown,
    Closing,
}

#[derive(Clone, Copy)]
enum Motion {
    Enter,
    Exit,
}

struct Trigger {
    anchor: Element,
    button: Option<Element>,
    mode: TriggerMode,
    _style: Option<AnchorName>,
    aria: Option<[Option<String>; 3]>,
}

impl Drop for Trigger {
    fn drop(&mut self) {
        if let (Some(button), Some(aria)) = (&self.button, &self.aria) {
            for (attribute, value) in TRIGGER_ARIA.into_iter().zip(aria) {
                set_attribute(button, attribute, value.as_deref());
            }
        }
    }
}

struct AnchorName {
    style: CssStyleDeclaration,
    value: String,
    priority: String,
}

impl AnchorName {
    fn set(anchor: &Element, name: &str) -> Option<Self> {
        let style = field(anchor.as_ref(), "style")
            .dyn_into::<CssStyleDeclaration>()
            .ok()?;
        let value = style.get_property_value("anchor-name").ok()?;
        let priority = style.get_property_priority("anchor-name");
        style.set_property("anchor-name", name).ok()?;
        Some(Self {
            style,
            value,
            priority,
        })
    }
}

impl Drop for AnchorName {
    fn drop(&mut self) {
        let _ = self
            .style
            .set_property_with_priority("anchor-name", &self.value, &self.priority);
    }
}

struct Observer {
    native: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

pub(super) struct Controller(Rc<State>);

struct State {
    panel: Element,
    doc: Document,
    view: Window,
    id: String,
    presentation: Presentation,
    request: EventHandler<bool>,
    visibility: Cell<Visibility>,
    generation: Cell<u64>,
    opener: RefCell<Option<Element>>,
    trigger: RefCell<Option<Trigger>>,
    layer: RefCell<Option<LayerSurfaceLease>>,
    depth: Cell<usize>,
    dismissal: RefCell<LayerDismissal>,
    entrance: RefCell<Option<EntranceInputHold>>,
    began_outside: Cell<bool>,
    is_disposed: Cell<bool>,
    listeners: RefCell<Vec<InputSubscription>>,
    observer: RefCell<Option<Observer>>,
}

impl Controller {
    pub(super) fn mount(
        panel: Element,
        id: &str,
        presentation: Presentation,
        depth: usize,
        request: EventHandler<bool>,
    ) -> Option<Self> {
        if !field(panel.as_ref(), "showPopover").is_function() {
            return None;
        }
        let doc = panel.owner_document()?;
        let view = doc.default_view()?;
        mark_layer_root(&panel).ok()?;
        let controller = Self(Rc::new_cyclic(|weak: &Weak<State>| {
            let presence = weak.clone();
            let dismiss = weak.clone();
            let escape_target = weak.clone();
            let dismissal = LayerDismissal::new(
                move || presence.upgrade().is_some_and(|state| state.is_present()),
                move || {
                    if let Some(state) = dismiss.upgrade() {
                        state.request.call(false);
                    }
                },
            )
            .with_escape_target(move |event| {
                escape_target
                    .upgrade()
                    .is_some_and(|state| state.accepts_escape(&event))
            });
            State {
                panel,
                doc,
                view,
                id: id.to_owned(),
                presentation,
                request,
                visibility: Cell::new(Visibility::Hidden),
                generation: Cell::new(0),
                opener: RefCell::new(None),
                trigger: RefCell::new(None),
                layer: RefCell::new(None),
                depth: Cell::new(depth),
                dismissal: RefCell::new(dismissal),
                entrance: RefCell::new(None),
                began_outside: Cell::new(false),
                is_disposed: Cell::new(false),
                listeners: RefCell::new(Vec::new()),
                observer: RefCell::new(None),
            }
        }));
        let state = &controller.0;
        *state.observer.borrow_mut() = Some(state.observe().ok()?);
        *state.listeners.borrow_mut() = state.listen().ok()?;
        state.sync();
        Some(controller)
    }

    pub(super) fn set_depth(&self, depth: usize) {
        let state = &self.0;
        if state.depth.replace(depth) != depth
            && !state.is_disposed.get()
            && state.visibility.get() != Visibility::Hidden
        {
            state.set_dismissal(true);
        }
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.0.dispose();
    }
}

impl State {
    fn observe(self: &Rc<Self>) -> Result<Observer, JsValue> {
        let weak = Rc::downgrade(self);
        let callback = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        let constructor: Function = field(self.view.as_ref(), "MutationObserver").dyn_into()?;
        let observer = Observer {
            native: Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?
                .unchecked_into(),
            _callback: callback,
        };
        observer.native.observe(
            &self.panel,
            &observer_options(
                false,
                &[
                    "data-open",
                    "role",
                    "data-popover-anchor",
                    "data-popover-trigger-mode",
                ],
            )?,
        )?;
        observer
            .native
            .observe(&self.doc, &observer_options(true, &["id", "dir", "role"])?)?;
        Ok(observer)
    }

    fn listen(self: &Rc<Self>) -> Result<Vec<InputSubscription>, JsValue> {
        let mut listeners = Vec::new();
        let target: &EventTarget = self.doc.as_ref();
        for kind in ["keydown", "pointerdown", "pointercancel", "click"] {
            let weak = Rc::downgrade(self);
            listeners.push(listen_input(
                target,
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade().filter(|state| !state.is_disposed.get()) {
                        state.on_event(kind, &event);
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            )?);
        }
        Ok(listeners)
    }

    fn requested(&self) -> bool {
        yes(&self.panel, "data-open")
    }

    fn is_dialog(&self) -> bool {
        self.panel.get_attribute("role").as_deref() == Some("dialog")
    }

    fn anchor(&self) -> Option<Element> {
        self.trigger
            .borrow()
            .as_ref()
            .map(|trigger| trigger.anchor.clone())
    }

    fn button(&self) -> Option<Element> {
        self.trigger.borrow().as_ref()?.button.clone()
    }

    fn bind_trigger(&self) {
        let (anchor_id, mode) = match self.presentation {
            Presentation::Hook => (Some(format!("{}-trigger", self.id)), TriggerMode::Hook),
            Presentation::Component => (
                self.panel.get_attribute("data-popover-anchor"),
                if self
                    .panel
                    .get_attribute("data-popover-trigger-mode")
                    .as_deref()
                    == Some("explicit")
                {
                    TriggerMode::Explicit
                } else {
                    TriggerMode::Automatic
                },
            ),
        };
        let anchor = anchor_id.and_then(|id| self.doc.get_element_by_id(&id));
        let button = anchor
            .as_ref()
            .filter(|_| mode != TriggerMode::Hook)
            .and_then(|anchor| {
                if matches(anchor, BUTTON_SELECTOR) {
                    Some(anchor.clone())
                } else {
                    anchor.query_selector(BUTTON_SELECTOR).ok().flatten()
                }
            });
        let mut bound = self.trigger.borrow_mut();
        if bound
            .as_ref()
            .map(|trigger| (&trigger.anchor, &trigger.button, trigger.mode))
            == anchor.as_ref().map(|anchor| (anchor, &button, mode))
        {
            return;
        }
        drop(bound.take());
        *bound = anchor.map(|anchor| {
            let aria = button
                .as_ref()
                .filter(|_| mode == TriggerMode::Automatic)
                .map(|button| TRIGGER_ARIA.map(|name| button.get_attribute(name)));
            let style = AnchorName::set(&anchor, &format!("--{}", self.id));
            Trigger {
                anchor,
                button,
                mode,
                _style: style,
                aria,
            }
        });
        drop(bound);
        if is_open(&self.panel) {
            self.register_surface();
        }
    }

    fn sync_aria(&self) {
        let trigger = self.trigger.borrow();
        let Some(button) = trigger
            .as_ref()
            .filter(|trigger| trigger.mode == TriggerMode::Automatic)
            .and_then(|trigger| trigger.button.as_ref())
        else {
            return;
        };
        set_attribute(
            button,
            "aria-haspopup",
            self.is_dialog().then_some("dialog"),
        );
        set_attribute(
            button,
            "aria-expanded",
            Some(if self.requested() { "true" } else { "false" }),
        );
        set_attribute(button, "aria-controls", Some(&self.id));
    }

    fn register_surface(&self) {
        let anchor = self.anchor();
        *self.layer.borrow_mut() =
            register_layer_surface(&self.panel, anchor.as_ref(), LayerSurfaceScope::ElementOnly);
    }

    fn is_present(&self) -> bool {
        self.visibility.get() == Visibility::Shown
            && !self.is_disposed.get()
            && self.panel.is_connected()
            && self.requested()
            && is_open(&self.panel)
    }

    fn set_dismissal(&self, is_active: bool) {
        self.dismissal.borrow_mut().set_options(
            &self.panel,
            is_active,
            self.depth.get(),
            EscapeBehavior::Close,
        );
    }

    fn sync(self: &Rc<Self>) {
        if self.is_disposed.get() {
            return;
        }
        if !self.panel.is_connected() {
            self.dispose();
            return;
        }
        self.bind_trigger();
        let is_shown = is_open(&self.panel);
        let should_show = self.requested()
            && (self.presentation == Presentation::Component || self.anchor().is_some());
        if self.presentation == Presentation::Component {
            self.sync_aria();
            if is_shown || should_show {
                self.sync_direction();
            }
        }
        if should_show {
            if !is_shown || self.visibility.get() == Visibility::Closing {
                self.open();
            }
        } else if is_shown && self.visibility.get() != Visibility::Closing {
            self.close();
        }
    }

    fn sync_direction(&self) {
        let direction = self
            .anchor()
            .and_then(|anchor| self.view.get_computed_style(&anchor).ok().flatten())
            .and_then(|style| style.get_property_value("direction").ok())
            .unwrap_or_default();
        if self.panel.get_attribute("dir").as_deref() != Some(&direction) {
            set_attribute(&self.panel, "dir", Some(&direction));
        }
    }

    fn open(&self) {
        let was_closing = self.visibility.get() == Visibility::Closing;
        self.invalidate_motion();
        if !was_closing {
            *self.opener.borrow_mut() = self.doc.active_element();
        }
        self.panel.unchecked_ref::<HtmlElement>().set_inert(false);
        if !is_open(&self.panel) && self.panel.unchecked_ref::<NativePopover>().show().is_err() {
            return;
        }
        self.visibility.set(Visibility::Shown);
        self.register_surface();
        self.set_dismissal(true);
        match self.presentation {
            Presentation::Hook => self.focus_hook_content(),
            Presentation::Component => {
                if yes(&self.panel, "data-popover-autofocus") {
                    self.focus_content();
                } else if owns(&self.panel, self.doc.active_element().as_ref()) {
                    let opener = self.opener.borrow().clone();
                    if let Some(opener) = opener {
                        focus(&opener, true);
                    }
                }
                // Observe the entrance owned by the stylesheet; do not hold a
                // tap after its actual animation has finished or been canceled.
                self.set_motion(Motion::Enter);
                if self.panel.has_attribute("data-popover-motion") {
                    *self.entrance.borrow_mut() = hold_entrance_input(
                        &self.panel,
                        &self.panel,
                        InputHoldScope::Surface,
                        None,
                    )
                    .ok()
                    .flatten();
                }
            }
        }
    }

    fn close(self: &Rc<Self>) {
        self.entrance.borrow_mut().take();
        let active = self.doc.active_element();
        let restore = owns(&self.panel, active.as_ref())
            || (self.presentation == Presentation::Component
                && (yes(&self.panel, "data-popover-restore-always")
                    || (self.panel.has_attribute("data-popover-focus-return")
                        && is_body(active.as_ref()))));
        if self.presentation == Presentation::Hook {
            self.finish_close(restore);
            return;
        }
        self.set_motion(Motion::Exit);
        let animations = self.exit_animations();
        if animations.length() == 0 {
            self.finish_close(restore);
            return;
        }
        self.visibility.set(Visibility::Closing);
        self.panel.unchecked_ref::<HtmlElement>().set_inert(true);
        let generation = self.invalidate_motion();
        let weak = Rc::downgrade(self);
        let finish = Closure::<dyn FnMut()>::once_aborting(move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            {
                if state.requested() {
                    state.sync();
                } else {
                    state.finish_close(restore);
                }
            }
        })
        .into_js_value();
        if Promise::all_settled(animations.as_ref())
            .unchecked_ref::<Completion>()
            .on_settle(&finish, &finish)
            .is_err()
        {
            self.finish_close(restore);
        }
    }

    fn invalidate_motion(&self) -> u64 {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        generation
    }

    fn finish_close(&self, should_restore: bool) {
        let target = match self.presentation {
            Presentation::Hook => self.anchor(),
            Presentation::Component => self
                .panel
                .get_attribute("data-popover-focus-return")
                .and_then(|id| self.doc.get_element_by_id(&id))
                .or_else(|| {
                    self.opener
                        .borrow()
                        .clone()
                        .filter(|node| node.is_connected() && !is_body(Some(node)))
                })
                .or_else(|| self.button()),
        };
        self.visibility.set(Visibility::Hidden);
        self.set_dismissal(false);
        if is_open(&self.panel) {
            let _ = self.panel.unchecked_ref::<NativePopover>().hide();
        }
        self.layer.borrow_mut().take();
        self.panel.unchecked_ref::<HtmlElement>().set_inert(false);
        set_attribute(&self.panel, "data-popover-motion", None);
        let _ = self
            .panel
            .unchecked_ref::<HtmlElement>()
            .style()
            .remove_property("--_popover-collapsed");
        let active = self.doc.active_element();
        if should_restore
            && (self.presentation == Presentation::Hook
                || yes(&self.panel, "data-popover-restore-always")
                || owns(&self.panel, active.as_ref())
                || is_body(active.as_ref()))
            && let Some(target) = target.filter(|target| target.is_connected())
        {
            focus(&target, true);
        }
        self.opener.borrow_mut().take();
    }

    fn set_motion(&self, phase: Motion) {
        set_attribute(&self.panel, "data-popover-motion", None);
        let style = self.panel.unchecked_ref::<HtmlElement>().style();
        let _ = style.remove_property("--_popover-collapsed");
        let Some(anchor) = self.anchor().filter(|anchor| anchor.is_connected()) else {
            return;
        };
        if !is_coarse_pointer(Some(&self.view)) {
            return;
        }
        let is_reduced = self
            .view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|query| query.matches());
        if !is_reduced {
            let from = anchor.unchecked_ref::<NativePopover>().bounds();
            let to = self.panel.unchecked_ref::<NativePopover>().bounds();
            let width = number(&to, "width");
            let height = number(&to, "height");
            if width > 0.0 && height > 0.0 {
                let x = number(&from, "left") - number(&to, "left");
                let y = number(&from, "top") - number(&to, "top");
                let sx = number(&from, "width") / width;
                let sy = number(&from, "height") / height;
                let collapsed = format!("translate({x}px, {y}px) scale({sx}, {sy})");
                let _ = style.set_property("--_popover-collapsed", &collapsed);
            }
        }
        let phase = match phase {
            Motion::Enter => "enter",
            Motion::Exit => "exit",
        };
        set_attribute(&self.panel, "data-popover-motion", Some(phase));
    }

    fn exit_animations(&self) -> Array {
        if !self.panel.has_attribute("data-popover-motion") {
            return Array::new();
        }
        self.panel
            .unchecked_ref::<NativePopover>()
            .animations()
            .unwrap_or_default()
            .iter()
            .filter(|animation| {
                field(animation, "animationName")
                    .as_string()
                    .is_some_and(|name| name.starts_with("astryx-popover-"))
            })
            .map(|animation| field(&animation, "finished"))
            .collect()
    }

    fn controls(&self) -> Vec<Element> {
        select(&self.panel, CONTROL_SELECTOR)
            .into_iter()
            .filter(|node| {
                node.closest("[popover],dialog").ok().flatten().as_ref() == Some(&self.panel)
                    && node
                        .closest("[inert],[aria-hidden=true]")
                        .ok()
                        .flatten()
                        .is_none()
                    && !matches(node, ":disabled")
                    && is_rendered(node)
                    && self
                        .view
                        .get_computed_style(node)
                        .ok()
                        .flatten()
                        .is_some_and(|style| {
                            style
                                .get_property_value("visibility")
                                .is_ok_and(|value| value == "visible")
                        })
            })
            .collect()
    }

    fn focus_content(&self) {
        let candidates: Vec<_> = self
            .controls()
            .into_iter()
            .filter(|node| {
                !matches(node, ".astryx-popover__close")
                    && node
                        .closest("[aria-disabled=true]")
                        .ok()
                        .flatten()
                        .is_none()
            })
            .collect();
        let preferred = candidates
            .iter()
            .filter(|node| matches(node, "[data-autofocus],[autofocus]"));
        let stops = tab_stops(&candidates);
        let prevent_scroll = !self.panel.has_attribute("data-popover-focus-return");
        for node in preferred.chain(stops).chain(&candidates) {
            focus(node, prevent_scroll);
            if self.doc.active_element().as_ref() == Some(node) {
                return;
            }
        }
        if self.is_dialog() {
            focus(&self.panel, true);
        }
    }

    fn focus_hook_content(&self) {
        if yes(&self.panel, "data-popover-focus") {
            let target = select(&self.panel, "[data-autofocus]")
                .into_iter()
                .find(|node| {
                    node.closest("[popover]").ok().flatten().as_ref() == Some(&self.panel)
                        && !matches(node, ":disabled")
                        && is_rendered(node)
                });
            focus(target.as_ref().unwrap_or(&self.panel), true);
        }
        if yes(&self.panel, "data-popover-menu-focus") {
            let target = self
                .panel
                .query_selector("[role=menuitemradio]:not([aria-disabled=true])")
                .ok()
                .flatten();
            focus(target.as_ref().unwrap_or(&self.panel), true);
        }
    }

    fn on_event(&self, kind: &str, event: &Event) {
        let target = event_element(event);
        match kind {
            "keydown" => {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                    self.on_key(key, target.as_ref());
                }
            }
            "pointerdown" => {
                self.began_outside
                    .set(event.dyn_ref::<MouseEvent>().is_some_and(|pointer| {
                        pointer.button() == 0 && !self.owns_target(target.as_ref())
                    }));
            }
            "pointercancel" => self.began_outside.set(false),
            "click" => {
                let was_outside = self.began_outside.replace(false);
                if !event.default_prevented()
                    && let Some(button) = self.automatic_button(target.as_ref())
                {
                    self.activate(&button);
                    return;
                }
                if !self.is_present()
                    || self.owns_target(target.as_ref())
                    || !self.dismissal.borrow().is_topmost()
                {
                    return;
                }
                match self.presentation {
                    Presentation::Hook => self.request.call(false),
                    Presentation::Component
                        if yes(&self.panel, "data-popover-light-dismiss")
                            && !event.default_prevented()
                            && (was_outside
                                || event
                                    .dyn_ref::<MouseEvent>()
                                    .is_some_and(|click| click.detail() == 0)) =>
                    {
                        self.request.call(false)
                    }
                    Presentation::Component => {}
                }
            }
            _ => {}
        }
    }

    fn automatic_button(&self, target: Option<&Element>) -> Option<Element> {
        self.trigger
            .borrow()
            .as_ref()
            .filter(|trigger| trigger.mode == TriggerMode::Automatic)
            .and_then(|trigger| trigger.button.clone())
            .filter(|button| owns(button, target))
    }

    fn activate(&self, button: &Element) {
        if yes(&self.panel, "data-popover-enabled")
            && !matches(button, ":disabled,[aria-disabled=true]")
        {
            self.request.call(!self.requested());
        }
    }

    fn owns_target(&self, target: Option<&Element>) -> bool {
        owns(&self.panel, target)
            || self.anchor().is_some_and(|anchor| owns(&anchor, target))
            || target
                .and_then(closest_open_surface)
                .is_some_and(|surface| self.is_ancestor_of(&surface))
    }

    fn is_ancestor_of(&self, surface: &Element) -> bool {
        if surface == &self.panel {
            return false;
        }
        if owns(&self.panel, Some(surface)) {
            return true;
        }
        let mut seen = vec![surface.clone()];
        let mut current = layer_surface_owner(surface);
        while let Some(owner) = current {
            if owns(&self.panel, Some(&owner)) {
                return true;
            }
            let Some(surface) = closest_open_surface(&owner) else {
                break;
            };
            if seen.contains(&surface) {
                break;
            }
            current = layer_surface_owner(&surface);
            seen.push(surface);
        }
        false
    }

    fn has_nearer_escape_owner(&self, target: Option<&Element>, nearest: Option<&Element>) -> bool {
        if nearest.is_some_and(|surface| self.is_ancestor_of(surface)) {
            return true;
        }
        // A nested trigger can have focus even while its surface is portaled
        // beside the parent. Use Layer's logical owner rather than listener order.
        self.doc
            .query_selector_all(OPEN_SURFACE)
            .ok()
            .is_some_and(|nodes| {
                (0..nodes.length())
                    .filter_map(|index| nodes.get(index))
                    .any(|node| {
                        let surface = node.unchecked_ref::<Element>();
                        self.is_ancestor_of(surface)
                            && layer_surface_owner(surface)
                                .is_some_and(|owner| owns(&owner, target))
                    })
            })
    }

    fn accepts_escape(&self, event: &KeyboardEvent) -> bool {
        // Read the source policy live; changing dismiss props must not promote
        // this popover above a peer that opened later.
        let target = event_element(event);
        let target = target.as_ref();
        let nearest = target.and_then(closest_open_surface);
        if self.has_nearer_escape_owner(target, nearest.as_ref()) {
            return false;
        }
        let is_owned_target =
            owns(&self.panel, target) || self.anchor().is_some_and(|anchor| owns(&anchor, target));
        match self.presentation {
            Presentation::Hook => is_owned_target,
            Presentation::Component => {
                (yes(&self.panel, "data-popover-light-dismiss")
                    && (nearest.is_none() || is_owned_target))
                    || (is_owned_target && yes(&self.panel, "data-popover-escape-dismiss"))
            }
        }
    }

    fn on_key(&self, key: &KeyboardEvent, target: Option<&Element>) {
        if key.default_prevented() {
            return;
        }
        let name = key.key();
        if matches!(name.as_str(), "Enter" | " ")
            && let Some(button) = self
                .automatic_button(target)
                .filter(|button| button.tag_name() != "BUTTON")
        {
            if !key.repeat() {
                self.activate(&button);
            }
            key.prevent_default();
            return;
        }
        if name != "Tab" || !self.is_present() || key.is_composing() {
            return;
        }
        let inside = owns(&self.panel, target);
        let owns_focus = inside || self.anchor().is_some_and(|anchor| owns(&anchor, target));
        let nearest = target.and_then(closest_open_surface);
        if owns_focus && !self.has_nearer_escape_owner(target, nearest.as_ref()) {
            match self.presentation {
                Presentation::Hook if inside && yes(&self.panel, "data-popover-menu-focus") => {
                    if let Some(anchor) = self.anchor() {
                        focus(&anchor, true);
                    }
                    self.request.call(false);
                }
                Presentation::Component if self.is_dialog() => {
                    let controls = self.controls();
                    let stops = tab_stops(&controls);
                    let (candidate, boundary) = if key.shift_key() {
                        (stops.last(), stops.first())
                    } else {
                        (stops.first(), stops.last())
                    };
                    if !inside
                        || target == Some(&self.panel)
                        || candidate.is_none()
                        || target == boundary.copied()
                    {
                        key.prevent_default();
                        focus(candidate.copied().unwrap_or(&self.panel), true);
                    }
                }
                _ => {}
            }
        }
    }

    fn dispose(&self) {
        if self.is_disposed.replace(true) {
            return;
        }
        self.invalidate_motion();
        self.listeners.borrow_mut().clear();
        self.observer.borrow_mut().take();
        self.entrance.borrow_mut().take();
        self.finish_close(false);
        self.trigger.borrow_mut().take();
    }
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

fn number(value: &JsValue, property: &str) -> f64 {
    field(value, property).as_f64().unwrap_or_default()
}

fn event_element(event: &Event) -> Option<Element> {
    let target = event.composed_path().get(0);
    target
        .dyn_into()
        .ok()
        .or_else(|| event.target()?.dyn_into().ok())
}

fn yes(element: &Element, attribute: &str) -> bool {
    element.get_attribute(attribute).as_deref() == Some("true")
}

fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn is_open(panel: &Element) -> bool {
    matches(panel, ":popover-open")
}

fn closest_open_surface(element: &Element) -> Option<Element> {
    element.closest(OPEN_SURFACE).ok().flatten()
}

fn is_body(element: Option<&Element>) -> bool {
    element.is_some_and(|element| element.tag_name() == "BODY")
}

fn owns(parent: &Element, target: Option<&Element>) -> bool {
    target.is_some_and(|target| contains_along_flat_tree(parent, target))
}

fn focus(element: &Element, prevent_scroll: bool) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(prevent_scroll);
    if let Ok(focus) = field(element.as_ref(), "focus").dyn_into::<Function>() {
        let _ = focus.call1(element.as_ref(), options.as_ref());
    }
}

fn set_attribute(element: &Element, attribute: &str, value: Option<&str>) {
    if element.get_attribute(attribute).as_deref() == value {
        return;
    }
    let _ = match value {
        Some(value) => element.set_attribute(attribute, value),
        None => element.remove_attribute(attribute),
    };
}

fn select(element: &Element, selector: &str) -> Vec<Element> {
    element
        .query_selector_all(selector)
        .ok()
        .map_or_else(Vec::new, |nodes| {
            (0..nodes.length())
                .filter_map(|index| nodes.get(index))
                .map(JsCast::unchecked_into)
                .collect()
        })
}

fn is_rendered(element: &Element) -> bool {
    number(
        &element.unchecked_ref::<NativePopover>().client_rects(),
        "length",
    ) > 0.0
}

fn tab_stops(candidates: &[Element]) -> Vec<&Element> {
    let mut stops: Vec<_> = candidates
        .iter()
        .filter_map(|node| {
            let index = field(node.as_ref(), "tabIndex").as_f64()? as i32;
            (index >= 0).then_some((index, node))
        })
        .collect();
    stops.sort_by_key(|(index, _)| (*index == 0, *index));
    stops.into_iter().map(|(_, node)| node).collect()
}
