use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Promise, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, KeyboardEvent, MouseEvent, PointerEvent,
    Window,
};

use crate::utils::coarse_pointer::is_coarse_pointer;

use super::entrance::Entrance;

const ORDER: &str = "data-drawer-order";
const PRESENT: &str = "data-drawer-present";
const ENTERED: &str = "data-drawer-entered";
pub(super) const HOLD: &str = "data-drawer-hold";
const MODAL: &str = "data-drawer-modal";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type NativeDrawer;
    #[wasm_bindgen(method, structural, catch, js_name = showModal)]
    fn show_modal(this: &NativeDrawer) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn show(this: &NativeDrawer) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn close(this: &NativeDrawer) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show_popover(this: &NativeDrawer) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide_popover(this: &NativeDrawer) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &NativeDrawer) -> Result<Array, JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeDrawer) -> JsValue;

    type MotionCompletion;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(this: &MotionCompletion, callback: &JsValue) -> Result<(), JsValue>;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = EventTarget)]
    type DrawerEventTarget;
    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen(
        this: &DrawerEventTarget,
        kind: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

pub(super) fn use_drawer_browser(request_close: Callback<()>) -> impl Fn(MountedEvent) {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let cleanup = controller.clone();
    use_drop(move || clear(&cleanup));
    move |event| {
        if let Some(root) = event.data().downcast::<Element>() {
            clear(&controller);
            *controller.borrow_mut() = Controller::new(root.clone(), request_close).ok();
        }
    }
}

fn clear(controller: &RefCell<Option<Controller>>) {
    let previous = controller.borrow_mut().take();
    drop(previous);
}

struct Controller {
    state: Rc<DrawerState>,
    listeners: Vec<Listener>,
    observer: MutationObserver,
    _observe: Closure<dyn Fn()>,
}

impl Controller {
    fn new(root: Element, request_close: Callback<()>) -> Result<Self, JsValue> {
        let doc = root
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Drawer has no owner document"))?;
        let view = doc
            .default_view()
            .ok_or_else(|| JsValue::from_str("Drawer has no owner view"))?;
        let state = Rc::new(DrawerState {
            root,
            doc,
            view,
            request_close,
            phase: Cell::new(Phase::Closed),
            host: Cell::new(None),
            cycle: Cell::new(0),
            opener: RefCell::new(None),
            scrim_press: Cell::new(None),
            entrance: Entrance::default(),
        });
        let mut listeners = state.dismissal_listeners()?;
        listeners.extend(Entrance::listen(&state)?);
        let weak = Rc::downgrade(&state);
        let callback = Closure::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.sync(false);
            }
        });
        let constructor: Function = field(state.view.as_ref(), "MutationObserver").dyn_into()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        let options = Object::new();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE)?;
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            Array::of1(&"data-open".into()).as_ref(),
        )?;
        observer.observe(&state.root, &options)?;
        let controller = Self {
            state,
            listeners,
            observer,
            _observe: callback,
        };
        controller.state.sync(true);
        Ok(controller)
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.listeners.clear();
        if self.state.phase.get() != Phase::Closed {
            self.state.hide();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    Modal,
    Popover,
    Dialog,
}

#[derive(Clone, Copy)]
struct ScrimPress {
    id: i32,
    has_ended_on_scrim: bool,
}

pub(super) struct DrawerState {
    pub(super) root: Element,
    doc: Document,
    pub(super) view: Window,
    request_close: Callback<()>,
    phase: Cell<Phase>,
    host: Cell<Option<Host>>,
    cycle: Cell<u64>,
    opener: RefCell<Option<Element>>,
    scrim_press: Cell<Option<ScrimPress>>,
    pub(super) entrance: Entrance,
}

impl DrawerState {
    fn native(&self) -> &NativeDrawer {
        self.root.unchecked_ref()
    }

    fn last_order(&self) -> u64 {
        self.doc
            .query_selector_all(".astryx-drawer[data-drawer-order]")
            .ok()
            .into_iter()
            .flat_map(|nodes| {
                (0..nodes.length()).filter_map(move |index| {
                    nodes.item(index).map(JsCast::unchecked_into::<Element>)
                })
            })
            .filter_map(|node| drawer_order(&node))
            .max()
            .unwrap_or_default()
    }

    fn is_top(&self) -> bool {
        drawer_order(&self.root) == Some(self.last_order())
    }

    fn is_requested(&self) -> bool {
        self.root.get_attribute("data-open").as_deref() == Some("true")
    }

