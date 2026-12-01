use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::Element as DomElement;

use super::EntryAnimationPreset;

#[wasm_bindgen(module = "/src/hooks/use_entry_animation/entry_animation.js")]
extern "C" {
    type EntryPaintGate;

    #[wasm_bindgen(constructor)]
    fn new() -> EntryPaintGate;

    #[wasm_bindgen(method)]
    fn arm(this: &EntryPaintGate);

    #[wasm_bindgen(method)]
    fn cancel(this: &EntryPaintGate);

    #[wasm_bindgen(method, js_name = isReady)]
    fn is_ready(this: &EntryPaintGate) -> bool;

    #[wasm_bindgen(catch, js_name = playEntryAnimation)]
    fn play_entry_animation(node: &DomElement, preset: &str) -> Result<(), JsValue>;
}

pub(super) fn use_paint_gate() {
    let gate = use_context_provider(|| Rc::new(EntryPaintGate::new()));
    let cleanup = Rc::clone(&gate);
    use_drop(move || cleanup.cancel());
    use_effect(move || gate.arm());
}

pub(super) fn is_paint_complete() -> bool {
    try_consume_context::<Rc<EntryPaintGate>>().is_some_and(|gate| gate.is_ready())
}

pub(super) fn apply(preset: EntryAnimationPreset, event: &MountedEvent) {
    let data = event.data();
    let Some(node) = data.downcast::<DomElement>() else {
        return;
    };
    let preset = match preset {
        EntryAnimationPreset::SlideDown => "slideDown",
        EntryAnimationPreset::SlideUp => "slideUp",
        EntryAnimationPreset::FadeIn => "fadeIn",
        EntryAnimationPreset::ScaleIn => "scaleIn",
    };
    // Invalid scoped timing values must not prevent the content from mounting.
    let _ = play_entry_animation(node, preset);
}
