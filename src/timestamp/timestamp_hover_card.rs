use dioxus::prelude::*;

use crate::button::{ButtonSize, ButtonVariant};
use crate::i18n::use_message;
use crate::icon_button::IconButton;
use crate::visually_hidden::VisuallyHidden;

pub(super) type TooltipRow = (Option<String>, String, String, bool);

#[component]
pub(super) fn TimestampDetails(rows: Vec<TooltipRow>) -> Element {
    let has_labels = rows.iter().any(|row| row.0.is_some());
    let has_actions = rows.iter().any(|row| row.3);
    rsx! {
        dl { class: "astryx-timestamp-details",
            "data-labels": has_labels.then_some("true"),
            "data-actions": has_actions.then_some("true"),
            for (label, zone, value, is_copyable) in rows {
                div { class: "astryx-timestamp-details__row",
                    dt { class: "astryx-timestamp-details__label", "data-visible": label.is_some().then_some("true"),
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
enum CopyFeedback {
    #[default]
    Idle,
    Copied,
    Failed,
}

#[component]
fn TimestampCopyButton(value: String) -> Element {
    let mut feedback = use_signal(CopyFeedback::default);
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut revision = use_signal(|| 0_u32);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let copy = use_message("@astryx.timestamp.copy", "Copy");
    let copy_value = use_message("@astryx.timestamp.copyValue", "Copy {value}");
    let copied = use_message("@astryx.timestamp.copied", "Copied");
    let failed = use_message("@astryx.timestamp.copyFailed", "Could not copy");
    let state = feedback();
    let (label, tooltip, announcement) = match state {
        CopyFeedback::Idle => (copy_value.replace("{value}", &value), copy, String::new()),
        CopyFeedback::Copied => (copied.clone(), copied.clone(), copied),
        CopyFeedback::Failed => (failed.clone(), failed.clone(), failed),
    };
    rsx! {
        IconButton { variant: ButtonVariant::Ghost, size: ButtonSize::Small, label, tooltip,
            icon: rsx! {
                svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "aria-hidden": "true",
                    match state {
                        CopyFeedback::Idle => rsx! { rect { x: "5", y: "5", width: "8", height: "9", rx: "1" } path { d: "M10 3V2H2v9h1" } },
                        CopyFeedback::Copied => rsx! { path { d: "M3 8l3 3 7-7" } },
                        CopyFeedback::Failed => rsx! { path { d: "M4 4l8 8m0-8-8 8" } },
                    }
                }
            },
            onclick: move |_| {
                if let Some(eval) = *controller.peek() {
                    let _ = eval.send(());
                }
                let request = revision.peek().wrapping_add(1);
                revision.set(request);
                let mut eval = document::eval(include_str!("copy_timestamp.js"));
                let _ = eval.send(value.clone());
                controller.set(Some(eval));
                spawn(async move {
                    if let Ok(success) = eval.recv::<bool>().await && *revision.peek() == request {
                        feedback.set(if success { CopyFeedback::Copied } else { CopyFeedback::Failed });
                    }
                    let _ = eval.join::<()>().await;
                    if *revision.peek() == request {
                        controller.set(None);
                        feedback.set(CopyFeedback::Idle);
                    }
                });
            }
        }
        VisuallyHidden { aria_live: "polite", "{announcement}" }
    }
}
