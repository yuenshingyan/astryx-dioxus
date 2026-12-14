use dioxus::prelude::*;

use crate::field_status::status_icon;
use crate::hooks::use_press_feedback::PRESS_FEEDBACK_CONTROLLER;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::{TOOLTIP_CONTROLLER, tooltip_element};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{Icon, IconSize, InputStatusType};

/// Binds the existing tooltip manager to the wrapper or to the status button.
pub(super) fn use_text_input_tooltip(
    anchor: &str,
    message: Option<&str>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut is_mounted = use_signal(|| false);
    let config = (anchor.to_owned(), message.map(str::to_owned), is_status);
    use_effect(use_reactive(&config, move |config| {
        if !is_mounted() {
            return;
        }
        let previous = *controller.peek();
        if let Some(previous) = previous {
            if config.1.is_some() {
                let _ = previous.send(config);
            } else {
                let _ = previous.send("dispose");
                controller.set(None);
            }
        } else if config.1.is_some() {
            let eval = document::eval(&format!(
                "{INPUT_STREAM_CONTROLLER}\n{TOOLTIP_CONTROLLER}\n{PRESS_FEEDBACK_CONTROLLER}\n{}",
                include_str!("tooltip.js"),
            ));
            let _ = eval.send(config);
            controller.set(Some(eval));
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
    });
    EventHandler::new(move |_| is_mounted.set(true))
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
