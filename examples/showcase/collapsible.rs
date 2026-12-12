// Copyright (c) Meta Platforms, Inc. and affiliates.
// Catalog examples adapted from Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, Collapsible, CollapsibleBehavior,
    CollapsibleChevronPosition, CollapsibleConfig, CollapsibleGroup, CollapsibleGroupValue,
    Divider, HStack, Link, Section, SizeValue, SpacingStep, Stack, StackCrossAlignment, Text,
    TextColor, TextType, TextWeight, UseCollapsibleOptions, use_collapsible,
};

#[component]
pub(super) fn CollapsibleExamples() -> Element {
    let mut is_open = use_signal(|| true);
    let mut standalone_change = use_signal(|| None::<bool>);
    let mut group_change = use_signal(|| None::<CollapsibleGroupValue>);
    let mut multiple_group_change = use_signal(|| None::<CollapsibleGroupValue>);
    let mut grouped_standalone_change = use_signal(|| false);
    let mut has_divided_mount = use_signal(|| false);
    let mut has_plain_mount = use_signal(|| false);
    rsx! {
        section { id: "collapsible-examples",
            h2 { "Collapsible" }
            CollapsibleShowcase {}
            h3 { "Collapsible — Controlled" }
            CollapsibleControlledAccordion {}
            h3 { "Collapsible — FAQ" }
            CollapsibleDividedAccordion {}
            h3 { "Collapsible — Multiple Mode" }
            CollapsibleMultipleAccordion {}
            h3 { "Collapsible — Single Mode" }
            CollapsibleSingleAccordion {}
            h3 { "Collapsible — With Dividers" }
            CollapsibleWithoutCard {}

            h3 { "Standalone disclosure states" }
            div { style: "max-width:480px;display:grid;gap:var(--spacing-3)",
                Collapsible { id: "deployment-disclosure", trigger: rsx! { "Deployment details" },
                    on_open_change: move |next| standalone_change.set(Some(next)),
                    p { "Build 4,182 shipped to production from main." }
                    input { "aria-label": "Deployment note" }
                }
                Divider {}
                Collapsible { id: "environment-disclosure", trigger: rsx! { "Environment variables" }, default_is_open: false,
                    p { "12 variables configured across production and preview." }
                }
                Divider {}
                Collapsible { id: "rollback-disclosure", trigger: rsx! { "Rollback" }, is_disabled: true,
                    p { "Previous build 4,181 expires in 19h." }
                }
                output { id: "standalone-disclosure-change", hidden: true,
                    if let Some(next) = standalone_change() { "{next}" }
                }
            }
            h3 { "Single accordion" }
            CollapsibleGroup { id: "single-accordion", has_dividers: true,
                style: "--fixture-group: divided", "data-testid": "divided-accordion",
                onmounted: move |_| has_divided_mount.set(true),
                default_value: CollapsibleGroupValue::Single(Some("general".into())),
                on_change: move |next| group_change.set(Some(next)),
                Collapsible { id: "accordion-general", value: "general", trigger: rsx! { "General" },
                    default_is_open: false,
                    p { "Manage general settings." }
                }
                Collapsible { id: "accordion-privacy", value: "privacy", trigger: rsx! { "Privacy" },
                    is_open: true, on_open_change: move |_| grouped_standalone_change.set(true),
                    p { "Manage profile visibility." }
                }
                Collapsible { value: "notifications", trigger: rsx! { "Notifications" }, p { "Choose notification preferences." } }
            }
            output { id: "group-disclosure-change", hidden: true,
                {match group_change() {
                    Some(CollapsibleGroupValue::Single(Some(next))) => rsx! { "{next}" },
                    Some(CollapsibleGroupValue::Single(None)) => rsx! { "cleared" },
                    _ => rsx! {},
                }}
            }
            output { id: "grouped-standalone-disclosure-change", hidden: true, "{grouped_standalone_change}" }
            h3 { "Multiple accordion" }
            div { id: "multiple-accordion",
                CollapsibleGroup { default_value: CollapsibleGroupValue::Multiple(vec!["features".into(), "integrations".into()]),
                    style: "--fixture-group: plain", "data-testid": "plain-accordion",
                    onmounted: move |_| has_plain_mount.set(true),
                    on_change: move |next| multiple_group_change.set(Some(next)),
                    Collapsible { value: "features", trigger: rsx! { "Features" }, p { "Explore included features." } }
                    Collapsible { value: "pricing", trigger: rsx! { "Pricing" }, p { "Compare plans." } }
                    Collapsible { value: "integrations", trigger: rsx! { "Integrations" }, p { "Connect other tools." } }
                }
            }
            output { id: "multiple-group-change", hidden: true,
                if let Some(CollapsibleGroupValue::Multiple(next)) = multiple_group_change() {
                    {next.join(",")}
                }
            }
            output { id: "group-wrapper-mounts", hidden: true, "{has_divided_mount},{has_plain_mount}" }
            h3 { "Controlled leading chevron" }
            div { dir: "rtl",
                Collapsible { id: "controlled-disclosure", trigger: rsx! { "פרטי פריסה" },
                    chevron_position: CollapsibleChevronPosition::Start,
                    is_open: is_open(), on_open_change: move |next| is_open.set(next),
                    input { "aria-label": "Deployment reference" }
                    button { onclick: move |_| is_open.set(false), "Close details" }
                }
            }
            h3 { "useCollapsible — Custom Disclosure" }
            CollapsibleHookUsage {}
        }
    }
}

