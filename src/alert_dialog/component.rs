use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::{Button, ButtonVariant, Dialog, DialogPurpose, Heading, HeadingLevel, SizeValue};

use super::use_alert_motion::use_alert_motion;

/// A confirmation dialog that initially focuses its least destructive action.
#[component]
pub fn AlertDialog(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    title: String,
    description: String,
    action_label: String,
    /// Performs the action without implicitly dismissing the dialog.
    on_action: EventHandler<()>,
    #[props(default = "Cancel".to_owned())] cancel_label: String,
    #[props(default = ButtonVariant::Destructive)] action_variant: ButtonVariant,
    #[props(default)] is_action_loading: bool,
    #[props(default)] is_inline: bool,
    #[props(default)] width: Option<SizeValue>,
) -> Element {
    let id = use_hook(|| format!("astryx-alert-dialog-{}", current_scope_id().0));
    let title_id = format!("{id}-title");
    let description_id = format!("{id}-description");
    let motion = use_alert_motion(id.clone(), is_open, is_inline);
    let cycle = motion.cycle.to_string();
    let cancel = move |_: MouseEvent| {
        if is_open {
            on_open_change.call(false);
        }
    };
    let confirm = move |_: MouseEvent| {
        if is_open {
            on_action.call(());
        }
    };
    let actions = if motion.is_stacked {
        [true, false]
    } else {
        [false, true]
    };
    // Keep the visible title authoritative even in Dialog's fallback label.
    rsx! {
        Dialog { class: "astryx-alert-dialog", is_open: motion.is_presented,
            on_open_change: move |next| { if is_open { on_open_change.call(next); } },
            is_inline, width: width.or_else(|| Some(SizeValue::from("var(--_alert-default-width, 400px)"))),
            purpose: DialogPurpose::Form, role: if is_inline { "group" } else { "alertdialog" },
            label: title.clone(), labelled_by: title_id.clone(), "aria-describedby": description_id.clone(),
            "data-alert-open": is_open.to_string(), "data-alert-cycle": cycle,
            div { id, class: "astryx-alert-dialog__content", onmounted: motion.mount,
                div { class: "astryx-alert-dialog__body",
                    Heading { level: HeadingLevel::Two, id: title_id, "{title}" }
                    p { class: "astryx-alert-dialog__description", id: description_id, "{description}" }
                }
                div { class: "astryx-alert-dialog__actions",
                    for is_confirm in actions {
                        Button {
                            key: "{is_confirm}",
                            class: if is_confirm { "astryx-alert-dialog__confirm" } else { "" },
                            label: if is_confirm { action_label.clone() } else { cancel_label.clone() },
                            variant: if is_confirm { action_variant } else { ButtonVariant::Ghost },
                            is_loading: is_confirm && is_action_loading,
                            "data-autofocus": (!is_confirm && !is_inline).then_some("true"),
                            onclick: move |event| { if is_confirm { confirm(event); } else { cancel(event); } },
                        }
                    }
                }
            }
        }
    }
}
