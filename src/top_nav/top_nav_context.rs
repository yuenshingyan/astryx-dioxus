use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{MouseEvent as WebMouseEvent, PointerEvent as WebPointerEvent};

#[derive(Clone, Copy)]
pub(super) struct TopNavMegaMenuCloseContext(pub EventHandler<()>);

pub(super) fn pick_closes(event: &MouseEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(click) = event.data().downcast::<WebMouseEvent>() {
        // Dioxus exposes the native click as a MouseEvent, even when the browser
        // supplies a PointerEvent. Keyboard and AT clicks have no pointer type.
        return match click
            .dyn_ref::<WebPointerEvent>()
            .map(WebPointerEvent::pointer_type)
            .as_deref()
        {
            Some("touch" | "pen") => true,
            Some("mouse") => false,
            _ => click.detail() == 0,
        };
    }
    let _ = event;
    false
}
