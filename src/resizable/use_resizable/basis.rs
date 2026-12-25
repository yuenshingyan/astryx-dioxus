use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element as DomElement, Window, window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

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
    resize: RefCell<Option<ResizeObservation>>,
    previous: Cell<Reading>,
    publish: Callback<Option<f64>>,
}

impl BasisState {
    fn measure(&self) {
        let extent = if self.id.is_none() {
            let value = if self.is_vertical {
                self.view.inner_height()
            } else {
                self.view.inner_width()
            };
            value.ok().and_then(|value| value.as_f64())
        } else {
            self.basis.borrow().as_ref().map(|basis| {
                f64::from(if self.is_vertical {
                    basis.client_height()
                } else {
                    basis.client_width()
                })
            })
        }
        .filter(|extent| *extent > 0.0);
        let reading = extent.map_or(Reading::Unavailable, Reading::Extent);
        if self.previous.replace(reading) != reading {
            self.publish.call(extent);
        }
    }

    fn retarget(&self) {
        let next = self
            .id
            .as_ref()
            .and_then(|id| self.document.get_element_by_id(id));
        let previous = self.basis.borrow().clone();
        if previous != next {
            if let Some(resize) = self.resize.borrow().as_ref() {
                resize.disconnect();
                if let Some(next) = &next {
                    resize.observe(next, ResizeBox::Content);
                }
            }
            self.basis.replace(next);
        }
        self.measure();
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
                        current.measure();
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            )
            .ok()?;
            state.measure();
            return Some(Self::Viewport {
                _state: state,
                _listener: listener,
            });
        }
        let current = Rc::downgrade(&state);
        let resize = ResizeObservation::new(&view, move |_| {
            if let Some(current) = current.upgrade() {
                current.measure();
            }
        })?;
        state.resize.replace(Some(resize));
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
