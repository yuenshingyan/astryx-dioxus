use dioxus::prelude::*;

use crate::button::{ButtonSize, ButtonVariant};
use crate::hover_card::{HoverCardFocusTrigger, HoverCardOptions, use_hover_card};
use crate::i18n::use_message;
use crate::icon_button::IconButton;
use crate::visually_hidden::VisuallyHidden;

#[cfg(target_arch = "wasm32")]
use super::copy_timestamp::use_copy_feedback;

pub(super) type TooltipRow = (Option<String>, String, String, bool);

#[component]
pub(super) fn TimestampHoverCard(
    trigger_id: String,
    label: String,
    rows: Vec<TooltipRow>,
    open_card_id: Signal<Option<String>>,
) -> Element {
    let mut open_card_id = open_card_id;
    let mut card = use_hover_card(HoverCardOptions {
        label: Some(label),
        focus_trigger: HoverCardFocusTrigger::Always,
        ..HoverCardOptions::default()
    });
    card.trigger_id = trigger_id;
    let controls = card.is_open.then(|| card.id.clone());
    use_effect(use_reactive(&controls, move |controls| {
        open_card_id.set(controls);
    }));
    use_drop(move || {
        if let Ok(mut controls) = open_card_id.try_write() {
            *controls = None;
        }
    });
    card.render_hover_card(rsx! { TimestampDetails { rows } })
}

#[component]
fn TimestampDetails(rows: Vec<TooltipRow>) -> Element {
    let has_labels = rows.iter().any(|row| row.0.is_some());
    let has_actions = rows.iter().any(|row| row.3);
    rsx! {
        dl { class: "astryx-timestamp-details",
            "data-labels": has_labels.then_some("true"),
            "data-actions": has_actions.then_some("true"),
            for (label, zone, value, is_copyable) in rows {
                div { class: "astryx-timestamp-details__row",
                    dt { class: "astryx-timestamp-details__label",
                        if let Some(ref label) = label { "{label}" } else { VisuallyHidden { "{zone}" } }
                    }
                    dd { class: "astryx-timestamp-details__value",
                        span { "{value}" }
                        if has_actions {
                            span { class: "astryx-timestamp-details__action",
                                if is_copyable { TimestampCopyButton { value } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum CopyFeedback {
    #[default]
    Idle,
    #[cfg(target_arch = "wasm32")]
    Copied,
    #[cfg(target_arch = "wasm32")]
    Failed,
}

#[component]
fn TimestampCopyButton(value: String) -> Element {
    #[cfg(target_arch = "wasm32")]
    let (state, onclick) = use_copy_feedback(value.clone());
    #[cfg(not(target_arch = "wasm32"))]
    let (state, onclick) = (CopyFeedback::Idle, EventHandler::<MouseEvent>::default());
    let copy = use_message("@astryx.timestamp.copy", "Copy");
    let copy_value = use_message("@astryx.timestamp.copyValue", "Copy {value}");
    #[cfg(target_arch = "wasm32")]
    let copied = use_message("@astryx.timestamp.copied", "Copied");
    #[cfg(target_arch = "wasm32")]
    let failed = use_message("@astryx.timestamp.copyFailed", "Could not copy");
    let (label, tooltip, announcement, icon) = match state {
        CopyFeedback::Idle => (
            copy_value.replace("{value}", &value),
            copy,
            String::new(),
            rsx! {
                rect { x: "5", y: "5", width: "8", height: "9", rx: "1" }
                path { d: "M10 3V2H2v9h1" }
            },
        ),
        #[cfg(target_arch = "wasm32")]
        CopyFeedback::Copied => (
            copied.clone(),
            copied.clone(),
            copied,
            rsx! { path { d: "M3 8l3 3 7-7" } },
        ),
        #[cfg(target_arch = "wasm32")]
        CopyFeedback::Failed => (
            failed.clone(),
            failed.clone(),
            failed,
            rsx! { path { d: "M4 4l8 8m0-8-8 8" } },
        ),
    };
    rsx! {
        IconButton { variant: ButtonVariant::Ghost, size: ButtonSize::Small, label, tooltip, onclick,
            icon: rsx! {
                svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "aria-hidden": "true",
                    {icon}
                }
            },
        }
        VisuallyHidden { aria_live: "polite", "{announcement}" }
    }
}
