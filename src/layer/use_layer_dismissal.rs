use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

// wasm-bindgen does not traverse local ES-module imports. Explicitly retain
// these existing exports as snippet dependencies, without replacing their
// original module owners or creating a second runtime registry.
#[wasm_bindgen(module = "/src/layer/use_layer_dismissal.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = LayerDismissalController)]
    static DISMISSAL_CONTROLLER: JsValue;
}

#[wasm_bindgen(module = "/src/layer/layer_stack.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = registerLayer)]
    static REGISTER_LAYER: JsValue;
}

#[wasm_bindgen(module = "/src/utils/ime.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = isImeKeyEvent)]
    static IS_IME_KEY_EVENT: JsValue;
}

#[wasm_bindgen(module = "/src/utils/shared_realm_module.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = sharedState)]
    static SHARED_STATE: JsValue;
}

pub(crate) fn link_layer_dismissal_modules() {
    drop((
        DISMISSAL_CONTROLLER.with(Clone::clone),
        REGISTER_LAYER.with(Clone::clone),
        IS_IME_KEY_EVENT.with(Clone::clone),
        SHARED_STATE.with(Clone::clone),
    ));
}
