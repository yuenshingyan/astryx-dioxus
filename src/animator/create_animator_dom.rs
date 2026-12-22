use wasm_bindgen::{JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::HtmlElement;

use super::create_animator::{
    AnimatorError, AnimatorFuture, AnimatorOptions, AnimatorSnapshot, AnimatorValues,
};
use crate::motion::link;

// wasm-bindgen records only explicit module imports, not transitive JS imports.
// Keep the canonical factory snippet alongside this boundary's snippet.
#[wasm_bindgen(module = "/src/animator/create_animator.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = createAttachableAnimator)]
    static SOURCE_FACTORY: JsValue;
}

#[wasm_bindgen(module = "/src/animator/create_animator_dom.js")]
extern "C" {
    #[wasm_bindgen(catch, js_name = createRustAnimator)]
    fn create_rust_animator() -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, js_name = rustAnimatorValues)]
    fn rust_animator_values(
        x: f64,
        y: f64,
        scale: f64,
        rotate: f64,
        opacity: f64,
    ) -> Result<JsValue, JsValue>;

    // These two JS boundaries catch source throws and promise rejections themselves,
    // routing both through the once-closure so its allocation is always released.
    #[wasm_bindgen(js_name = animateRustAnimator)]
    fn animate_rust_animator(
        handle: &JsValue,
        target: &JsValue,
        velocity: &JsValue,
        callback: JsValue,
    );

    #[wasm_bindgen(js_name = decayRustAnimator)]
    fn decay_rust_animator(handle: &JsValue, velocity: &JsValue, callback: JsValue);

    #[wasm_bindgen(catch, js_name = setRustAnimator)]
    fn set_rust_animator(handle: &JsValue, values: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_name = snapshotRustAnimator)]
    fn snapshot_rust_animator(handle: &JsValue, is_velocity: bool) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, js_name = readRustAnimatorChannel)]
    fn read_rust_animator_channel(snapshot: &JsValue, channel: &str) -> Result<f64, JsValue>;

    #[wasm_bindgen(catch, js_name = stopRustAnimator)]
    fn stop_rust_animator(handle: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_name = destroyRustAnimator)]
    fn destroy_rust_animator(handle: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_name = attachRustAnimator)]
    fn attach_rust_animator(handle: &JsValue, element: &JsValue) -> Result<(), JsValue>;
}

#[derive(Clone)]
pub(super) struct AnimatorDom {
    handle: JsValue,
}

impl AnimatorDom {
    pub(super) fn new() -> Result<Self, AnimatorError> {
        link();
        SOURCE_FACTORY.with(|_| ());
        let handle = create_rust_animator().map_err(|_| AnimatorError::InitializationFailed)?;
        Ok(Self { handle })
    }

    pub(super) fn animate(
        &self,
        target: AnimatorValues,
        options: AnimatorOptions,
    ) -> AnimatorFuture {
        let values = values_to_js(target)
            .and_then(|target| values_to_js(options.velocity).map(|velocity| (target, velocity)));
        let (target, velocity) = match values {
            Ok(values) => values,
            Err(err) => return AnimatorFuture::ready(Err(err)),
        };
        let (future, complete) = AnimatorFuture::pending();
        let callback = Closure::once_into_js(complete);
        animate_rust_animator(&self.handle, &target, &velocity, callback);
        future
    }

    pub(super) fn decay(&self, velocity: AnimatorValues) -> AnimatorFuture {
        let velocity = match values_to_js(velocity) {
            Ok(velocity) => velocity,
            Err(err) => return AnimatorFuture::ready(Err(err)),
        };
        let (future, complete) = AnimatorFuture::pending();
        let callback = Closure::once_into_js(complete);
        decay_rust_animator(&self.handle, &velocity, callback);
        future
    }

    pub(super) fn set(&self, values: AnimatorValues) -> Result<(), AnimatorError> {
        let values = values_to_js(values)?;
        set_rust_animator(&self.handle, &values).map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn get(&self, is_velocity: bool) -> Result<AnimatorSnapshot, AnimatorError> {
        let snapshot = snapshot_rust_animator(&self.handle, is_velocity)
            .map_err(|_| AnimatorError::OperationFailed)?;
        let read = |channel| {
            read_rust_animator_channel(&snapshot, channel)
                .map_err(|_| AnimatorError::OperationFailed)
        };
        Ok(AnimatorSnapshot {
            x: read("x")?,
            y: read("y")?,
            scale: read("scale")?,
            rotate: read("rotate")?,
            opacity: read("opacity")?,
        })
    }

    pub(super) fn stop(&self) -> Result<(), AnimatorError> {
        stop_rust_animator(&self.handle).map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn destroy(&self) -> Result<(), AnimatorError> {
        destroy_rust_animator(&self.handle).map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn attach(&self, element: Option<&HtmlElement>) -> Result<(), AnimatorError> {
        let detached = JsValue::NULL;
        let element = element.map(AsRef::as_ref).unwrap_or(&detached);
        attach_rust_animator(&self.handle, element).map_err(|_| AnimatorError::AttachmentFailed)
    }
}

fn values_to_js(values: AnimatorValues) -> Result<JsValue, AnimatorError> {
    let finite = |value: Option<f64>| value.filter(|value| value.is_finite()).unwrap_or(f64::NAN);
    rust_animator_values(
        finite(values.x),
        finite(values.y),
        finite(values.scale),
        finite(values.rotate),
        finite(values.opacity),
    )
    .map_err(|_| AnimatorError::OperationFailed)
}
