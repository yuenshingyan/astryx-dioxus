#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
pub(super) use self::browser::use_trigger;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn use_trigger(
    id: &str,
    control_box: Option<&str>,
    tooltip: Option<&str>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    let _ = (id, control_box, tooltip, is_status);
    EventHandler::new(|_| {})
}
