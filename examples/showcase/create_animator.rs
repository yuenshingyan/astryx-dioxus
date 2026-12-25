#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
#[path = "create_animator/deck.rs"]
pub(crate) mod deck;

#[component]
pub(crate) fn CreateAnimatorExamples() -> Element {
    let mut is_shown = use_signal(|| true);
    rsx! {
        section { id: "create-animator-examples",
            h2 { "createAnimator" }
            h3 { "Playing cards with the standalone Rust animator" }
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
    #[cfg(target_arch = "wasm32")]
    let mounted = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    {
        let cleanup = mounted.clone();
        use_drop(move || {
            cleanup.borrow_mut().take();
        });
    }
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
                    mounted.borrow_mut().take();
                    match deck::Deck::mount() {
                        Ok(deck) => *mounted.borrow_mut() = Some(deck),
                        Err(error) => astryx_dioxus::dev_warn("Animator example", &format!("Could not mount the deck: {error:?}")),
                    }
                }
            },
            div { id: "factory-deck-wrapper", style: "display:grid;gap:16px;padding:16px;max-width:360px",
                div { id: "factory-table", style: "height:200px;display:grid;place-items:center" }
                button { id: "factory-discard", r#type: "button", "Discard the top card" }
            }
        }
    }
}
