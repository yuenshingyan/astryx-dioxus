//! Signal-driven anchor readiness and viewport visibility, without polling.

use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Window};

use super::platform;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

struct Observer {
    value: JsValue,
    _callback: Closure<dyn FnMut(Array, JsValue)>,
}

impl Observer {
    fn new(
        view: &Window,
        kind: &str,
        element: &Element,
        options: Option<&Object>,
        callback: impl FnMut(Array, JsValue) + 'static,
    ) -> Result<Option<Self>, JsValue> {
        let Some(constructor) = platform::method(view, kind) else {
            return Ok(None);
        };
        let callback = Closure::<dyn FnMut(Array, JsValue)>::own_aborting(callback);
        let value = Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?;
        let observer = Self {
            value,
            _callback: callback,
        };
        let observe = Reflect::get(&observer.value, &"observe".into())?.dyn_into::<Function>()?;
        if let Some(options) = options {
            observe.call2(&observer.value, element, options)?;
        } else {
            observe.call1(&observer.value, element)?;
        }
        Ok(Some(observer))
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        if let Some(disconnect) = platform::method(&self.value, "disconnect") {
            let _ = disconnect.call0(&self.value);
        }
    }
}

pub(super) struct AnchorObservation {
    _resize: Option<ResizeObservation>,
    _observers: Vec<Observer>,
    _listeners: Vec<InputSubscription>,
}

impl AnchorObservation {
    pub fn wait(anchor: &Element, callback: impl Fn() + 'static) -> Result<Self, JsValue> {
        let view = anchor
            .owner_document()
            .and_then(|doc| doc.default_view())
            .ok_or_else(|| JsValue::from_str("layer anchor has no owner window"))?;
        let callback: Rc<dyn Fn()> = Rc::new(callback);
        let resize_callback = callback.clone();
        let resize = ResizeObservation::new(&view, move |_| resize_callback());
        if let Some(resize) = &resize {
            resize.observe(anchor, ResizeBox::Content);
        }
        let mut observers = Vec::new();
        let intersection_callback = callback.clone();
        observers.extend(Observer::new(
            &view,
            "IntersectionObserver",
            anchor,
            None,
            move |_, _| intersection_callback(),
        )?);
        let mut listeners = Vec::new();
        if let Some(dialog) = anchor.closest("dialog")? {
            let options = Object::new();
            Reflect::set(&options, &"attributes".into(), &JsValue::TRUE)?;
            Reflect::set(
                &options,
                &"attributeFilter".into(),
                &Array::of1(&"open".into()),
            )?;
            let mutation_callback = callback.clone();
            observers.extend(Observer::new(
                &view,
                "MutationObserver",
                &dialog,
                Some(&options),
                move |_, _| mutation_callback(),
            )?);
            listeners.push(listen_input(
                dialog.as_ref(),
                "toggle",
                move |_| {
                    callback();
                    Ok(())
                },
                InputListenerOptions::default(),
            )?);
        }
        Ok(Self {
            _resize: resize,
            _observers: observers,
            _listeners: listeners,
        })
    }

    pub fn visibility(
        anchor: &Element,
        callback: impl Fn(bool) + 'static,
    ) -> Result<Self, JsValue> {
        let view = anchor
            .owner_document()
            .and_then(|doc| doc.default_view())
            .ok_or_else(|| JsValue::from_str("layer anchor has no owner window"))?;
        let rect = platform::rect(anchor);
        let height = view.inner_height()?.as_f64().unwrap_or_default();
        let width = view.inner_width()?.as_f64().unwrap_or_default();
        callback(
            rect.bottom >= 0.0 && rect.right >= 0.0 && rect.top <= height && rect.left <= width,
        );
        let mut observers = Vec::new();
        observers.extend(Observer::new(
            &view,
            "IntersectionObserver",
            anchor,
            None,
            move |entries, _| {
                if entries.length() > 0
                    && let Some(is_visible) =
                        platform::field(&entries.get(entries.length() - 1), "isIntersecting")
                            .as_bool()
                {
                    callback(is_visible);
                }
            },
        )?);
        Ok(Self {
            _resize: None,
            _observers: observers,
            _listeners: Vec::new(),
        })
    }
}
