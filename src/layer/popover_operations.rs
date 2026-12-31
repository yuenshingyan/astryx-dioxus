// Adapted from Astryx Layer/popoverOperations.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::{Array, WeakMap, WeakSet};
use web_sys::{Document, Element, Event, Window};

use crate::utils::shared_realm::{realm_value, shared_key};

const OWN_OPERATIONS: u32 = 0;
const BROWSER_HIDES: u32 = 1;
const SETTLED_CALLBACKS: u32 = 2;
const HIDING_POPOVERS: u32 = 3;

#[derive(Clone)]
struct Operations(Array);

impl Operations {
    fn of(doc: &Document) -> Self {
        let records = realm_value(
            &shared_key("layer/popover-operations/state", 1),
            WeakMap::<Document, Array>::new_typed,
            |value| value.dyn_into().ok(),
        );
        Self(records.get_checked(doc).unwrap_or_else(|| {
            let state = Array::of4(
                &0.into(),
                &0.into(),
                Array::new().as_ref(),
                WeakSet::<Element>::new_typed().as_ref(),
            );
            records.set(doc, &state);
            state
        }))
    }

    fn count(&self, slot: u32) -> f64 {
        self.0.get(slot).as_f64().unwrap_or_default()
    }

    fn increment(&self, slot: u32) {
        self.0.set(slot, (self.count(slot) + 1.0).into());
    }

    fn has_pending(&self) -> bool {
        self.count(OWN_OPERATIONS) > 0.0 || self.count(BROWSER_HIDES) > 0.0
    }

    fn callbacks(&self) -> Array {
        self.0.get(SETTLED_CALLBACKS).unchecked_into()
    }

    fn hiding(&self) -> WeakSet<Element> {
        self.0.get(HIDING_POPOVERS).unchecked_into()
    }

    fn release(&self, slot: u32, view: &Window) {
        self.0.set(slot, (self.count(slot) - 1.0).max(0.0).into());
        if self.has_pending() || self.callbacks().length() == 0 {
            return;
        }
        let playback = self.clone();
        let owner = view.clone();
        let task = Closure::<dyn FnMut()>::once_aborting(move || {
            if playback.has_pending() {
                return;
            }
            let callbacks = playback.callbacks();
            playback.0.set(SETTLED_CALLBACKS, Array::new().into());
            for callback in callbacks.iter() {
                owner.queue_microtask(callback.unchecked_ref());
            }
        });
        view.queue_microtask(task.into_js_value().unchecked_ref());
    }
}

struct OperationLease {
    operations: Operations,
    view: Window,
}

impl Drop for OperationLease {
    fn drop(&mut self) {
        self.operations.release(OWN_OPERATIONS, &self.view);
    }
}

pub(crate) fn run_popover_operation<T>(doc: &Document, operation: impl FnOnce() -> T) -> T {
    let _lease = owner_window(doc).map(|view| {
        let operations = Operations::of(doc);
        operations.increment(OWN_OPERATIONS);
        OperationLease { operations, view }
    });
    operation()
}

pub(crate) fn after_popover_operations(doc: &Document, callback: impl FnOnce() + 'static) {
    let operations = Operations::of(doc);
    if operations.has_pending() {
        let callback = Closure::<dyn FnMut()>::once_aborting(callback).into_js_value();
        operations.callbacks().push(&callback);
    } else {
        callback();
    }
}

pub(crate) fn has_popover_operations(doc: &Document) -> bool {
    Operations::of(doc).has_pending()
}

pub(crate) fn is_popover_operation_in_flight(doc: &Document) -> bool {
    Operations::of(doc).count(OWN_OPERATIONS) > 0.0
}

pub(crate) fn is_browser_hide_in_flight(doc: &Document) -> bool {
    Operations::of(doc).count(BROWSER_HIDES) > 0.0
}

fn owner_window(doc: &Document) -> Option<Window> {
    doc.default_view().or_else(web_sys::window)
}

/// Tracks a browser-initiated hide through its toggle or the next task.
/// The observer can be dropped early when the component unmounts.
pub(crate) struct BrowserHide(Rc<HideState>);

type HideListener = Closure<dyn Fn(Event)>;

struct HideState {
    popover: Element,
    view: Window,
    operations: Operations,
    is_finished: Cell<bool>,
    listener: RefCell<Option<HideListener>>,
    timer: RefCell<Option<HideTimer>>,
}

struct HideTimer {
    id: i32,
    _callback: Closure<dyn Fn()>,
}

impl BrowserHide {
    pub(crate) fn observe(popover: &Element) -> Option<Self> {
        let doc = popover.owner_document()?;
        let view = owner_window(&doc)?;
        let operations = Operations::of(&doc);
        if operations.hiding().has(popover) {
            return None;
        }
        operations.hiding().add(popover);
        operations.increment(BROWSER_HIDES);
        let state = Rc::new(HideState {
            popover: popover.clone(),
            view,
            operations,
            is_finished: Cell::new(false),
            listener: RefCell::new(None),
            timer: RefCell::new(None),
        });
        let hide = Self(state);
        let weak = Rc::downgrade(&hide.0);
        let listener = Closure::<dyn Fn(Event)>::own_aborting(move |_| {
            if let Some(state) = weak.upgrade() {
                state.finish();
            }
        });
        popover
            .add_event_listener_with_callback("toggle", listener.as_ref().unchecked_ref())
            .ok()?;
        *hide.0.listener.borrow_mut() = Some(listener);
        let weak = Rc::downgrade(&hide.0);
        let timer = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.finish();
            }
        });
        let id = hide
            .0
            .view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                timer.as_ref().unchecked_ref(),
                0,
            )
            .ok()?;
        *hide.0.timer.borrow_mut() = Some(HideTimer {
            id,
            _callback: timer,
        });
        Some(hide)
    }
}

impl HideState {
    fn finish(&self) {
        if self.is_finished.replace(true) {
            return;
        }
        if let Some(listener) = self.listener.borrow_mut().take() {
            let _ = self
                .popover
                .remove_event_listener_with_callback("toggle", listener.as_ref().unchecked_ref());
        }
        if let Some(timer) = self.timer.borrow_mut().take() {
            self.view.clear_timeout_with_handle(timer.id);
        }
        self.operations.hiding().delete(&self.popover);
        self.operations.release(BROWSER_HIDES, &self.view);
    }
}

impl Drop for BrowserHide {
    fn drop(&mut self) {
        self.0.finish();
    }
}
