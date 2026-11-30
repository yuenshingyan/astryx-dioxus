use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, IndicatorSize, InputStatusType, RadioList, RadioListItem,
    RadioListOrientation, Text, TextColor, TextType,
};

#[component]
pub(super) fn RadioListExamples() -> Element {
    let mut size = use_signal(|| "Medium".to_owned());
    rsx! {
        section { id: "radio-list-examples",
            h2 { "RadioList" }
            RadioListShowcase {}
            RadioListHorizontalLayout {}
            RadioListPricingTier {}
            RadioListWithDescriptions {}
            RadioListWithValidation {}
            RadioListDisabledReason {}
            form {
                RadioList { label: "Size", id: "size-radio-group", orientation: RadioListOrientation::Horizontal,
                    value: size(), on_change: move |value| size.set(value), html_name: "radio-preview-size",
                    RadioListItem { value: "Small", label: "Small", is_disabled: true }
                    RadioListItem { value: "Medium", label: "Medium" }
                    RadioListItem { value: "Large", label: rsx! { strong { "Large" } }, description: Some("Extra room".into()) }
                }
                button { r#type: "reset", "Reset native form" }
            }
            RadioListItemBasic {}
            RadioListItemShowcase {}
            RadioListItemInteractions {}
        }
    }
}

#[component]
fn RadioListShowcase() -> Element {
    let mut selected = use_signal(String::new);
    rsx! {
        RadioList { label: "Notification preference", id: "notification-radio-group",
            value: selected(), on_change: move |next| selected.set(next),
            RadioListItem { label: "Email", value: "email" }
            RadioListItem { label: "SMS", value: "sms" }
            RadioListItem { label: "Push notification", value: "push" }
        }
    }
}

#[component]
fn RadioListHorizontalLayout() -> Element {
    let mut selected = use_signal(|| "md".to_owned());
    rsx! {
        section { id: "radio-list-horizontal-layout",
            h3 { "RadioList — Horizontal Layout" }
            RadioList { label: "Size", orientation: RadioListOrientation::Horizontal,
                value: selected(), on_change: move |next| selected.set(next),
                RadioListItem { label: "Small", value: "sm" }
                RadioListItem { label: "Medium", value: "md" }
                RadioListItem { label: "Large", value: "lg" }
            }
        }
    }
}

#[component]
fn RadioListPricingTier() -> Element {
    let mut selected = use_signal(String::new);
    rsx! {
        section { id: "radio-list-pricing-tier",
            h3 { "RadioList — Pricing Tier" }
            RadioList { label: "Plan", value: selected(), on_change: move |next| selected.set(next),
                for (label, value, price) in [("Free", "free", "$0/mo"), ("Pro", "pro", "$9/mo"), ("Enterprise", "enterprise", "Custom")] {
                    RadioListItem { key: "{value}", label, value: value.to_owned(),
                        end_content: rsx! { Text { text_type: TextType::BODY, color: TextColor::SECONDARY, "{price}" } },
                    }
                }
            }
        }
    }
}

#[component]
fn RadioListWithDescriptions() -> Element {
    let mut selected = use_signal(String::new);
    rsx! {
        section { id: "radio-list-with-descriptions",
            h3 { "RadioList — With Descriptions" }
            RadioList { label: "Notification preference", description: "Choose how you would like to be notified",
                value: selected(), on_change: move |next| selected.set(next),
                RadioListItem { label: "Email", value: "email", description: Some("Receive notifications via email".into()) }
                RadioListItem { label: "SMS", value: "sms", description: Some("Standard messaging rates apply".into()) }
                RadioListItem { label: "Push notification", value: "push", description: Some("Instant alerts on your device".into()) }
            }
        }
    }
}

#[component]
fn RadioListWithValidation() -> Element {
    let mut selected = use_signal(String::new);
    let status = selected.read().is_empty().then(|| FieldStatusInput {
        status_type: InputStatusType::Error,
        message: Some("Please select a notification method".into()),
        message_id: None,
    });
    rsx! {
        section { id: "radio-list-with-validation",
            h3 { "RadioList — With Validation" }
            RadioList { label: "Notification preference", is_required: true, status,
                value: selected(), on_change: move |next| selected.set(next),
                RadioListItem { label: "Email", value: "email" }
                RadioListItem { label: "SMS", value: "sms" }
                RadioListItem { label: "Push notification", value: "push" }
            }
        }
    }
}

#[component]
fn RadioListDisabledReason() -> Element {
    let mut is_disabled = use_signal(|| true);
    let mut selected = use_signal(|| "team".to_owned());
    rsx! {
        section { id: "radio-list-disabled-reason",
            h3 { "RadioList — Disabled Reason" }
            button { id: "radio-list-toggle-reason", onclick: move |_| is_disabled.toggle(), "Toggle plan availability" }
            form {
                RadioList { label: "Workspace plan", html_name: "workspace-plan", is_disabled: is_disabled(),
                    disabled_message: "Only workspace owners can change this plan.",
                    value: selected(), on_change: move |next| selected.set(next),
                    RadioListItem { label: "Team", value: "team" }
                    RadioListItem { label: "Business", value: "business", description: Some("For larger teams".into()) }
                    RadioListItem { label: "Enterprise", value: "enterprise", is_disabled: true }
                }
            }
        }
    }
}

#[component]
fn RadioListItemBasic() -> Element {
    rsx! { ShippingMethod { id: "radio-list-item-basic", title: "RadioListItem — Basic" } }
}

#[component]
fn RadioListItemShowcase() -> Element {
    rsx! { ShippingMethod { id: "radio-list-item-showcase", title: "RadioListItem", show_disabled: true } }
}

#[component]
fn ShippingMethod(
    id: &'static str,
    title: &'static str,
    #[props(default)] show_disabled: bool,
) -> Element {
    let mut selected = use_signal(|| "standard".to_owned());
    rsx! {
        section { id,
            h3 { "{title}" }
            RadioList { label: "Shipping method", value: selected(), on_change: move |value| selected.set(value),
                RadioListItem { label: "Standard", value: "standard", description: Some("5–7 business days".into()) }
                RadioListItem { label: "Express", value: "express", description: Some("2–3 business days".into()) }
                RadioListItem { label: "Overnight", value: "overnight", description: Some("Next business day".into()) }
                if show_disabled {
                    RadioListItem { label: "Same day", value: "sameday", description: Some("Not available in your area".into()), is_disabled: true }
                }
            }
        }
    }
}

#[component]
fn RadioListItemInteractions() -> Element {
    let mut value = use_signal(|| "standard".to_owned());
    let mut is_disabled = use_signal(|| false);
    let mut clicks = use_signal(|| 0u32);
    let mut changes = use_signal(|| 0u32);
    let mut nested = use_signal(|| 0u32);
    rsx! {
        section { id: "radio-list-item-interactions",
            h3 { "RadioListItem interaction coverage" }
            button { id: "radio-list-item-disable", onclick: move |_| is_disabled.toggle(), "Toggle group availability" }
            RadioList { label: "Delivery options", value: value(), size: IndicatorSize::Small, is_disabled: is_disabled(),
                on_change: move |next| { changes += 1; value.set(next); },
                RadioListItem { value: "standard", label: "Standard" }
                RadioListItem { id: "radio-list-item-rich", value: "express", "aria-label": "Express delivery",
                    label: rsx! { strong { "Express" } },
                    start_content: rsx! { span { id: "radio-list-item-leading", "aria-hidden": "true", "★" } },
                    end_content: rsx! { span { id: "radio-list-item-trailing", "$9" } },
                    description: Some(rsx! {
                        span { id: "radio-list-item-description-text", "Two days" }
                        " "
                        a { href: "#radio-list-item-interactions", onclick: move |event| { event.prevent_default(); nested += 1; }, "See details" }
                        " "
                        button { r#type: "button", onclick: move |_| nested += 1, "Delivery terms" }
                    }.into()),
                    onclick: move |_| clicks += 1,
                }
                RadioListItem { value: "pickup", "aria-label": "Pick up in store",
                    label: rsx! { span { "aria-hidden": "true", "↗" } },
                }
                RadioListItem { id: "radio-list-item-disabled", value: "unavailable", label: "Unavailable", is_disabled: true,
                    onclick: move |_| clicks += 1,
                }
            }
            output { id: "radio-list-item-counts", "{value}:{clicks}:{changes}:{nested}" }
        }
    }
}
