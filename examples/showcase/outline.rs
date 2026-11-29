use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, HStack, Outline, OutlineDensity, OutlineItem, SpacingStep,
    StackCrossAlignment, StackWrap, Text, TextColor, TextType, VStack,
};

// Use the Outline-owned hook until the crate root can re-export it.
#[path = "../../src/outline/use_outline_from_dom.rs"]
mod use_outline_from_dom;

use use_outline_from_dom::use_outline_from_dom;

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
const SCOPED: [(&str, &str, u8); 3] = [
    ("outline-panel-overview", "Overview", 2),
    ("outline-panel-settings", "Settings", 2),
    ("outline-panel-reference", "Reference", 2),
];
const ARTICLE: [(&str, &str); 3] = [
    ("before-you-start", "Before you start"),
    ("run-the-upgrade", "Run the upgrade"),
    ("check-the-result", "Check the result"),
];
const CONTROLLED: [(&str, &str, u8); 4] = [
    ("ctrl-summary", "Summary", 2),
    ("ctrl-details", "Details", 2),
    ("ctrl-results", "Results", 2),
    ("ctrl-next-steps", "Next steps", 2),
];

#[component]
pub(super) fn OutlineExamples() -> Element {
    let mut density_active = use_signal(|| String::from("density-configuration"));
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
                            Outline {
                                items: items(&DENSITY), label, density, active_id: density_active(),
                                has_scroll_on_click: false,
                                on_active_id_change: move |id| density_active.set(id),
                            }
                        }
                    }
                }
            }
            OutlineScrollSpyExample {}
            OutlineControlledExample {}
            OutlineScopedExample {}
            OutlineFromDomExample {}
            for (id, label, _) in OVERVIEW.into_iter().chain(DEEP).chain(DENSITY).chain(CONTROLLED) {
                h4 { key: "{id}", id, "{label}" }
            }
        }
    }
}

#[component]
fn OutlineScrollSpyExample() -> Element {
    let mut reported_id = use_signal(String::new);
    rsx! {
        section {
            h3 { "Outline — Basic scroll tracking" }
            div { id: "outline-basic-pane",
                style: "overflow:auto;max-block-size:16rem;display:grid;grid-template-columns:minmax(0,1fr) minmax(0,2fr);gap:var(--spacing-4)",
                div { style: "position:sticky;inset-block-start:0;align-self:start",
                    Outline {
                        items: items(&SCROLL_SPY), label: "Article contents",
                        on_active_id_change: move |id| reported_id.set(id),
                    }
                }
                div {
                    for (id, label, _) in SCROLL_SPY {
                        section { key: "{id}", style: "min-block-size:12rem",
                            h4 { id, style: "scroll-margin-top:var(--spacing-2)", "{label}" }
                        }
                    }
                }
            }
            p { id: "outline-basic-notification", "Last change: {reported_id}" }
        }
    }
}

#[component]
fn OutlineControlledExample() -> Element {
    let mut active_row = use_signal(|| 1usize);
    let (id, label, _) = CONTROLLED[active_row()];
    rsx! {
        section { id: "outline-controlled-example",
            h3 { "Outline — Controlled" }
            VStack { gap: SpacingStep::Four, style: "inline-size:240px;max-inline-size:100%",
                Outline {
                    items: items(&CONTROLLED), active_id: id, label: "Controlled contents",
                    has_scroll_on_click: false,
                    on_active_id_change: move |id: String| {
                        if let Some(row) = CONTROLLED.iter().position(|entry| entry.0 == id) {
                            active_row.set(row);
                        }
                    },
                }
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

#[component]
fn OutlineScopedExample() -> Element {
    let mut pane = use_signal(|| None::<MountedEvent>);
    let scroll_container_ref = use_hook(move || ReadSignal::from(pane));
    let mut navigation_log = use_signal(Vec::<String>::new);
    let mut flash = use_signal(|| None::<(String, usize)>);
    let flashed = flash.read();
    let log = navigation_log.read().join("; ");
    rsx! {
        section { id: "outline-scoped-example", "data-navigation-log": log,
            h3 { "Outline — Scoped scroll container" }
            h4 { "Navigate callbacks: flash the heading" }
            p { "Navigation clears the heading highlight at start and sets it when scrolling resolves, even if interrupted." }
            div { style: "display:grid;grid-template-columns:minmax(0,1fr) minmax(0,2fr);gap:var(--spacing-4)",
                Outline {
                    items: items(&SCOPED), label: "Panel contents", scroll_container_ref, offset: 40.0,
                    on_navigate_start: move |id| {
                        flash.set(None);
                        navigation_log.write().push(format!("start {id}"));
                    },
                    on_navigate_end: move |id| {
                        let mut log = navigation_log.write();
                        log.push(format!("end {id}"));
                        flash.set(Some((id, log.len())));
                    },
                }
                div {
                    id: "outline-scoped-pane", role: "region", "aria-label": "Article panel", tabindex: 0,
                    style: "overflow:auto;block-size:16rem",
                    onmounted: move |event| pane.set(Some(event)),
                    div { style: "position:sticky;z-index:1;inset-block-start:0;block-size:40px;background:var(--color-background-surface);display:flex;align-items:center",
                        "Article toolbar"
                    }
                    for (id, label, _) in SCOPED {
                        section { key: "{id}", style: "min-block-size:16rem",
                            h4 {
                                id,
                                style: "scroll-margin-top:var(--spacing-2)",
                                if let Some((_, resolution)) = flashed.as_ref().filter(|(active, _)| active.as_str() == id) {
                                    span { key: "{resolution}", class: "outline-example-arrival", "{label}" }
                                } else {
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn OutlineFromDomExample() -> Element {
    const PANEL: &str = "outline-dom-article";
    let headings = use_outline_from_dom(Some(PANEL.into()));
    let mut pane = use_signal(|| None::<MountedEvent>);
    let scroll_container_ref = use_hook(move || ReadSignal::from(pane));
    let mut extra = use_signal(|| 0_u32);
    rsx! {
        section { id: "outline-dom-example",
            h3 { "useOutlineFromDOM — Article" }
            div { style: "display:grid;grid-template-columns:minmax(0,2fr) minmax(0,1fr);gap:var(--spacing-6)",
                article { id: PANEL, "aria-label": "Article", style: "block-size:320px;overflow:auto",
                    onmounted: move |event| pane.set(Some(event)),
                    for (id, title) in ARTICLE {
                        section { key: "{id}",
                            h2 { id, "{title}" }
                            p { "The outline reads this heading from the article." }
                        }
                    }
                    for index in 1..=extra() {
                        section { key: "{index}",
                            h2 { id: "new-section-{index}", "New section" }
                            p { "The button added this heading." }
                        }
                    }
                }
                VStack { gap: SpacingStep::Three, style: "inline-size:220px;max-inline-size:100%",
                    Outline { items: headings, scroll_container_ref, offset: 8.0 }
                    Button { label: "Add section", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| { let count = extra() + 1; extra.set(count); },
                    }
                }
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
