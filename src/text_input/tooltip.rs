use dioxus::prelude::*;

use crate::field_status::status_icon;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{Icon, IconSize, InputStatusType};

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use self::browser::use_binding;

/// Binds the existing tooltip manager to the wrapper or to the status button.
pub(super) fn use_text_input_tooltip(
    anchor: &str,
    message: Option<&str>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_binding(anchor.to_owned(), message.map(str::to_owned), is_status)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (anchor, message, is_status);
        use_callback(|_: MountedEvent| {})
    }
}

#[component]
pub(super) fn StatusTooltip(anchor: String, severity: InputStatusType, message: String) -> Element {
    let (key, fallback) = match severity {
        InputStatusType::Error => ("@astryx.input.statusButton.error", "Error"),
        InputStatusType::Warning => ("@astryx.input.statusButton.warning", "Warning"),
        InputStatusType::Success => ("@astryx.input.statusButton.success", "Success"),
    };
    let label = use_message(key, fallback);
    let mount = use_text_input_tooltip(&anchor, Some(&message), true);
    rsx! {
        button { r#type: "button", class: "astryx-text-input__status-button",
            "data-astryx-text-input-tip": anchor.clone(), "data-astryx-rendered-tooltip": "", "aria-label": label,
            "aria-describedby": format!("{anchor}-tooltip"), onmounted: mount,
            Icon { icon: status_icon(severity), size: IconSize::Small,
                class: "astryx-text-input__status-icon", color: "var(--_text-input-border)" }
        }
        {tooltip_element(&anchor, Some(&message))}
    }
}
