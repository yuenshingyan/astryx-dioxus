// Adapted from Astryx useInputStatusIcon. See THIRD_PARTY_NOTICES.md.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::hooks::use_press_feedback::PRESS_FEEDBACK_CONTROLLER;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::{TOOLTIP_CONTROLLER, tooltip_element};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{FieldStatusInput, Icon, IconSize, InputStatusType};

static NEXT_ANCHOR_ID: AtomicUsize = AtomicUsize::new(0);

/// Where a bordered input presents its status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputStatusVariant {
    /// Show a decorative glyph on the field and render a separate attached message box.
    #[default]
    Attached,
    /// Show no on-field icon; the detached message box renders its own glyph.
    Detached,
    /// Show a focusable status button and tooltip when there is a message.
    Tooltip,
}

/// Settings for a bordered input's status affordance.
#[derive(Clone, Default, PartialEq)]
pub struct UseInputStatusIconOptions<'a> {
    /// Status severity and optional message; `None` means no status. The field's
    /// `message_id` is for its inline message box, not the hook's tooltip.
    pub status: Option<&'a FieldStatusInput>,
    /// Presentation relative to the input; defaults to attached.
    pub status_variant: InputStatusVariant,
    /// Suppress the affordance when InputGroup owns the status; defaults to false.
    pub is_in_group: bool,
    /// Status glyph size; defaults to medium.
    pub size: IconSize,
}

/// The on-field status affordance and its optional description reference.
pub struct UseInputStatusIcon {
    /// Render inside the bordered input, as a sibling of the native control.
    pub status_icon: Option<Element>,
    /// Merge into the control's `aria-describedby` only when rendering
    /// `status_icon`. The returned tooltip remains in the DOM even when closed.
    pub described_by: Option<String>,
}

/// Build the status affordance for a bordered input, not a field-level message.
/// Render a separate message box for attached and detached statuses; an icon
/// alone does not communicate the validation message. Call once per control.
pub fn use_input_status_icon(options: UseInputStatusIconOptions<'_>) -> UseInputStatusIcon {
    let anchor = use_hook(|| {
        let id = NEXT_ANCHOR_ID.fetch_add(1, Ordering::Relaxed);
        format!("astryx-input-status-{id}")
    });
    let Some(status) = options
        .status
        .filter(|_| !options.is_in_group && options.status_variant != InputStatusVariant::Detached)
    else {
        return UseInputStatusIcon {
            status_icon: None,
            described_by: None,
        };
    };

    let severity = status.status_type;
    let tone = severity.as_str();
    let size = options.size;
    let glyph = rsx! { Icon { icon: tone, size, color: tone, class: "astryx-input-status-icon" } };
    if let Some(message) = status.message.as_ref().filter(|message| {
        options.status_variant == InputStatusVariant::Tooltip && !message.trim().is_empty()
    }) {
        UseInputStatusIcon {
            described_by: Some(format!("{anchor}-tooltip")),
            status_icon: Some(rsx! {
                StatusTooltip { anchor, severity, message: message.clone(), glyph }
            }),
        }
    } else {
        UseInputStatusIcon {
            status_icon: Some(glyph),
            described_by: None,
        }
    }
}

#[component]
fn StatusTooltip(
    anchor: String,
    severity: InputStatusType,
    message: String,
    glyph: Element,
) -> Element {
    let (key, fallback) = match severity {
        InputStatusType::Error => ("@astryx.input.statusButton.error", "Error details"),
        InputStatusType::Warning => ("@astryx.input.statusButton.warning", "Warning details"),
        InputStatusType::Success => ("@astryx.input.statusButton.success", "Success details"),
    };
    let localized = use_message(key, fallback);
    let label = if localized.trim().is_empty() {
        fallback.to_owned()
    } else {
        localized
    };
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(use_reactive(&message, move |_| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("update");
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
    });

    let tip = tooltip_element(&anchor, Some(&message));
    let tooltip_id = format!("{anchor}-tooltip");
    let mount_id = anchor.clone();
    rsx! {
        button {
            id: anchor, r#type: "button", class: "astryx-info-tip astryx-input-status-button",
            // Override help-trigger spacing so the focus ring fits inside the bordered control.
            style: "padding:0;outline-offset:2px;pointer-events:auto;flex:none",
            "data-astryx-rendered-tooltip": "", "aria-label": label, "aria-describedby": tooltip_id,
            onmounted: move |_| {
                if let Some(previous) = *controller.peek() { let _ = previous.send("dispose"); }
                let eval = document::eval(&format!(
                    "{INPUT_STREAM_CONTROLLER}\n{ANNOUNCE_CONTROLLER}\n{TOOLTIP_CONTROLLER}\n{PRESS_FEEDBACK_CONTROLLER}\n{}",
                    include_str!("use_input_status_icon.js"),
                ));
                let _ = eval.send(&mount_id);
                controller.set(Some(eval));
            },
            {glyph}
        }
        {tip}
    }
}
