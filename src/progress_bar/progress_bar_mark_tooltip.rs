// Adapted from ProgressBar/ProgressBarMarkTooltip.tsx. Tooltip registration is
// deferred until a mark exists. This is not a public Tooltip implementation.
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

pub(super) fn use_progress_bar_mark_tooltip(
    id: String,
    label: String,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    return browser::use_mark(id, label);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, label);
        EventHandler::new(|_| {})
    }
}
