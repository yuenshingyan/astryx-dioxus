use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element as DomElement, Window, window};

use super::super::resizable_model::measure_content_box;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{
    ResizeNotification, ResizeSubscription, observe_resize,
};

#[wasm_bindgen]
extern "C" {
    type BasisMutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &BasisMutationObserver,
        node: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &BasisMutationObserver);
}

#[derive(Clone, Copy, PartialEq)]
enum Reading {
    Unread,
    Unavailable,
    Extent(f64),
}

struct BasisState {
    view: Window,
    document: Document,
    id: Option<String>,
    is_vertical: bool,
    basis: RefCell<Option<DomElement>>,
    resize: RefCell<Option<ResizeSubscription>>,
    previous: Cell<Reading>,
    publish: Callback<Option<f64>>,
}

impl BasisState {
    fn publish(&self, extent: Option<f64>) {
        let extent = extent.filter(|extent| extent.is_finite() && *extent > 0.0);
        let reading = extent.map_or(Reading::Unavailable, Reading::Extent);
        if self.previous.replace(reading) != reading {
            self.publish.call(extent);
        }
    }

    fn measure_viewport(&self) {
        // Both axes explicitly inherit the viewport's width when no ID is supplied.
        self.publish(
            self.view
                .inner_width()
                .ok()
                .and_then(|value| value.as_f64()),
        );
    }

    fn retarget(self: &Rc<Self>) {
        let next = self
            .id
            .as_ref()
            .and_then(|id| self.document.get_element_by_id(id));
        if *self.basis.borrow() == next {
            if next.is_none() {
                self.publish(None);
            }
            return;
        }
        drop(self.resize.take());
        self.basis.replace(next.clone());
        let Some(next) = next else {
            self.publish(None);
            return;
        };
        let current = Rc::downgrade(self);
        let callback = Rc::new(move |notification| {
            let Some(current) = current.upgrade() else {
                return;
            };
            let (target, entry) = match notification {
                ResizeNotification::Initial(target) => (target, None),
                ResizeNotification::Layout(entry) => (entry.target(), Some(entry)),
                ResizeNotification::AlreadyObserved => return,
            };
            if current.basis.borrow().as_ref() == Some(&target) {
                current.publish(measure_content_box(
                    &current.view,
                    &target,
                    current.is_vertical,
                    entry.as_ref(),
                ));
            }
        });
        self.resize.replace(observe_resize(&next, callback, false));
    }
}

struct MutationWatch {
    observer: BasisMutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl Drop for MutationWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

enum BasisWatch {
    Viewport {
        _state: Rc<BasisState>,
        _listener: InputSubscription,
    },
    Element {
        _mutation: MutationWatch,
        _state: Rc<BasisState>,
    },
}

impl BasisWatch {
    fn new(id: Option<String>, is_vertical: bool, publish: Callback<Option<f64>>) -> Option<Self> {
        let view = window()?;
        let document = view.document()?;
        let state = Rc::new(BasisState {
            view: view.clone(),
            document: document.clone(),
            id,
            is_vertical,
            basis: RefCell::new(None),
            resize: RefCell::new(None),
            previous: Cell::new(Reading::Unread),
            publish,
        });
        if state.id.is_none() {
            let current = Rc::downgrade(&state);
            let listener = listen_input(
                view.as_ref(),
                "resize",
                move |_| {
                    if let Some(current) = current.upgrade() {
                        current.measure_viewport();
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            )
            .ok()?;
            state.measure_viewport();
            return Some(Self::Viewport {
                _state: state,
                _listener: listener,
            });
        }
        let current = Rc::downgrade(&state);
        let callback = Closure::<dyn Fn(Array)>::own_aborting(move |_| {
            if let Some(current) = current.upgrade() {
                current.retarget();
            }
        });
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into()).ok()?;
        if !constructor.is_function() {
            return None;
        }
        let observer: BasisMutationObserver = Reflect::construct(
            constructor.unchecked_ref::<Function>(),
            &Array::of1(callback.as_ref()),
        )
        .ok()?
        .unchecked_into();
        let mutation = MutationWatch {
            observer,
            _callback: callback,
        };
        let options = Object::new();
        for name in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &JsValue::from_str(name), &JsValue::TRUE).ok()?;
        }
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            &Array::of1(&"id".into()),
        )
        .ok()?;
        mutation
            .observer
            .observe(&document.document_element()?, &options)
            .ok()?;
        state.retarget();
        Some(Self::Element {
            _mutation: mutation,
            _state: state,
        })
    }
}

pub(super) fn use_basis(id: Option<String>, is_vertical: bool) -> Signal<Option<f64>> {
    let mut measurement = use_signal(|| None);
    let publish = use_callback(move |next| {
        if *measurement.peek() != next {
            measurement.set(next);
        }
    });
    let owner = use_hook(|| Rc::new(RefCell::new(None::<BasisWatch>)));
    let cleanup = owner.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_effect(use_reactive(
        &(id, is_vertical),
        move |(id, is_vertical)| {
            let previous = owner.borrow_mut().take();
            drop(previous);
            measurement.set(None);
            owner.replace(BasisWatch::new(id, is_vertical, publish));
        },
    ));
    measurement
}
