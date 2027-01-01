//! Native observation owned by Astryx DropdownMenu/useMenuOverflow.ts.

use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, EventTarget, Window};

use super::menu_platform::listen;
use crate::utils::input_stream::InputSubscription;
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

pub(crate) struct MenuOverflow {
    _resize: Option<ResizeObservation>,
    mutation: Option<JsValue>,
    _mutation_callback: Closure<dyn FnMut()>,
    _listeners: Vec<InputSubscription>,
}

impl MenuOverflow {
    pub(crate) fn observe(root: &Element, view: &Window, measure: Rc<dyn Fn()>) -> Self {
        measure();
        let resize_measure = measure.clone();
        let resize = ResizeObservation::new(view, move |_| resize_measure());
        if let Some(observer) = &resize {
            observer.observe(root, ResizeBox::Content);
        }
        let mutation_measure = measure.clone();
        let mutation_callback = Closure::<dyn FnMut()>::own_aborting(move || mutation_measure());
        let mutation = Reflect::get(view, &"MutationObserver".into())
            .ok()
            .and_then(|constructor| constructor.dyn_into::<Function>().ok())
            .and_then(|constructor| {
                Reflect::construct(&constructor, &Array::of1(mutation_callback.as_ref())).ok()
            })
            .filter(|observer| {
                let options = Object::new();
                for name in ["childList", "characterData", "subtree"] {
                    if Reflect::set(&options, &name.into(), &JsValue::TRUE).is_err() {
                        return false;
                    }
                }
                Reflect::get(observer, &"observe".into())
                    .and_then(|method| method.dyn_into::<Function>())
                    .and_then(|method| method.call2(observer, root, &options))
                    .is_ok()
            });
        let mut listeners = Vec::new();
        for (target, event, is_capture) in [
            (root.clone().unchecked_into::<EventTarget>(), "load", true),
            (
                view.clone().unchecked_into::<EventTarget>(),
                "resize",
                false,
            ),
        ] {
            let measure = measure.clone();
            listeners.extend(listen(&target, event, is_capture, false, move |_| {
                measure()
            }));
        }
        if let Ok(viewport) = Reflect::get(view, &"visualViewport".into())
            .and_then(|viewport| viewport.dyn_into::<EventTarget>())
        {
            listeners.extend(listen(&viewport, "resize", false, false, move |_| {
                measure()
            }));
        }
        Self {
            _resize: resize,
            mutation,
            _mutation_callback: mutation_callback,
            _listeners: listeners,
        }
    }
}

impl Drop for MenuOverflow {
    fn drop(&mut self) {
        if let Some(observer) = self.mutation.take() {
            let _ = Reflect::get(&observer, &"disconnect".into())
                .and_then(|method| method.dyn_into::<Function>())
                .and_then(|method| method.call0(&observer));
        }
    }
}
