//! Test-only WASM entry for independent copies of the public pan factory.

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
    use web_sys::Element;
    use web_sys::js_sys::Function;

    use astryx_dioxus::{
        PanGesture, PanGestureAxis, PanGestureOptions, PanGestureState, create_pan_gesture,
    };

    #[wasm_bindgen]
    pub struct ProbePan(PanGesture);

    #[wasm_bindgen]
    impl ProbePan {
        #[wasm_bindgen(constructor)]
        pub fn new(
            element: &Element,
            axis: Option<String>,
            callback: Function,
        ) -> Result<Self, JsValue> {
            let axis = match axis.as_deref() {
                None => None,
                Some("x") => Some(PanGestureAxis::X),
                Some("y") => Some(PanGestureAxis::Y),
                _ => return Err(JsValue::from_str("A pan axis must be x, y, or omitted")),
            };
            let view = element.owner_document().and_then(|doc| doc.default_view());
            let pan = create_pan_gesture(element, PanGestureOptions { axis }, move |event| {
                let state = match event.state {
                    PanGestureState::Began => "began",
                    PanGestureState::Changed => "changed",
                    PanGestureState::Ended => "ended",
                    PanGestureState::Cancelled => "cancelled",
                };
                if let Err(error) = callback.call5(
                    &JsValue::UNDEFINED,
                    &state.into(),
                    &event.translation.x.into(),
                    &event.translation.y.into(),
                    &event.velocity.x.into(),
                    &event.velocity.y.into(),
                ) && let Some(view) = &view
                {
                    let throw = Closure::once_into_js(move || Err::<(), _>(error));
                    view.queue_microtask(throw.unchecked_ref());
                }
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
            Ok(Self(pan))
        }

        pub fn destroy(&self) -> Result<(), JsValue> {
            self.0
                .destroy()
                .map_err(|error| JsValue::from_str(&error.to_string()))
        }
    }
}

// The test calls exports directly. It does not create another renderer root.
fn main() {}
