// StatusDot owns native placement and activation; Tooltip owns its surface.
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

pub(super) struct StatusDotTooltipSupport {
    pub onmounted: EventHandler<MountedEvent>,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
    pub onkeyup: EventHandler<KeyboardEvent>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, PartialEq)]
struct Config {
    id: String,
    label: String,
    tooltip: Option<String>,
    caller_attributes: Vec<String>,
}

pub(super) fn use_status_dot_tooltip(
    id: String,
    label: String,
    tooltip: Option<String>,
    caller_attribute_names: Vec<String>,
) -> StatusDotTooltipSupport {
    #[cfg(target_arch = "wasm32")]
    return browser::use_binding(Config {
        id,
        label,
        tooltip,
        caller_attributes: caller_attribute_names,
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, label, tooltip, caller_attribute_names);
        StatusDotTooltipSupport {
            onmounted: EventHandler::new(|_| {}),
            onclick: EventHandler::new(|_| {}),
            onkeydown: EventHandler::new(|_| {}),
            onkeyup: EventHandler::new(|_| {}),
        }
    }
}
