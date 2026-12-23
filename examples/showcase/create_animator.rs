use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

#[cfg(target_arch = "wasm32")]
use self::motion_modules::link;

#[cfg(target_arch = "wasm32")]
#[path = "../motion_foundation/runtime_modules.rs"]
mod motion_modules;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/animator/create_animator.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = createAttachableAnimator)]
    static SHOWCASE_CREATE_ATTACHABLE: JsValue;
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/examples/showcase/create_animator.js")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = mountDeck)]
    static SHOWCASE_MOUNT_DECK: JsValue;
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/examples/showcase/create_animator_mount.js")]
extern "C" {
    #[wasm_bindgen(js_name = mountAnimatorDeckExample)]
    fn mount_animator_deck_example();
    #[wasm_bindgen(js_name = unmountAnimatorDeckExample)]
    fn unmount_animator_deck_example();
}

#[component]
pub(crate) fn CreateAnimatorExamples() -> Element {
    let mut is_shown = use_signal(|| true);
    rsx! {
        section { id: "create-animator-examples",
            h2 { "createAnimator" }
            h3 { "Playing cards in plain JavaScript" }
            p { "Drag gently to return, throw sideways to discard, or use the Discard button." }
            button { id: "factory-showcase-toggle", r#type: "button",
                "aria-expanded": is_shown(), "aria-controls": "factory-deck-stage",
                onclick: move |_| is_shown.toggle(),
                if is_shown() { "Hide playing cards" } else { "Show playing cards" }
            }
            if is_shown() { PlayingCardsDeck {} }
        }
    }
}

#[component]
fn PlayingCardsDeck() -> Element {
    use_drop(|| {
        #[cfg(target_arch = "wasm32")]
        unmount_animator_deck_example();
    });
    rsx! {
        // The recipe owns no surrounding surface or native-control reset.
        // Match its original documentation caller without changing library CSS.
        style { "
            #factory-deck-stage {{ display:grid; place-items:center; width:360px;
                background:var(--color-background-surface); font-family:var(--font-family-body);
                font-size:16px; line-height:1.5; color:var(--color-text-primary);
                -webkit-font-smoothing:antialiased; -moz-osx-font-smoothing:grayscale; }}
            #factory-deck-wrapper, #factory-deck-wrapper * {{ box-sizing:border-box; border:0 solid currentColor; }}
            #factory-discard {{ display:block; font:inherit; color:inherit; margin:0; padding:0;
                border:0 solid currentColor; background:transparent; cursor:pointer; appearance:button; }}
        " }
        div { id: "factory-deck-stage", "data-astryx-theme": "neutral",
            onmounted: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    link();
                    drop((SHOWCASE_CREATE_ATTACHABLE.with(Clone::clone), SHOWCASE_MOUNT_DECK.with(Clone::clone)));
                    mount_animator_deck_example();
                }
            },
            div { id: "factory-deck-wrapper", style: "display:grid;gap:16px;padding:16px;max-width:360px",
                div { id: "factory-table", style: "height:200px;display:grid;place-items:center" }
                button { id: "factory-discard", r#type: "button", "Discard the top card" }
            }
        }
    }
}
