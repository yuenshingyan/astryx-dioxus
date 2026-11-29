use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, HStack, Outline, OutlineDensity, OutlineItem, SpacingStep,
    StackCrossAlignment, StackWrap, Text, TextColor, TextType, VStack,
};

const OVERVIEW: [(&str, &str, u8); 5] = [
    ("outline-overview", "Overview", 2),
    ("outline-installation", "Installation", 2),
    ("outline-theming", "Theming", 2),
    ("outline-tokens", "Tokens", 3),
    ("outline-accessibility", "Accessibility", 2),
];
const DEEP: [(&str, &str, u8); 9] = [
    ("deep-introduction", "Introduction", 1),
    ("deep-concepts", "Core concepts", 2),
    ("deep-tokens", "Tokens", 3),
    ("deep-color", "Color", 4),
    ("deep-spacing", "Spacing", 4),
    ("deep-components", "Components", 2),
    ("deep-primitives", "Primitives", 3),
    ("deep-patterns", "Patterns", 3),
    ("deep-resources", "Resources", 1),
];
const DENSITY: [(&str, &str, u8); 5] = [
    ("density-getting-started", "Getting started", 2),
    ("density-configuration", "Configuration", 2),
    ("density-api", "API reference", 3),
    ("density-examples", "Examples", 3),
    ("density-faq", "FAQ", 2),
];
const SCROLL_SPY: [(&str, &str, u8); 3] = [
    ("spy-intro", "Introduction", 2),
    ("spy-install", "Installation", 2),
    ("spy-reference", "Reference", 2),
];
const CONTROLLED: [(&str, &str, u8); 4] = [
    ("ctrl-summary", "Summary", 2),
    ("ctrl-details", "Details", 2),
    ("ctrl-results", "Results", 2),
    ("ctrl-next-steps", "Next steps", 2),
];

#[component]
pub(super) fn OutlineExamples() -> Element {
    rsx! {
        section { id: "outline-examples",
            h2 { "Outline" }
            div { style: "inline-size:240px;max-inline-size:100%",
                Outline { items: items(&OVERVIEW), active_id: "outline-theming" }
            }
            section {
                h3 { "Outline — Deep Nesting" }
                div { style: "inline-size:240px;max-inline-size:100%",
                    Outline { items: items(&DEEP), active_id: "deep-color", label: "Deep nesting contents" }
                }
            }
            section {
                h3 { "Outline — Density" }
                HStack { gap: SpacingStep::Ten, v_align: StackCrossAlignment::Start, wrap: StackWrap::Wrap,
                    for (caption, label, density) in [
                        ("Default", "Table of contents, default density", OutlineDensity::Default),
                        ("Compact", "Table of contents, compact density", OutlineDensity::Compact),
                    ] {
                        VStack { key: "{caption}", gap: SpacingStep::Three, style: "inline-size:200px;max-inline-size:100%",
                            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{caption}" }
                            Outline { items: items(&DENSITY), label, density, active_id: "density-configuration" }
                        }
                    }
                }
            }
            OutlineScrollSpyExample {}
            OutlineControlledExample {}
            for (id, label, _) in OVERVIEW.into_iter().chain(DEEP).chain(DENSITY).chain(CONTROLLED) {
                h4 { key: "{id}", id, "{label}" }
            }
        }
    }
}

#[component]
fn OutlineScrollSpyExample() -> Element {
    rsx! {
        section {
            h3 { "Outline — Basic scroll tracking" }
            div {
                style: "overflow:auto;max-block-size:16rem;display:grid;grid-template-columns:minmax(0,1fr) minmax(0,2fr);gap:var(--spacing-4)",
                div { style: "position:sticky;inset-block-start:0;align-self:start",
                    Outline { items: items(&SCROLL_SPY), label: "Article contents" }
                }
                div {
                    for (id, label, _) in SCROLL_SPY {
                        section { key: "{id}", style: "min-block-size:12rem",
                            h4 { id, style: "scroll-margin-top:var(--spacing-2)", "{label}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn OutlineControlledExample() -> Element {
    let mut active_row = use_signal(|| 1usize);
    let (id, label, _) = CONTROLLED[active_row()];
    rsx! {
        section {
            h3 { "Outline — Controlled" }
            VStack { gap: SpacingStep::Four, style: "inline-size:240px;max-inline-size:100%",
                Outline { items: items(&CONTROLLED), active_id: id, label: "Controlled contents" }
                HStack { gap: SpacingStep::Two,
                    Button { label: "Previous", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| { let previous = active_row().saturating_sub(1); active_row.set(previous); },
                    }
                    Button { label: "Next", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| { let next = (active_row() + 1).min(CONTROLLED.len() - 1); active_row.set(next); },
                    }
                }
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Active section: {label}" }
            }
        }
    }
}

fn items(entries: &[(&str, &str, u8)]) -> Vec<OutlineItem> {
    entries
        .iter()
        .map(|&(id, label, level)| OutlineItem {
            id: id.into(),
            label: label.into(),
            level,
        })
        .collect()
}
