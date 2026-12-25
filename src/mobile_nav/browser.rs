use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, Event, MouseEvent, PointerEvent, Window};

use crate::utils::coarse_pointer::is_coarse_pointer;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const ENTERING: &str = "data-entering";
const RESOLVED_SIDE: &str = "data-resolved-side";
const MAX_ENTRANCE_MS: i32 = 550;
const SLIDE_IN: &str = "astryx-mobile-nav-slide-in";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type NativeMobileNav;
    #[wasm_bindgen(method, structural, catch, js_name = showModal)]
    fn show_modal(this: &NativeMobileNav) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn close(this: &NativeMobileNav) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &NativeMobileNav) -> Result<Array, JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeMobileNav) -> JsValue;

    type SlideCompletion;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(
        this: &SlideCompletion,
        success: &JsValue,
        failure: &JsValue,
    ) -> Result<(), JsValue>;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_mobile_nav_browser(request_close: Callback<()>) -> impl Fn(MountedEvent) {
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
    state: Rc<MobileNavState>,
    listeners: Vec<InputSubscription>,
    observer: MutationObserver,
    _observe: Closure<dyn Fn()>,
}

impl Controller {
    fn new(root: Element, request_close: Callback<()>) -> Result<Self, JsValue> {
        let doc = root
            .owner_document()
            .ok_or_else(|| JsValue::from_str("MobileNav has no owner document"))?;
        let state = Rc::new(MobileNavState {
            root,
            view: doc.default_view(),
            doc,
            request_close,
            opener: RefCell::new(None),
            timer: RefCell::new(None),
            opening: Cell::new(0),
            has_begun_outside: Cell::new(false),
            blocked_pointers: RefCell::new(HashSet::new()),
            blocked_release: Cell::new(None),
        });
        let listeners = state.listeners()?;
        let weak = Rc::downgrade(&state);
        let callback = Closure::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        let constructor: Function = state
            .view
            .as_ref()
            .map_or_else(
                || field(&web_sys::js_sys::global(), "MutationObserver"),
                |view| field(view.as_ref(), "MutationObserver"),
            )
            .dyn_into()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        let options = Object::new();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE)?;
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            Array::of2(&"data-open".into(), &"data-side".into()).as_ref(),
        )?;
        observer.observe(&state.root, &options)?;
        let controller = Self {
            state,
            listeners,
            observer,
            _observe: callback,
        };
        controller.state.sync();
        Ok(controller)
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.listeners.clear();
        if self.state.is_open() {
            self.state.close();
        } else {
            self.state.release_entrance();
        }
    }
}

struct MobileNavState {
    root: Element,
    view: Option<Window>,
    doc: Document,
    request_close: Callback<()>,
    opener: RefCell<Option<Element>>,
    timer: RefCell<Option<EntranceTimer>>,
    opening: Cell<u64>,
    has_begun_outside: Cell<bool>,
    blocked_pointers: RefCell<HashSet<i32>>,
    blocked_release: Cell<Option<i32>>,
}

impl MobileNavState {
    fn native(&self) -> &NativeMobileNav {
        self.root.unchecked_ref()
    }

    fn is_open(&self) -> bool {
        self.root.has_attribute("open")
    }

    fn is_requested(&self) -> bool {
        self.root.get_attribute("data-open").as_deref() == Some("true")
    }

    fn is_auto_side(&self) -> bool {
        self.root.get_attribute("data-side").as_deref() == Some("auto")
    }

    fn sync(self: &Rc<Self>) {
        if self.is_requested() && self.root.is_connected() {
            if self.is_open() {
                if self.is_auto_side() {
                    if !self.root.has_attribute(RESOLVED_SIDE) {
                        self.resolve_side();
                    }
                } else {
                    let _ = self.root.remove_attribute(RESOLVED_SIDE);
                }
                return;
            }
            *self.opener.borrow_mut() = self.doc.active_element().filter(|active| {
                self.doc.body().as_deref() != Some(active) && !self.root.contains(Some(active))
            });
            self.resolve_side();
            if self.native().show_modal().is_ok() {
                self.hold_entrance();
            } else {
                let _ = self.opener.take();
            }
        } else if self.is_open() {
            self.close();
        }
    }

    fn resolve_side(&self) {
        let Some(view) = self.view.as_ref().filter(|_| self.is_auto_side()) else {
            return;
        };
        let trigger = self
            .opener
            .borrow()
            .clone()
            .filter(|opener| opener.is_connected())
            .or_else(|| self.find_trigger());
        let is_start = trigger.is_some_and(|trigger| {
            let rect = trigger.unchecked_ref::<NativeMobileNav>().bounds();
            let left = field(&rect, "left").as_f64().unwrap_or_default();
            let width = field(&rect, "width").as_f64().unwrap_or_default();
            let center = left + width / 2.0;
            let half = view
                .inner_width()
                .ok()
                .and_then(|width| width.as_f64())
                .unwrap_or_default()
                / 2.0;
            let is_rtl = view
                .get_computed_style(&trigger)
                .ok()
                .flatten()
                .and_then(|style| style.get_property_value("direction").ok())
                .as_deref()
                == Some("rtl");
            if is_rtl { center > half } else { center < half }
        });
        let _ = self
            .root
            .set_attribute(RESOLVED_SIDE, if is_start { "start" } else { "end" });
    }