    fn present_host(&self) -> Result<(), JsValue> {
        match self.host.get() {
            Some(Host::Modal) => {
                self.native().show_modal()?;
                self.root.set_attribute("aria-modal", "true")?;
                // This attribute owns the existing document CSS scroll lock for
                // the entire native modal lifetime, including its exit.
                self.root.set_attribute(MODAL, "")?;
            }
            Some(Host::Popover) => {
                self.root.set_attribute("popover", "manual")?;
                self.native().show_popover()?;
            }
            Some(Host::Dialog) => self.native().show()?,
            None => return Err(JsValue::from_str("Drawer cannot present without a host")),
        }
        self.root
            .set_attribute(ORDER, &self.last_order().saturating_add(1).to_string())?;
        let target = self
            .root
            .query_selector_all("[data-autofocus]")
            .ok()
            .and_then(|nodes| {
                (0..nodes.length())
                    .filter_map(|index| nodes.item(index).map(JsCast::unchecked_into::<Element>))
                    .find(|node| node.closest("dialog").ok().flatten().as_ref() == Some(&self.root))
            });
        if let Ok(Some(content)) = self.root.query_selector(".astryx-drawer__content") {
            focus(&content);
        }
        if let Some(target) = target {
            focus(&target);
        }
        Ok(())
    }

    fn release_host(&self) {
        if self.host.get() == Some(Host::Popover) {
            if self.root.matches(":popover-open").unwrap_or(false) {
                let _ = self.native().hide_popover();
            }
            let _ = self.root.remove_attribute("popover");
        } else if self.root.has_attribute("open") {
            let _ = self.native().close();
        }
    }

    fn show(self: &Rc<Self>, is_settled: bool) -> Result<(), JsValue> {
        if self.phase.get() == Phase::Closed {
            *self.opener.borrow_mut() = self.doc.active_element();
            let host = if self.root.get_attribute("data-has-scrim").as_deref() == Some("true") {
                Host::Modal
            } else if field(self.root.as_ref(), "showPopover").is_function() {
                Host::Popover
            } else {
                Host::Dialog
            };
            self.host.set(Some(host));
            self.root.set_attribute(PRESENT, "")?;
            self.present_host()?;
            if !is_settled && let Ok(Some(style)) = self.view.get_computed_style(&self.root) {
                let _ = style.get_property_value("transform");
            }
        } else if !self.is_top() {
            // A reopening exit moves back above any drawer opened during it.
            self.release_host();
            self.present_host()?;
        }
        self.phase.set(Phase::Opening);
        self.root.set_attribute(ENTERED, "")?;
        let animations = self.moving();
        if animations.length() != 0 && is_coarse_pointer(Some(&self.view)) {
            self.root.set_attribute(HOLD, "")?;
        }
        self.after_motion(animations, |state| {
            state.phase.set(Phase::Open);
            let _ = state.root.remove_attribute(HOLD);
        });
        Ok(())
    }

    fn hide(&self) {
        self.next_cycle();
        let active = self.doc.active_element();
        let should_restore = self.is_top() || !self.root.is_connected();
        for name in [PRESENT, ENTERED, HOLD, MODAL, ORDER, "aria-modal"] {
            let _ = self.root.remove_attribute(name);
        }
        self.release_host();
        self.phase.set(Phase::Closed);
        self.host.set(None);
        let opener = self.opener.take();
        if should_restore
            && let Some(opener) = opener.filter(|opener| opener.is_connected())
            && (self.root.is_connected()
                || active.as_ref().is_none_or(|active| {
                    self.doc.body().as_deref() == Some(active) || !active.is_connected()
                }))
        {
            focus(&opener);
        }
    }

    fn sync(self: &Rc<Self>, is_settled: bool) {
        if !self.root.is_connected() {
            return;
        }
        match (self.is_requested(), self.phase.get()) {
            (true, Phase::Closed | Phase::Closing) => {
                if self.show(is_settled).is_err() {
                    self.hide();
                }
            }
            (false, Phase::Opening | Phase::Open) => {
                self.phase.set(Phase::Closing);
                let _ = self.root.remove_attribute(HOLD);
                let _ = self.root.remove_attribute(ENTERED);
                self.clear_scrim_press();
                self.after_motion(self.moving(), Self::hide);
            }
            _ => {}
        }
    }

    fn moving(&self) -> Array {
        self.native()
            .animations()
            .unwrap_or_default()
            .iter()
            .filter(|animation| {
                field(animation, "transitionProperty")
                    .as_string()
                    .as_deref()
                    == Some("transform")
            })
            .map(|animation| field(&animation, "finished"))
            .collect()
    }

    fn next_cycle(&self) -> u64 {
        let next = self.cycle.get().wrapping_add(1);
        self.cycle.set(next);
        next
    }

    fn after_motion(self: &Rc<Self>, finished: Array, done: fn(&Self)) {
        let cycle = self.next_cycle();
        if finished.length() == 0 {
            done(self);
            return;
        }
        let weak = Rc::downgrade(self);
        let callback = Closure::<dyn FnMut()>::once_aborting(move || {
            if let Some(state) = weak.upgrade().filter(|state| state.cycle.get() == cycle) {
                done(&state);
            }
        })
        .into_js_value();
        if Promise::all_settled(finished.as_ref())
            .unchecked_ref::<MotionCompletion>()
            .on_settle(&callback)
            .is_err()
        {
            done(self);
        }
    }

    fn request_close(&self) {
        if self.is_requested()
            && self.root.get_attribute("data-purpose").as_deref() != Some("required")
        {
            self.request_close.call(());
        }
    }

