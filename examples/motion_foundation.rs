//! Native-browser fixture for the private, source-owned motion foundation.
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::probe::{cleanup_motion_foundation, mount_motion_foundation};

#[cfg(target_arch = "wasm32")]
#[path = "../src/motion/mod.rs"]
mod motion;

#[cfg(target_arch = "wasm32")]
#[path = "motion_foundation/utils.rs"]
mod utils;

#[cfg(target_arch = "wasm32")]
#[path = "motion_foundation/private_attributes.rs"]
mod private_attributes;

#[cfg(target_arch = "wasm32")]
#[path = "motion_foundation/probe.rs"]
mod probe;

#[cfg(target_arch = "wasm32")]
#[path = "motion_probe/curve.rs"]
mod probe_curve;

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
                if let Err(error) = mount_motion_foundation() {
                    wasm_bindgen::throw_val(error);
                }
            },
            div { id: "motion-a", class: "motion-box" }
            div { id: "motion-b", class: "motion-box" }
            dialog { id: "motion-dialog", "Motion test dialog" }
        }
    }
}
