//! Thin Dioxus mount for the original framework-independent animator recipe.
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use astryx_dioxus::STYLES;

#[cfg(target_arch = "wasm32")]
use self::motion_modules::link;

#[cfg(target_arch = "wasm32")]
#[path = "motion_foundation/runtime_modules.rs"]
mod motion_modules;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/animator/create_animator.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = createAttachableAnimator)]
    static CREATE_ATTACHABLE: JsValue;
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/examples/showcase/create_animator.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = mountDeck)]
    static MOUNT_DECK: JsValue;
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/examples/create_animator.js")]
extern "C" {
    #[wasm_bindgen(js_name = mountAnimatorFactoryFixture)]
    fn mount_animator_factory_fixture();
    #[wasm_bindgen(js_name = cleanupAnimatorFactoryFixture)]
    fn cleanup_animator_factory_fixture();
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_drop(|| {
        #[cfg(target_arch = "wasm32")]
        cleanup_animator_factory_fixture();
    });
    rsx! {
        style { "{STYLES}" }
        style { "
            html, body {{ margin:0; background:white; }}
            #factory-a, #factory-b {{ position:absolute;left:0;top:40px;width:48px;height:64px;background:#3366cc;border-radius:6px; }}
            #factory-b {{top:140px;}}
        " }
        main {
            "data-astryx-theme": "neutral",
            onmounted: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    link();
                    drop((CREATE_ATTACHABLE.with(Clone::clone), MOUNT_DECK.with(Clone::clone)));
                    mount_animator_factory_fixture();
                }
            },
            div { id: "factory-a" }
            div { id: "factory-b" }
            div { id: "factory-deck-wrapper", style: "display:grid;gap:16px;padding:16px;max-width:360px;margin-left:420px",
                div { id: "factory-table", style: "height:200px;display:grid;place-items:center" }
                button { id: "factory-discard", r#type: "button", "Discard the top card" }
            }
            section { style: "margin-left:420px;margin-top:32px",
                button { id: "factory-exit-control", r#type: "button", "Remove focused example" }
                div { id: "factory-exit", style: "width:180px;height:80px;background:lightblue",
                    button { id: "factory-exit-descendant", r#type: "button", "Press Delete to remove this example" }
                }
                output { id: "factory-exit-status" }
            }
        }
    }
}