    fn find_trigger(&self) -> Option<Element> {
        let id = self.root.id();
        if id.is_empty() {
            return None;
        }
        // Touch browsers do not always focus buttons. A control reference can
        // still choose an edge, but it must not become the restoration target.
        let controls = self.doc.query_selector_all("[aria-controls]").ok()?;
        (0..controls.length())
            .filter_map(|index| controls.item(index).map(JsCast::unchecked_into::<Element>))
            .find(|element| {
                !self.root.contains(Some(element))
                    && element
                        .get_attribute("aria-controls")
                        .is_some_and(|ids| ids.split_whitespace().any(|candidate| candidate == id))
            })
    }

    fn close(&self) {
        let opener = self.opener.take();
        self.release_entrance();
        self.has_begun_outside.set(false);
        self.blocked_pointers.borrow_mut().clear();
        self.blocked_release.set(None);
        let _ = self.native().close();
        // Native restoration can miss a formerly inert opener.
        if let Some(target) = opener.filter(|target| {
            target.is_connected() && self.doc.active_element().as_ref() != Some(target)
        }) && let Ok(focus) = field(target.as_ref(), "focus").dyn_into::<Function>()
        {
            let _ = focus.call0(target.as_ref());
        }
    }

    fn release_entrance(&self) {
        drop(self.timer.take());
        let _ = self.root.remove_attribute(ENTERING);
    }

    fn hold_entrance(self: &Rc<Self>) {
        let Some(view) = self
            .view
            .as_ref()
            .filter(|view| is_coarse_pointer(Some(view)))
        else {
            return;
        };
        let Some(drawer) = self.root.first_element_child() else {
            return;
        };
        let Some(slide) = drawer
            .unchecked_ref::<NativeMobileNav>()
            .animations()
            .ok()
            .and_then(|animations| {
                animations.iter().find(|animation| {
                    field(animation, "animationName").as_string().as_deref() == Some(SLIDE_IN)
                        && field(animation, "playState").as_string().as_deref() == Some("running")
                })
            })
        else {
            return;
        };
        let opening = self.opening.get().wrapping_add(1);
        self.opening.set(opening);
        let weak = Rc::downgrade(self);
        let callback: Closure<dyn FnMut()> = Closure::once_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.release_entrance();
            }
        });
        let Ok(handle) = view.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            MAX_ENTRANCE_MS,
        ) else {
            return;
        };
        *self.timer.borrow_mut() = Some(EntranceTimer {
            view: view.clone(),
            handle,
            _callback: callback,
        });
        // The CSS shield only owns pointer hit testing; the modal stays usable
        // by keyboard and AT while the panel slides in.
        let _ = self.root.set_attribute(ENTERING, "");
        let weak = Rc::downgrade(self);
        let settled = Closure::<dyn FnMut()>::once_aborting(move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.opening.get() == opening && state.timer.borrow().is_some())
            {
                state.release_entrance();
            }
        })
        .into_js_value();
        let _ = field(&slide, "finished")
            .unchecked_ref::<SlideCompletion>()
            .on_settle(&settled, &settled);
    }

    fn listeners(self: &Rc<Self>) -> Result<Vec<InputSubscription>, JsValue> {
        [
            "cancel",
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "click",
        ]
        .into_iter()
        .map(|kind| {
            let weak = Rc::downgrade(self);
            listen_input(
                self.root.as_ref(),
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        state.on_event(kind, &event);
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: kind != "cancel",
                    ..Default::default()
                },
            )
        })
        .collect()
    }

    fn on_event(&self, kind: &str, event: &Event) {
        match kind {
            "cancel" if self.is_target(event) => {
                event.prevent_default();
                if self.is_open() && self.is_requested() {
                    self.request_close.call(());
                }
            }
            "pointerdown" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                self.blocked_release.set(None);
                let mut blocked = self.blocked_pointers.borrow_mut();
                blocked.remove(&pointer.pointer_id());
                self.has_begun_outside.set(false);
                if self.root.has_attribute(ENTERING) {
                    blocked.insert(pointer.pointer_id());
                    swallow(event);
                } else {
                    self.has_begun_outside
                        .set(pointer.button() == 0 && self.is_target(event));
                }
            }
            "pointermove" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                if self
                    .blocked_pointers
                    .borrow()
                    .contains(&pointer.pointer_id())
                {
                    swallow(event);
                }
            }
            "pointerup" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                let id = pointer.pointer_id();
                // Keep the press blocked after its shield has cleared.
                let was_blocked = self.blocked_pointers.borrow_mut().remove(&id);
                self.blocked_release.set(was_blocked.then_some(id));
                if was_blocked {
                    swallow(event);
                }
            }
            "pointercancel" => {
                let pointer: &PointerEvent = event.unchecked_ref();
                self.blocked_pointers
                    .borrow_mut()
                    .remove(&pointer.pointer_id());
                self.has_begun_outside.set(false);
            }
            "click" => {
                let mouse: &MouseEvent = event.unchecked_ref();
                let pointer_id = field(event.as_ref(), "pointerId").as_f64();
                let blocked = self.blocked_release.take();
                let was_outside = self.has_begun_outside.replace(false);
                if mouse.detail() > 0
                    && (self.root.has_attribute(ENTERING)
                        || blocked.is_some_and(|id| {
                            pointer_id.is_none_or(|clicked| clicked == f64::from(id))
                        }))
                {
                    swallow(event);
                } else if was_outside
                    && self.is_target(event)
                    && self.is_open()
                    && self.is_requested()
                {
                    self.request_close.call(());
                }
            }
            _ => {}
        }
    }

    fn is_target(&self, event: &Event) -> bool {
        event
            .target()
            .is_some_and(|target| Object::is(target.as_ref(), self.root.as_ref()))
    }
}

struct EntranceTimer {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for EntranceTimer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}

fn swallow(event: &Event) {
    event.prevent_default();
    event.stop_propagation();
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