#[component]
fn CollapsibleHookUsage() -> Element {
    let details_id = use_hook(|| format!("astryx-release-checklist-{}", current_scope_id().0));
    let disclosure = use_collapsible(UseCollapsibleOptions {
        is_collapsible: CollapsibleBehavior::Config(CollapsibleConfig::Uncontrolled {
            default_is_open: true,
            on_open_change: None,
        }),
        value: Some("release-notes".into()),
    });
    rsx! {
        Card { id: "collapsible-catalog-hook", width: SizeValue::from(360), padding: SpacingStep::Four,
            Stack { gap: SpacingStep::Three,
                Text { text_type: TextType::BODY, weight: TextWeight::Bold, "Release checklist" }
                if disclosure.is_enabled {
                    Button {
                        label: if disclosure.is_open { "Hide details" } else { "Show details" },
                        variant: ButtonVariant::Secondary,
                        "aria-controls": details_id.clone(),
                        "aria-expanded": disclosure.is_open.to_string(),
                        onclick: move |_| disclosure.toggle.call(()),
                    }
                }
                if disclosure.is_open {
                    div { id: details_id, role: "region", "aria-label": "Release checklist details",
                        Text { text_type: TextType::BODY, color: TextColor::SECONDARY,
                            "Review docs, run visual checks, and confirm keyboard behavior before shipping the component update."
                        }
                    }
                }
            }
        }
    }
}

fn row_label(label: &'static str) -> Element {
    rsx! { Text { text_type: TextType::BODY, weight: TextWeight::Semibold, "{label}" } }
}

#[component]
fn CollapsibleShowcase() -> Element {
    rsx! {
        Card { id: "collapsible-catalog-showcase", width: SizeValue::from(420), max_width: SizeValue::from("100%"),
            CollapsibleGroup { default_value: CollapsibleGroupValue::Single(Some("notifications".into())),
                Stack { gap: SpacingStep::Four,
                    Collapsible { value: "general", trigger: row_label("General"),
                        Text { color: TextColor::SECONDARY,
                            "Display name, language, and time zone. Time zone drives every date shown in the product, including scheduled reports."
                        }
                    }
                    Collapsible { value: "notifications", trigger: row_label("Notifications"),
                        Stack { gap: SpacingStep::Two,
                            Text { color: TextColor::SECONDARY,
                                "Choose which email and push notifications you receive. Mentions and direct messages are always delivered — everything else can be turned off or batched into a daily digest."
                            }
                            Text { color: TextColor::SECONDARY,
                                "Quiet hours pause push notifications overnight in your local time zone without affecting email."
                            }
                        }
                    }
                    Collapsible { value: "privacy", trigger: row_label("Privacy"),
                        Text { color: TextColor::SECONDARY,
                            "Control who can see your profile and activity, and whether your workspace appears in search for people outside your organization."
                        }
                    }
                }
            }
        }
    }
}