    fn on_scrim(&self, event: &MouseEvent) -> bool {
        if self.host.get() != Some(Host::Modal) || !is_target(&self.root, event) {
            return false;
        }
        let rect = self.native().bounds();
        let x = field(event.as_ref(), "clientX")
            .as_f64()
            .unwrap_or_default();
        let y = field(event.as_ref(), "clientY")
            .as_f64()
            .unwrap_or_default();
        let edge = |name| field(&rect, name).as_f64().unwrap_or_default();
        x < edge("left") || x >= edge("right") || y < edge("top") || y >= edge("bottom")
    }

    fn dismissal_listeners(self: &Rc<Self>) -> Result<Vec<Listener>, JsValue> {
        [
            "keydown",
            "cancel",
            "pointerdown",
            "pointerup",
            "pointercancel",
            "click",
        ]
        .into_iter()
        .map(|kind| {
            let weak = Rc::downgrade(self);
            let target = if kind == "keydown" {
                self.view.as_ref()
            } else {
                self.root.as_ref()
            };
            Listener::new(target, kind, kind.starts_with("pointer"), move |event| {
                if let Some(state) = weak.upgrade() {
                    state.on_dismissal_event(kind, &event);
                }
            })
        })
        .collect()
    }

    fn on_dismissal_event(&self, kind: &str, event: &Event) {
        match kind {
            "keydown" => {
                let key: &KeyboardEvent = event.unchecked_ref();
                if key.key() == "Escape"
                    && !key.is_composing()
                    && !event.default_prevented()
                    && self.is_top()
                {
                    event.prevent_default();
                    if !key.repeat() {
                        self.request_close();
                    }
                }
            }
            "cancel" if is_target(&self.root, event) => {
                event.prevent_default();
                if self.is_top() {
                    self.request_close();
                }
            }
            "pointerdown" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if pointer.is_primary() {
                    self.scrim_press
                        .set((pointer.button() == 0 && self.on_scrim(pointer)).then(|| {
                            ScrimPress {
                                id: pointer.pointer_id(),
                                has_ended_on_scrim: false,
                            }
                        }));
                }
            }
            "pointerup" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if let Some(mut press) = self
                    .scrim_press
                    .get()
                    .filter(|press| press.id == pointer.pointer_id())
                {
                    press.has_ended_on_scrim = self.on_scrim(pointer);
                    self.scrim_press.set(Some(press));
                }
            }
            "pointercancel" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if self
                    .scrim_press
                    .get()
                    .is_some_and(|press| press.id == pointer.pointer_id())
                {
                    self.clear_scrim_press();
                }
            }
            "click" => {
                let mouse: &MouseEvent = event.unchecked_ref();
                let press = self.scrim_press.take();
                if !event.default_prevented()
                    && mouse.detail() > 0
                    && press.is_some_and(|press| {
                        press.has_ended_on_scrim && matches_click(event, Some(press.id))
                    })
                    && self.on_scrim(mouse)
                    && self.is_top()
                    && self.is_requested()
                    && self.root.get_attribute("data-purpose").as_deref() == Some("info")
                {
                    self.request_close.call(());
                }
            }
            _ => {}
        }
    }

    pub(super) fn clear_scrim_press(&self) {
        self.scrim_press.set(None);
    }

    pub(super) fn holds_at(&self, target: &JsValue) -> bool {
        self.root.has_attribute(HOLD)
            && self.is_top()
            && (self.host.get() == Some(Host::Modal)
                || (!target.is_null_or_undefined()
                    && field(target, "nodeType").as_f64().is_some()
                    && self.root.contains(Some(target.unchecked_ref()))))
    }
}

fn focus(element: &Element) {
    if let Ok(focus) = field(element.as_ref(), "focus").dyn_into::<Function>() {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = focus.call1(element.as_ref(), options.as_ref());
    }
}

fn drawer_order(element: &Element) -> Option<u64> {
    element.get_attribute(ORDER)?.parse().ok()
}

fn is_target(element: &Element, event: &Event) -> bool {
    event
        .target()
        .is_some_and(|target| Object::is(target.as_ref(), element.as_ref()))
}

pub(super) fn matches_click(event: &Event, id: Option<i32>) -> bool {
    field(event.as_ref(), "pointerType")
        .as_string()
        .is_none_or(|pointer| pointer.is_empty())
        || field(event.as_ref(), "pointerId").as_f64() == id.map(f64::from)
}

pub(super) fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) struct Listener {
    target: EventTarget,
    kind: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn new(
        target: &EventTarget,
        kind: &'static str,
        is_capture: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::own_aborting(callback);
        let options = Object::new();
        Reflect::set(&options, &"capture".into(), &is_capture.into())?;
        // Window touch listeners must opt out of the native passive default.
        Reflect::set(&options, &"passive".into(), &JsValue::FALSE)?;
        target.unchecked_ref::<DrawerEventTarget>().listen(
            kind,
            callback.as_ref().unchecked_ref(),
            &options,
        )?;
        Ok(Self {
            target: target.clone(),
            kind,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.kind,
            self.callback.as_ref().unchecked_ref(),
            self.is_capture,
        );
    }
}
