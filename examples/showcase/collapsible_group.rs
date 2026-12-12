// Copyright (c) Meta Platforms, Inc. and affiliates.
// Adapted from the CollapsibleGroup templates at Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.

use dioxus::prelude::*;

use astryx_dioxus::{
    Card, Collapsible, CollapsibleChevronPosition, CollapsibleGroup, CollapsibleGroupDensity,
    CollapsibleGroupValue, SizeValue, SpacingStep, Stack, Text, TextColor, TextType, TextWeight,
};

const DENSITY_SECTIONS: [(&str, &str, &str); 3] = [
    (
        "a",
        "Region",
        "Where your data is stored and processed. Changing region migrates existing data and can take up to an hour.",
    ),
    (
        "b",
        "Retention",
        "How long deleted items stay recoverable before being purged.",
    ),
    (
        "c",
        "Audit log",
        "Who can read the log, and how far back it reaches.",
    ),
];

#[component]
pub(super) fn CollapsibleGroupExamples() -> Element {
    rsx! {
        section { id: "collapsible-group-examples",
            h2 { "CollapsibleGroup" }
            CollapsibleGroup {
                default_value: CollapsibleGroupValue::Single(Some("shipping".into())),
                Stack { id: "collapsible-group-cards", gap: SpacingStep::Two, width: SizeValue::from("100%"), max_width: SizeValue::from(420),
                    Card {
                        Collapsible { trigger: rsx! { "Shipping" }, value: "shipping",
                            Text { color: TextColor::SECONDARY,
                                "Standard delivery takes 3–5 business days and is free over $50. Express is next business day if you order before 2pm."
                            }
                        }
                    }
                    Card {
                        Collapsible { trigger: rsx! { "Returns" }, value: "returns",
                            Text { color: TextColor::SECONDARY,
                                "30 days from delivery, unused and in the original packaging. Return shipping is on us for anything that arrived damaged or was not what you ordered."
                            }
                        }
                    }
                    Card {
                        Collapsible { trigger: rsx! { "Payment" }, value: "payment",
                            Text { color: TextColor::SECONDARY,
                                "All major cards, PayPal, and bank transfer. Cards are charged when the order ships, not when it is placed."
                            }
                        }
                    }
                }
            }
            h3 { "CollapsibleGroup — Density" }
            Stack { id: "collapsible-group-densities", gap: SpacingStep::Five, max_width: SizeValue::from(420),
                DensityExample { density: CollapsibleGroupDensity::Compact, label: "compact" }
                DensityExample { label: "balanced — the default" }
                DensityExample { density: CollapsibleGroupDensity::Spacious, label: "spacious" }
            }
            ControlledGroupExample {}
        }
    }
}

#[component]
fn DensityExample(
    #[props(default)] density: Option<CollapsibleGroupDensity>,
    label: &'static str,
) -> Element {
    rsx! {
        Stack { gap: SpacingStep::One,
            Text { text_type: TextType::SUPPORTING, "{label}" }
            CollapsibleGroup {
                has_dividers: true,
                density,
                default_value: CollapsibleGroupValue::Single(Some("a".into())),
                for (value, label, body) in DENSITY_SECTIONS {
                    Collapsible {
                        key: "{value}",
                        value,
                        trigger: rsx! { Text { text_type: TextType::BODY, weight: TextWeight::Semibold, "{label}" } },
                        Text { text_type: TextType::BODY, color: TextColor::SECONDARY, "{body}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ControlledGroupExample() -> Element {
    let mut value = use_signal(CollapsibleGroupValue::default);
    let mut requested = use_signal(|| None::<CollapsibleGroupValue>);
    rsx! {
        div { id: "collapsible-group-controlled",
            h3 { "Controlled group" }
            CollapsibleGroup {
                value: value(),
                density: CollapsibleGroupDensity::Compact,
                on_change: move |next| requested.set(Some(next)),
                Collapsible {
                    trigger: rsx! { "Privacy" },
                    value: "privacy",
                    chevron_position: CollapsibleChevronPosition::Start,
                    Text { "Manage profile visibility." }
                }
            }
            button {
                r#type: "button",
                disabled: requested.read().is_none(),
                onclick: move |_| {
                    if let Some(next) = requested.take() {
                        value.set(next);
                    }
                },
                "Apply requested change"
            }
        }
    }
}
