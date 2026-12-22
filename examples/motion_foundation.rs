//! Native-browser fixture for the private, source-owned motion foundation.
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
use self::runtime_modules::link;

#[cfg(target_arch = "wasm32")]
#[path = "motion_foundation/runtime_modules.rs"]
mod runtime_modules;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/examples/motion_foundation.js")]
extern "C" {
    #[wasm_bindgen(js_name = mountMotionFoundation)]
    fn mount_motion_foundation();
    #[wasm_bindgen(js_name = cleanupMotionFoundation)]
    fn cleanup_motion_foundation();
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_drop(|| {
        #[cfg(target_arch = "wasm32")]
        cleanup_motion_foundation();
    });
    rsx! {
        style {
            "html,body {{ margin:0; background:white; }}\n\
             #motion-stage {{ position:relative; width:700px; height:500px; }}\n\
             .motion-box {{ position:absolute; left:0; top:40px; width:48px; height:48px; background:#3366cc; }}\n\
             #motion-b {{ top:120px; background:#cc6633; }}\n\
             #motion-dialog::backdrop {{ background:black; opacity:0; }}"
        }
        main {
            id: "motion-stage",
            onmounted: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    link();
                    mount_motion_foundation();
                }
            },
            div { id: "motion-a", class: "motion-box" }
            div { id: "motion-b", class: "motion-box" }
            dialog { id: "motion-dialog", "Motion test dialog" }
        }
    }
}
