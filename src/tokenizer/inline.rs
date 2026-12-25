use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct InlineActions {
    pub(crate) on_focus: EventHandler<()>,
    pub(crate) on_compact: EventHandler<bool>,
    pub(crate) on_sheet_closed: EventHandler<()>,
    pub(crate) on_dismiss: EventHandler<()>,
}

pub(crate) fn use_inline_controller(actions: Option<InlineActions>) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    return browser::use_inline_controller(actions);
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(InlineActions {
            on_focus,
            on_compact,
            on_sheet_closed,
            on_dismiss,
        }) = actions
        {
            let _ = (on_focus, on_compact, on_sheet_closed, on_dismiss);
        }
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser;
