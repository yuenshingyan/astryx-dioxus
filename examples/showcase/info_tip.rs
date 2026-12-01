use dioxus::prelude::*;

use astryx_dioxus::{
    HStack, InfoTip, SpacingStep, StackCrossAlignment, StackWrap, Text, TextColor, TextType, VStack,
};

#[component]
pub(super) fn InfoTipExamples() -> Element {
    rsx! {
        section { id: "info-tip-examples",
            h2 { "InfoTip" }
            InfoTipShowcase {}
            h3 { "InfoTip — Metric Definitions" }
            InfoTipMetricDefinitions {}
            h3 { "InfoTip — Permission Notes" }
            InfoTipPermissionNotes {}
        }
    }
}

#[component]
fn InfoTipShowcase() -> Element {
    rsx! {
        VStack { gap: SpacingStep::One,
            HStack { gap: SpacingStep::One, align: StackCrossAlignment::Center,
                Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Rolling average" }
                InfoTip {
                    "data-testid": "rolling-average-info-tip",
                    label: "About this metric",
                    content: "30-day rolling average, recomputed nightly.",
                }
            }
            Text { text_type: TextType::DISPLAY_3, "1,284" }
        }
    }
}

#[component]
fn InfoTipMetricDefinitions() -> Element {
    let metrics = [
        (
            "Active users",
            "48,210",
            "People who opened the app at least once in the last 28 days.",
        ),
        (
            "Retention",
            "62%",
            "Share of last month’s active users who returned this month.",
        ),
        (
            "Median session",
            "6m 40s",
            "Half of all sessions this week were shorter than this.",
        ),
    ];
    rsx! {
        HStack { gap: SpacingStep::Six, wrap: StackWrap::Wrap,
            for (name, value, definition) in metrics {
                VStack { key: "{name}", gap: SpacingStep::One,
                    HStack { gap: SpacingStep::One, align: StackCrossAlignment::Center,
                        Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "{name}" }
                        InfoTip { label: format!("About {}", name.to_lowercase()), content: definition }
                    }
                    Text { text_type: TextType::LARGE, "{value}" }
                }
            }
        }
    }
}

#[component]
fn InfoTipPermissionNotes() -> Element {
    let fields = [
        (
            "Owner",
            "Design Systems",
            "Only admins can change the owner.",
        ),
        (
            "Visibility",
            "Everyone in the workspace",
            "Editors can change this field; viewers cannot.",
        ),
    ];
    rsx! {
        VStack { gap: SpacingStep::Four,
            for (name, value, note) in fields {
                VStack { key: "{name}", gap: SpacingStep::One,
                    HStack { gap: SpacingStep::One, align: StackCrossAlignment::Center,
                        Text { text_type: TextType::LABEL, "{name}" }
                        InfoTip { label: format!("Who can change {}", name.to_lowercase()), content: note }
                    }
                    Text { text_type: TextType::BODY, color: TextColor::SECONDARY, "{value}" }
                }
            }
        }
    }
}
