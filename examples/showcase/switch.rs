use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    Card, Center, FieldStatusInput, IndicatorSize, InputStatusType, SizeValue, SpacingStep, Switch,
    SwitchLabelPosition, SwitchLabelSpacing, VStack,
};

use crate::demo_async::{Settlement, wait_for};

#[component]
pub(super) fn SwitchExamples() -> Element {
    let mut notifications = use_signal(|| true);
    let mut dark = use_signal(|| false);
    let mut is_loading = use_signal(|| false);
    let mut backup = use_signal(|| true);
    rsx! {
        section { id: "switch-examples",
            h2 { "Switch" }
            Switch { id: "notification-switch", label: "Enable notifications", value: notifications(), on_change: move |value| notifications.set(value) }
            div { dir: "rtl",
                Switch { id: "dark-mode-switch", label: "Dark mode", description: "Switch to a darker color scheme.",
                    value: dark(), on_change: move |value| dark.set(value), size: IndicatorSize::Small,
                    label_position: SwitchLabelPosition::Start, label_spacing: SwitchLabelSpacing::Spread,
                    width: Some("280px".into()),
                }
            }
            form { id: "switch-form",
                Switch { id: "premium-switch", label: "Premium feature", description: "Upgrade to enable this option",
                    disabled_message: "This setting requires a Premium plan.", value: true, is_disabled: true, html_name: "premium",
                }
                Switch { id: "managed-switch", label: "Managed preference", value: false }
                Switch { id: "backup-switch", label: "Automatic backup", value: backup(), is_loading: is_loading(),
                    on_change: move |value| backup.set(value),
                }
                button { id: "finish-switch-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            }
            h3 { "Switch — Disabled" }
            Switch { label: "Premium feature", description: "Upgrade to enable this option", value: false, is_disabled: true }
            SwitchSettingsPanel {}
            SwitchWithDescription {}
            SwitchWithStatus {}
            SwitchAsyncExample {}
            SwitchMotionExample {}
        }
    }
}

#[component]
fn SwitchAsyncExample() -> Element {
    let mut value = use_signal(|| false);
    let mut requested = use_signal(|| None::<bool>);
    let mut completion = use_signal(|| None::<Settlement<bool>>);
    let mut input = use_signal(|| None::<MountedEvent>);
    let mut has_focus = use_signal(|| false);
    rsx! {
        h3 { "Switch — Async change" }
        form { id: "switch-async-form", "data-switch-has-focus": has_focus().to_string(),
            div { style: "padding: 16px;", id: "switch-async-target",
                Switch { id: "async-switch", label: "Sync preferences", html_name: "sync", value: value(),
                    onmounted: move |event| input.set(Some(event)),
                    onfocus: move |_| has_focus.set(true), onblur: move |_| has_focus.set(false),
                    on_change: move |next| requested.set(Some(next)),
                    change_action: move |next| -> Pin<Box<dyn Future<Output = ()>>> {
                        let is_requested = *requested.peek() == Some(next);
                        Box::pin(async move {
                            // A local, manually settled result makes the pending state reproducible.
                            let (settle, result) = wait_for(None);
                            completion.set(Some(settle));
                            if result.await == Some(true) && is_requested {
                                value.set(next);
                            }
                            completion.set(None);
                        })
                    },
                }
            }
            button { id: "focus-async-switch", r#type: "button", onclick: move |_| {
                let event = (*input.peek()).clone();
                async move {
                    if let Some(event) = event { let _ = event.data().set_focus(true).await; }
                }
            }, "Focus sync preferences" }
            button { id: "accept-switch-action", r#type: "button", disabled: completion().is_none(),
                onclick: move |_| { if let Some(settle) = completion.peek().as_ref() { settle(true); } },
                "Save preference"
            }
            button { id: "decline-switch-action", r#type: "button", disabled: completion().is_none(),
                onclick: move |_| { if let Some(settle) = completion.peek().as_ref() { settle(false); } },
                "Keep previous preference"
            }
        }
    }
}

#[component]
fn SwitchSettingsPanel() -> Element {
    let mut notifications = use_signal(|| false);
    let mut dark_mode = use_signal(|| true);
    let mut auto_save = use_signal(|| false);
    rsx! {
        h3 { "Switch — Settings Panel" }
        Card { width: SizeValue::from("100%"), max_width: SizeValue::from(300),
            VStack { gap: SpacingStep::Four,
                Switch { label: "Enable notifications", value: notifications(), on_change: move |value| notifications.set(value),
                    label_position: SwitchLabelPosition::Start, label_spacing: SwitchLabelSpacing::Spread }
                Switch { label: "Dark mode", value: dark_mode(), on_change: move |value| dark_mode.set(value),
                    label_position: SwitchLabelPosition::Start, label_spacing: SwitchLabelSpacing::Spread }
                Switch { label: "Auto-save", value: auto_save(), on_change: move |value| auto_save.set(value),
                    label_position: SwitchLabelPosition::Start, label_spacing: SwitchLabelSpacing::Spread }
            }
        }
    }
}

#[component]
fn SwitchWithDescription() -> Element {
    let mut value = use_signal(|| false);
    rsx! {
        h3 { "Switch — With Description" }
        Switch { label: "Dark mode", description: "Switch to a darker color scheme.", value: value(),
            on_change: move |next| value.set(next) }
    }
}

#[component]
fn SwitchWithStatus() -> Element {
    let mut terms = use_signal(|| false);
    let mut sharing = use_signal(|| true);
    let mut two_factor = use_signal(|| true);
    rsx! {
        h3 { "Switch — With Status" }
        Center { width: SizeValue::from(400), max_width: SizeValue::from("100%"),
            VStack { gap: SpacingStep::Six, width: SizeValue::from("100%"), max_width: SizeValue::from(400),
                Switch { label: "Accept terms and conditions", value: terms(), on_change: move |value| terms.set(value), is_required: true,
                    status: switch_status(InputStatusType::Error, "You must accept the terms to continue") }
                Switch { label: "Share usage data", description: "Help us improve by sharing anonymous usage statistics",
                    value: sharing(), on_change: move |value| sharing.set(value),
                    status: switch_status(InputStatusType::Warning, "This data may be shared with partners") }
                Switch { label: "Two-factor authentication", value: two_factor(), on_change: move |value| two_factor.set(value),
                    status: switch_status(InputStatusType::Success, "Your account is now more secure") }
            }
        }
    }
}

#[component]
fn SwitchMotionExample() -> Element {
    let mut value = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    let mut is_mounted = use_signal(|| true);
    let mut should_accept = use_signal(|| true);
    let mut size = use_signal(|| IndicatorSize::Medium);
    rsx! {
        h3 { "Switch — Touch motion and caller ownership" }
        div { id: "switch-motion-example", style: "padding:24px;",
            if is_mounted() {
                Switch { id: "motion-switch", label: "Motion preference", value: value(),
                    size: size(), is_disabled: is_disabled(),
                    on_change: move |next| { if should_accept() { value.set(next); } },
                }
            }
            button { id: "switch-motion-value", onclick: move |_| value.toggle(), "Change caller value" }
            button { id: "switch-motion-accept", "aria-pressed": should_accept().to_string(),
                onclick: move |_| should_accept.toggle(), "Accept requested changes" }
            button { id: "switch-motion-size", onclick: move |_| {
                size.set(if size() == IndicatorSize::Small { IndicatorSize::Medium } else { IndicatorSize::Small });
            }, "Change density" }
            button { id: "switch-motion-disabled", onclick: move |_| is_disabled.toggle(), "Change availability" }
            button { id: "switch-motion-mount", onclick: move |_| is_mounted.toggle(), "Mount or remove switch" }
        }
    }
}

fn switch_status(status_type: InputStatusType, message: &str) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: Some(message.to_owned()),
        message_id: None,
    }
}
