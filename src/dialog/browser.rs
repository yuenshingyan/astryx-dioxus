use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::html::{MouseData, PlatformEventData};
use dioxus::prelude::Event as FrameworkEvent;
use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Document, Element, Event, FocusOptions, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent,
    Window,
};

use super::dialog_dismissal::DialogDismissal;
use crate::layer::hold_entrance_input::{EntranceInputHold, hold_entrance_input};
use crate::layer::input_hold::InputHoldScope;
use crate::utils::dev_warning::DevWarnings;
use crate::utils::ime::is_ime_key_event;
use crate::utils::input_stream::{
    InputListenerOptions, InputSubscription, get_last_pointer_type, listen_input,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type NativeDialog;
    #[wasm_bindgen(method, structural, catch, js_name = showModal)]
    fn show_modal(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn close(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeDialog) -> JsValue;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

type BackdropClick = Callback<FrameworkEvent<PlatformEventData>>;

pub(super) fn use_dialog_browser(
    is_inline: bool,
    depth: usize,
    request_close: Callback<()>,
) -> (impl Fn(MountedEvent), BackdropClick) {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let warnings = use_hook(|| Rc::new(DevWarnings::default()));
    let cleanup = controller.clone();
    use_drop(move || clear(&cleanup));
    let inline_cleanup = controller.clone();
    use_effect(use_reactive(
        (&is_inline, &depth),
        move |(is_inline, depth)| {
            if is_inline {
                clear(&inline_cleanup);
            } else if let Some(controller) = inline_cleanup.borrow().as_ref() {
                controller.state.depth.set(depth);
                controller.state.sync_dismissal();
            }
        },
    ));
    let mounted = controller.clone();
    let click = use_callback(move |event: FrameworkEvent<PlatformEventData>| {
        let state = mounted
            .borrow()
            .as_ref()
            .map(|controller| controller.state.clone());
        if let Some(state) = state {
            state.finish_backdrop_click(event);
        }
    });
    let mount = move |event: MountedEvent| {
        if let Some(root) = event.data().downcast::<Element>() {
            clear(&controller);
            let next = Controller::new(root.clone(), depth, request_close, warnings.clone()).ok();
            *controller.borrow_mut() = next;
        }
    };
    (mount, click)
}

fn clear(controller: &RefCell<Option<Controller>>) {
    let previous = controller.borrow_mut().take();
    drop(previous);
}

struct Controller {
    state: Rc<DialogState>,
    listeners: Vec<InputSubscription>,
    observer: MutationObserver,
    _observe: Closure<dyn Fn(Array)>,
}

impl Controller {
    fn new(
        root: Element,
        depth: usize,
        request_close: Callback<()>,
        warnings: Rc<DevWarnings>,
    ) -> Result<Self, JsValue> {
        let doc = root
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Dialog has no owner document"))?;
        let view = doc
            .default_view()
            .ok_or_else(|| JsValue::from_str("Dialog has no owner view"))?;
        let is_pointer = doc.active_element().is_some_and(|active| {
            active
                .matches(":focus:not(:focus-visible)")
                .unwrap_or(false)
        });
        let state = Rc::new(DialogState {
            dismissal: RefCell::new(DialogDismissal::new(&root)),
            depth: Cell::new(depth),
            root,
            doc,
            view,
            request_close,
            warnings,
            opener: RefCell::new(None),
            is_pointer: Cell::new(is_pointer),
            backdrop_press: Cell::new(None),
            entrance: RefCell::new(None),
        });
        let listeners = state.listeners()?;
        let weak_state = Rc::downgrade(&state);
        let callback = Closure::own_aborting(move |records: Array| {
            if let Some(state) = weak_state.upgrade() {
                state.sync_name();
                state.sync_dismissal();
                if records.iter().any(|record| {
                    Object::is(&field(&record, "target"), state.root.as_ref())
                        && field(&record, "attributeName").as_string().as_deref()
                            == Some("data-open")
                }) {
                    state.sync(false);
                }
            }
        });
        let constructor: Function = field(state.view.as_ref(), "MutationObserver").dyn_into()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        let options = Object::new();
        for key in ["attributes", "childList", "subtree"] {
            Reflect::set(&options, &key.into(), &JsValue::TRUE)?;
        }
        let attributes: Array = [
            "data-open",
            "data-purpose",
            "data-dialog-name-mode",
            "aria-labelledby",
            "id",
            "data-dialog-title-owner",
        ]
        .into_iter()
        .map(JsValue::from_str)
        .collect();
        Reflect::set(&options, &"attributeFilter".into(), attributes.as_ref())?;
        observer.observe(&state.root, &options)?;
        let controller = Self {
            state,
            listeners,
            observer,
            _observe: callback,
        };
        controller.state.sync_name();
        controller.state.sync_dismissal();
        controller.state.sync(true);
        Ok(controller)
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        self.observer.disconnect();
        self.state.close();
    }
}

#[derive(Clone, Copy)]
struct BackdropPress {
    id: i32,
    has_ended_outside: bool,
}

struct DialogState {
    root: Element,
    doc: Document,
    view: Window,
    request_close: Callback<()>,
    warnings: Rc<DevWarnings>,
    depth: Cell<usize>,
    dismissal: RefCell<DialogDismissal>,
    opener: RefCell<Option<Element>>,
    is_pointer: Cell<bool>,
    backdrop_press: Cell<Option<BackdropPress>>,
    entrance: RefCell<Option<EntranceInputHold>>,
}

impl DialogState {
    fn listeners(self: &Rc<Self>) -> Result<Vec<InputSubscription>, JsValue> {
        let mut listeners = Vec::new();
        // Keep pointer history live before the user opens this dialog.
        for kind in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "keydown",
        ] {
            let weak = Rc::downgrade(self);
            listeners.push(listen_input(
                self.doc.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        match kind {
                            "pointerdown" => state.is_pointer.set(true),
                            "keydown" => {
                                let key: &KeyboardEvent = event.unchecked_ref();
                                if !is_ime_key_event(key)
                                    && !key.alt_key()
                                    && !key.ctrl_key()
                                    && !key.meta_key()
                                    && !matches!(
                                        key.key().as_str(),
                                        "Alt" | "Control" | "Meta" | "Shift"
                                    )
                                {
                                    state.is_pointer.set(false);
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: true,
                    is_passive: kind != "keydown",
                    ..Default::default()
                },
            )?);
        }
        for kind in [
            "keydown",
            "cancel",
            "pointerdown",
            "pointerup",
            "pointercancel",
        ] {
            let weak = Rc::downgrade(self);
            listeners.push(listen_input(
                self.root.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        state.on_event(kind, &event);
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: kind.starts_with("pointer"),
                    ..Default::default()
                },
            )?);
        }
        Ok(listeners)
    }

    fn requested(&self) -> bool {
        self.root.get_attribute("data-open").as_deref() == Some("true")
    }

    fn purpose(&self) -> Option<String> {
        self.root.get_attribute("data-purpose")
    }

    fn sync_dismissal(&self) {
        self.dismissal
            .borrow_mut()
            .configure(&self.root, self.requested(), self.depth.get());
    }

    fn on_event(&self, kind: &str, event: &Event) {
        match kind {
            "keydown" => {
                let key: &KeyboardEvent = event.unchecked_ref();
                if key.key() == "Escape"
                    && self.dismissal.borrow().should_dispatch_required_escape()
                {
                    DialogDismissal::dispatch_escape(key);
                }
            }
            "cancel" if is_target(&self.root, event) => {
                event.prevent_default();
                if self.requested() && self.dismissal.borrow().should_dismiss_on_cancel() {
                    self.request_close.call(());
                }
            }
            "pointerdown" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                self.backdrop_press
                    .set(
                        (pointer.button() == 0 && self.is_outside(pointer)).then(|| {
                            BackdropPress {
                                id: pointer.pointer_id(),
                                has_ended_outside: false,
                            }
                        }),
                    );
            }
            "pointerup" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if let Some(mut press) = self
                    .backdrop_press
                    .get()
                    .filter(|press| press.id == pointer.pointer_id())
                {
                    press.has_ended_outside = self.is_outside(pointer);
                    self.backdrop_press.set(Some(press));
                }
            }
            "pointercancel" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if self
                    .backdrop_press
                    .get()
                    .is_some_and(|press| press.id == pointer.pointer_id())
                {
                    self.backdrop_press.set(None);
                }
            }
            _ => {}
        }
    }

    fn finish_backdrop_click(&self, event: FrameworkEvent<PlatformEventData>) {
        let press = self.backdrop_press.take();
        if !press.is_some_and(|press| press.has_ended_outside) || !event.default_action_enabled() {
            return;
        }
        let data = MouseData::from(event.data().as_ref());
        if let Some(native) = data.downcast::<MouseEvent>()
            && self.is_outside(native)
            && !native.default_prevented()
            && self.requested()
            && self.purpose().as_deref() == Some("info")
            && self.dismissal.borrow().is_topmost()
        {
            self.request_close.call(());
        }
    }

    fn is_outside(&self, event: &MouseEvent) -> bool {
        if !is_target(&self.root, event) {
            return false;
        }
        let bounds = self.root.unchecked_ref::<NativeDialog>().bounds();
        let x = number(event.as_ref(), "clientX");
        let y = number(event.as_ref(), "clientY");
        x < number(&bounds, "left")
            || x >= number(&bounds, "right")
            || y < number(&bounds, "top")
            || y >= number(&bounds, "bottom")
    }

    fn sync_name(&self) {
        let reference = match self.root.get_attribute("data-dialog-name-mode").as_deref() {
            Some("label") => None,
            Some("automatic") => {
                let owner = self
                    .root
                    .get_attribute("data-astryx-dialog-owner")
                    .unwrap_or_default();
                let title_owner = format!("{owner}-title");
                self.owned_elements("h2[data-dialog-title-owner]")
                    .find_map(|title| {
                        (title.get_attribute("data-dialog-title-owner").as_deref()
                            == Some(title_owner.as_str())
                            && !title.id().is_empty())
                        .then(|| title.id())
                    })
            }
            _ => return,
        };
        if reference.is_none()
            && self.root.get_attribute("data-dialog-name-mode").as_deref() == Some("automatic")
            && self.root.get_attribute("data-open").as_deref() == Some("true")
        {
            self.warnings.warn(
                "Dialog",
                "open dialog has no accessible name. Add a DialogHeader with a `title`, or pass `aria-label`/`aria-labelledby`.",
                None,
            );
        }
        if self.root.get_attribute("aria-labelledby") != reference {
            if let Some(reference) = reference {
                let _ = self.root.set_attribute("aria-labelledby", &reference);
            } else {
                let _ = self.root.remove_attribute("aria-labelledby");
            }
        }
    }

    fn owned_elements(&self, selector: &str) -> impl Iterator<Item = Element> + '_ {
        self.root
            .query_selector_all(selector)
            .ok()
            .into_iter()
            .flat_map(|nodes| {
                (0..nodes.length()).filter_map(move |index| {
                    nodes.item(index).map(JsCast::unchecked_into::<Element>)
                })
            })
            .filter(|element| element.closest("dialog").ok().flatten().as_ref() == Some(&self.root))
    }

    fn focus_for_last_input(&self, target: &Element) {
        if !target.is_connected() || self.is_body(target) {
            return;
        }
        let Ok(focus) = field(target.as_ref(), "focus").dyn_into::<Function>() else {
            return;
        };
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        if !target.matches("input, textarea, select").unwrap_or(false)
            && field(target.as_ref(), "isContentEditable").as_bool() != Some(true)
        {
            let is_focus_visible = !self.is_pointer.get();
            if self.doc.active_element().as_ref() == Some(target)
                && target.matches(":focus-visible").unwrap_or(false) != is_focus_visible
                && let Ok(blur) = field(target.as_ref(), "blur").dyn_into::<Function>()
            {
                let _ = blur.call0(target.as_ref());
            }
            options.set_focus_visible(is_focus_visible);
        }
        let _ = focus.call1(target.as_ref(), options.as_ref());
    }

    fn focus_initial_target(&self) {
        let explicit = self
            .owned_elements("[autofocus], [data-autofocus]:not([data-autofocus='dialog-title'])");
        let titles = self.owned_elements("[data-autofocus='dialog-title']:not([autofocus])");
        for target in explicit.chain(titles) {
            if target
                .closest("[hidden], [inert], [aria-hidden='true']")
                .ok()
                .flatten()
                .is_some_and(|ancestor| self.root.contains(Some(&ancestor)))
            {
                continue;
            }
            self.focus_for_last_input(&target);
            if self.doc.active_element().as_ref() == Some(&target) {
                return;
            }
        }
        if let Some(active) = self
            .doc
            .active_element()
            .filter(|active| self.root.contains(Some(active)))
        {
            self.focus_for_last_input(&active);
        }
    }

    fn is_body(&self, element: &Element) -> bool {
        self.doc.body().as_deref() == Some(element)
    }

    fn release_entrance(&self) {
        drop(self.entrance.take());
    }

    fn close(&self) {
        self.release_entrance();
        let active = self.doc.active_element();
        let should_restore = active.as_ref().is_none_or(|active| {
            self.root.contains(Some(active)) || self.is_body(active) || !active.is_connected()
        });
        let opener = self.opener.take();
        if self.root.has_attribute("open") {
            let _ = self.root.unchecked_ref::<NativeDialog>().close();
        }
        if should_restore && let Some(opener) = opener {
            self.focus_for_last_input(&opener);
        }
        self.backdrop_press.set(None);
        let _ = self.root.remove_attribute("data-dialog-entering");
    }

    fn sync(&self, is_settled: bool) {
        if !self.requested() {
            if self.opener.borrow().is_some() || self.root.has_attribute("open") {
                self.close();
            }
            return;
        }
        if !self.root.is_connected() || self.root.has_attribute("open") {
            return;
        }
        self.release_entrance();
        let opener = self.doc.active_element();
        if !is_settled && !self.root.has_attribute("data-alert-open") {
            self.prepare_entrance(opener.as_ref());
        }
        self.sync_name();
        *self.opener.borrow_mut() = opener;
        if self
            .root
            .unchecked_ref::<NativeDialog>()
            .show_modal()
            .is_err()
        {
            self.close();
            return;
        }
        self.focus_initial_target();
        let hold = hold_entrance_input(&self.root, &self.root, InputHoldScope::Viewport, None);
        *self.entrance.borrow_mut() = hold.ok().flatten();
    }

    fn prepare_entrance(&self, opener: Option<&Element>) {
        let style = self.root.unchecked_ref::<HtmlElement>().style();
        if let Some(opener) = opener.filter(|opener| !self.is_body(opener)) {
            let width = self
                .view
                .inner_width()
                .ok()
                .and_then(|width| width.as_f64())
                .unwrap_or_default();
            let height = self
                .view
                .inner_height()
                .ok()
                .and_then(|height| height.as_f64())
                .unwrap_or_default();
            let rect = opener.unchecked_ref::<NativeDialog>().bounds();
            let x = number(&rect, "left") + (number(&rect, "width") - width) / 2.0;
            let y = number(&rect, "top") + (number(&rect, "height") - height) / 2.0;
            let distance = x.hypot(y);
            let distance = if distance == 0.0 { 1.0 } else { distance };
            for (axis, offset) in [("--_dialog-enter-x", x), ("--_dialog-enter-y", y)] {
                let pixels = (16.0 * offset / distance + 0.5).floor();
                let _ = style.set_property(axis, &format!("{pixels}px"));
            }
        } else {
            let _ = style.remove_property("--_dialog-enter-x");
            let _ = style.remove_property("--_dialog-enter-y");
        }
        let _ = self.root.set_attribute(
            "data-dialog-entering",
            &get_last_pointer_type(&self.view).unwrap_or_default(),
        );
    }
}

fn is_target(element: &Element, event: &Event) -> bool {
    event
        .target()
        .is_some_and(|target| Object::is(target.as_ref(), element.as_ref()))
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn number(value: &JsValue, name: &str) -> f64 {
    field(value, name).as_f64().unwrap_or_default()
}