const STEPS: [(&str, &str, &str); 3] = [
    (
        "profile",
        "Profile",
        "Name, email, and photo. Changes save as you type; the email address needs confirmation from the new inbox before it takes effect.",
    ),
    (
        "security",
        "Security",
        "Two-factor authentication, active sessions, and recent login history. Signing out of a session revokes its token immediately.",
    ),
    (
        "billing",
        "Billing",
        "Invoices, payment method, and plan. Invoices stay downloadable for seven years, including after a downgrade.",
    ),
];

#[component]
fn CollapsibleControlledAccordion() -> Element {
    let mut step = use_signal(|| 0_usize);
    let index = step();
    let count = STEPS.len();
    let current = index + 1;
    rsx! {
        Stack { id: "collapsible-catalog-controlled", gap: SpacingStep::Three, max_width: SizeValue::from(440),
            HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                Button { label: "Previous", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                    is_disabled: index == 0, onclick: move |_| step.set(index.saturating_sub(1)),
                }
                Button { label: "Next", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                    is_disabled: current == count, onclick: move |_| step.set(current.min(count - 1)),
                }
                Text { text_type: TextType::SUPPORTING, "Step {current} of {count}" }
            }
            CollapsibleGroup {
                value: CollapsibleGroupValue::Single(Some(STEPS[index].0.into())),
                on_change: move |selection| {
                    // Navigation always has a current step; don't accept a request to close it.
                    if let CollapsibleGroupValue::Single(Some(value)) = selection
                        && let Some(index) = STEPS.iter().position(|(id, _, _)| *id == value.as_str())
                    {
                        step.set(index);
                    }
                },
                Stack { gap: SpacingStep::Two,
                    for (id, label, body) in STEPS {
                        Card { key: "{id}",
                            Collapsible { value: id, trigger: rsx! { "{label}" },
                                Text { color: TextColor::SECONDARY, "{body}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CollapsibleDividedAccordion() -> Element {
    rsx! {
        Stack { id: "collapsible-catalog-faq", gap: SpacingStep::Three, max_width: SizeValue::from(560),
            Text { text_type: TextType::LABEL, "Billing and plans" }
            CollapsibleGroup { has_dividers: true, default_value: CollapsibleGroupValue::Single(Some("proration".into())),
                Collapsible { value: "proration", trigger: row_label("How is my bill prorated when I change plans mid-cycle?"),
                    Stack { gap: SpacingStep::Two,
                        Text { color: TextColor::SECONDARY,
                            "Upgrades take effect immediately and we charge the difference for the days remaining in the cycle. Downgrades take effect at the next renewal, so you keep the higher tier until the period you already paid for runs out."
                        }
                        Text { color: TextColor::SECONDARY,
                            "Seat changes work the same way: added seats are prorated to the day, removed seats free up at renewal."
                        }
                    }
                }
                Collapsible { value: "username", trigger: row_label("Can I change my username?"),
                    Text { color: TextColor::SECONDARY,
                        "Once every 30 days, from your profile settings. Old links keep working — we redirect them for a year."
                    }
                }
                Collapsible { value: "cancel", trigger: row_label("What happens to my data if I cancel?"),
                    Stack { gap: SpacingStep::Two,
                        Text { color: TextColor::SECONDARY,
                            "Your workspace goes read-only at the end of the billing period. Nothing is deleted for 30 days, so reactivating inside that window restores everything exactly as it was."
                        }
                        Text { color: TextColor::SECONDARY,
                            "After 30 days the workspace and its backups are permanently removed. Export first if you want a copy — an export covers documents, comments, and version history."
                        }
                        Link { href: "#export", is_standalone: true, has_underline: true, "How to export your workspace" }
                    }
                }
                Collapsible { value: "discounts", trigger: row_label("Do you offer discounts for non-profits or education?"),
                    Text { color: TextColor::SECONDARY,
                        "Yes — 50% off any paid plan for registered non-profits and accredited schools. Email your documentation and we usually apply it within two business days."
                    }
                }
            }
        }
    }
}

#[component]
fn CollapsibleMultipleAccordion() -> Element {
    rsx! {
        CollapsibleGroup { default_value: CollapsibleGroupValue::Multiple(vec!["features".into(), "pricing".into()]),
            Stack { id: "collapsible-catalog-multiple", gap: SpacingStep::Two, max_width: SizeValue::from(440),
                Card {
                    Collapsible { value: "features", trigger: rsx! { "Features" },
                        Text { color: TextColor::SECONDARY,
                            "Real-time collaboration, full version history, and granular permissions. Every plan includes unlimited documents and unlimited guests — seats are counted for editors only."
                        }
                    }
                }
                Card {
                    Collapsible { value: "pricing", trigger: rsx! { "Pricing" },
                        Stack { gap: SpacingStep::Two,
                            Text { color: TextColor::SECONDARY,
                                "Free for up to 5 editors. Pro is $12 per editor per month billed annually, or $15 month to month."
                            }
                            Text { text_type: TextType::SUPPORTING,
                                "Non-profit and education pricing is 50% off any paid plan."
                            }
                        }
                    }
                }
                Card {
                    Collapsible { value: "integrations", trigger: rsx! { "Integrations" },
                        Text { color: TextColor::SECONDARY,
                            "Slack, GitHub, Jira, Figma, and 40 more through pre-built connectors, plus a REST API and outbound webhooks for anything not on the list."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CollapsibleSingleAccordion() -> Element {
    rsx! {
        CollapsibleGroup { default_value: CollapsibleGroupValue::Single(Some("general".into())),
            Stack { id: "collapsible-catalog-single", gap: SpacingStep::Two, max_width: SizeValue::from(440),
                Section {
                    Collapsible { value: "general", trigger: rsx! { "General" },
                        Text { color: TextColor::SECONDARY,
                            "Language, time zone, and date format. Time zone drives every timestamp in the product, including exports and scheduled reports."
                        }
                    }
                }
                Section {
                    Collapsible { value: "privacy", trigger: rsx! { "Privacy" },
                        Text { color: TextColor::SECONDARY,
                            "Control who can see your profile and activity. Turning off discovery also removes you from @-mention autocomplete for people outside your workspace."
                        }
                    }
                }
                Section {
                    Collapsible { value: "notifications", trigger: rsx! { "Notifications" },
                        Text { color: TextColor::SECONDARY,
                            "Choose what you are notified about and how it reaches you. Mentions always come through; everything else can be batched into a daily digest."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CollapsibleWithoutCard() -> Element {
    rsx! {
        Stack { id: "collapsible-catalog-with-dividers", gap: SpacingStep::Three, max_width: SizeValue::from(480),
            Collapsible { value: "deployment", trigger: row_label("Deployment details"),
                Stack { gap: SpacingStep::One,
                    Text { color: TextColor::SECONDARY,
                        "Build 4,182 shipped to production from "
                        code { "main" }
                        ". 847 modules compiled with no warnings, and the bundle came in at 142 KB gzipped — 3 KB under the budget."
                    }
                    Text { text_type: TextType::SUPPORTING, "Deployed by Sarah Chen · April 18, 3:42 PM · 2m 14s" }
                }
            }
            Divider {}
            Collapsible { value: "environment", trigger: row_label("Environment variables"),
                Stack { gap: SpacingStep::One,
                    Text { color: TextColor::SECONDARY,
                        "12 variables configured across production and preview. Secrets are encrypted at rest with AES-256 and are never printed in build logs."
                    }
                    Text { text_type: TextType::SUPPORTING, "Last updated March 30 by the deploy bot" }
                }
            }
            Divider {}
            Collapsible { value: "rollback", trigger: row_label("Rollback"),
                Stack { gap: SpacingStep::One,
                    Text { color: TextColor::SECONDARY,
                        "The previous build stays warm for 24 hours, so a rollback swaps traffic back in a few seconds without a rebuild. After that window a rollback redeploys from source and takes about two minutes."
                    }
                    Text { text_type: TextType::SUPPORTING, "Previous build 4,181 · expires in 19h" }
                }
            }
        }
    }
}
