use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Function, Object, Reflect, Set, Symbol, try_iter};
use web_sys::{Document, Element, Window};

const ROTORS_KEY: &str = "astryx.dioxus.spinner.rotors";

#[derive(Clone)]
struct PhaseBatch {
    state: Object,
    pending: Set,
}

impl PhaseBatch {
    fn for_document(document: &Document) -> Option<Self> {
        let key = Symbol::for_(ROTORS_KEY);
        let state = Reflect::get(document.as_ref(), key.as_ref()).ok()?;
        if !state.is_null_or_undefined() {
            let pending = Reflect::get(&state, &"pending".into()).ok()?;
            // Set identity is document-owned, including independently loaded clients.
            return (state.is_object()
                && ["add", "delete", "clear"].iter().all(|name| {
                    Reflect::get(&pending, &JsValue::from_str(name))
                        .is_ok_and(|method| method.is_function())
                }))
            .then(|| Self {
                state: state.unchecked_into(),
                pending: pending.unchecked_into(),
            });
        }
        let state = Object::new();
        let pending = Set::new(&JsValue::UNDEFINED);
        if !Reflect::set(state.as_ref(), &"pending".into(), pending.as_ref()).ok()?
            || !Reflect::set(state.as_ref(), &"frame".into(), &JsValue::NULL).ok()?
            || !Reflect::set(document.as_ref(), key.as_ref(), state.as_ref()).ok()?
        {
            return None;
        }
        Some(Self { state, pending })
    }

    fn frame(&self) -> Option<i32> {
        Reflect::get(self.state.as_ref(), &"frame".into())
            .ok()?
            .as_f64()
            .map(|frame| frame as i32)
    }

    fn set_frame(&self, frame: Option<i32>) {
        let value = frame.map_or(JsValue::NULL, JsValue::from);
        let _ = Reflect::set(self.state.as_ref(), &"frame".into(), &value);
    }

    fn schedule(&self, view: &Window) -> bool {
        if self.frame().is_some() {
            return true;
        }
        let batch = self.clone();
        // Either frame delivery or cancellation consumes the same closure,
        // including when the last rotor belongs to another WASM instance.
        let callback = Closure::once_into_js(move |cancelled: JsValue| {
            batch.set_frame(None);
            let _ = Reflect::set(batch.state.as_ref(), &"deliver".into(), &JsValue::NULL);
            if cancelled.as_bool() != Some(true) {
                batch.flush();
            }
        });
        let function: &Function = callback.unchecked_ref();
        let Ok(frame) = view.request_animation_frame(function) else {
            let _ = function.call1(&JsValue::UNDEFINED, &JsValue::TRUE);
            return false;
        };
        self.set_frame(Some(frame));
        let _ = Reflect::set(self.state.as_ref(), &"deliver".into(), &callback);
        true
    }

    fn cancel_if_empty(&self, view: &Window) {
        if self.pending.size() != 0 {
            return;
        }
        let Some(frame) = self.frame() else { return };
        let _ = view.cancel_animation_frame(frame);
        if let Ok(callback) = Reflect::get(self.state.as_ref(), &"deliver".into())
            && callback.is_function()
        {
            let _ = callback
                .unchecked_ref::<Function>()
                .call1(&JsValue::UNDEFINED, &JsValue::TRUE);
        }
        self.set_frame(None);
    }

    fn flush(&self) {
        let mut animations = Vec::new();
        if let Ok(Some(rotors)) = try_iter(self.pending.as_ref()) {
            for rotor in rotors.filter_map(Result::ok) {
                let element: &Element = rotor.unchecked_ref();
                if element.is_connected()
                    && let Some(get_animations) = get_animations_method(element)
                    && let Ok(list) = get_animations.call0(element.as_ref())
                    && let Ok(Some(items)) = try_iter(&list)
                {
                    animations.extend(items.filter_map(Result::ok));
                }
            }
        }
        self.pending.clear();
        // getAnimations resolves style; do not invalidate it until every rotor
        // has been read, and never read a clock to approximate the start time.
        for animation in animations {
            let _ = Reflect::set(&animation, &"startTime".into(), &0.into());
        }
    }
}

pub(super) struct RotorRegistration {
    element: Element,
    view: Window,
    batch: PhaseBatch,
}

impl RotorRegistration {
    pub(super) fn attach(element: Element) -> Option<Self> {
        get_animations_method(&element)?;
        let document = element.owner_document()?;
        let view = document.default_view()?;
        let batch = PhaseBatch::for_document(&document)?;
        batch.pending.add(element.as_ref());
        let registration = Self {
            element,
            view,
            batch,
        };
        registration
            .batch
            .schedule(&registration.view)
            .then_some(registration)
    }
}

impl Drop for RotorRegistration {
    fn drop(&mut self) {
        self.batch.pending.delete(self.element.as_ref());
        self.batch.cancel_if_empty(&self.view);
    }
}

fn get_animations_method(element: &Element) -> Option<Function> {
    let method = Reflect::get(element.as_ref(), &"getAnimations".into()).ok()?;
    method.is_function().then(|| method.unchecked_into())
}
