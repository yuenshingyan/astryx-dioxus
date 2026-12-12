//! Pinned Heading templates, with native div adapters for unported Stack/Layout.
use astryx_dioxus::{
    Banner, BannerStatus, Card, Heading, HeadingLevel, HeadingType, LayerPlacement, SizeValue,
    Text, TextColor, TextDisplay, TextJustify, TextType, TextWeight, TextWrap, WordBreak,
};
use dioxus::prelude::*;

const LEVELS: [HeadingLevel; 6] = [
    HeadingLevel::One,
    HeadingLevel::Two,
    HeadingLevel::Three,
    HeadingLevel::Four,
    HeadingLevel::Five,
    HeadingLevel::Six,
];

#[component]
fn HeadingCardGrid() -> Element {
    let cards = [
        (
            "Quarterly planning and priorities for the product team",
            "Review the proposed milestones, ownership changes, and delivery risks ahead of the next planning session with the product and design teams.",
        ),
        (
            "Research findings from the latest onboarding interviews",
            "Read the interview summaries and identify where new workspace members need clearer guidance when they set up their first project.",
        ),
        (
            "Release readiness and changes for the next workspace update",
            "Check the rollout schedule, known issues, and support notes before sharing the update with workspace administrators.",
        ),
    ];
    rsx! {
        section { id: "heading-card-grid", "aria-labelledby": "heading-card-grid-title",
            Heading { id: "heading-card-grid-title", level: HeadingLevel::Two, "Heading — Card Grid" }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%, 250px),1fr));gap:var(--spacing-4);margin-block-start:var(--spacing-4);max-inline-size:900px",
                for (title, description) in cards {
                    Card { key: "{title}", style: "min-inline-size:0",
                        div { style: "display:flex;flex-direction:column;gap:var(--spacing-2)",
                            Heading { level: HeadingLevel::Three, max_lines: 1, "{title}" }
                            Text { display: TextDisplay::Block, max_lines: 2, "{description}" }
                        }
                    }
                }
            }
        }
    }
}

// Isolated matrix for the closure suite: exercise actual props before raster comparison.
#[component]
fn HeadingClosureProbes() -> Element {
    let types = [
        None,
        Some(HeadingType::DISPLAY_1),
        Some(HeadingType::DISPLAY_2),
        Some(HeadingType::DISPLAY_3),
        HeadingType::new("closure-hero").ok(),
    ];
    let weights = [
        None,
        Some(TextWeight::Normal),
        Some(TextWeight::Medium),
        Some(TextWeight::Semibold),
        Some(TextWeight::Bold),
    ];
    rsx! {
        // The nowrap probe intentionally overflows; keep it local to this test matrix.
        section { id: "heading-treatment-matrix", "aria-label": "Heading treatment matrix",
            style: "min-inline-size:0;overflow:hidden",
            for (name, color) in ["primary", "secondary", "disabled", "placeholder", "accent", "inherit", "closure-unknown", "closure-brand"].into_iter().filter_map(|name| TextColor::new(name).ok().map(|color| (name, color))) {
                Heading { level: HeadingLevel::Two, color,
                    "data-treatment": "color-{name}", "Heading Ag 123" }
            }
            for (name, display, max_lines, has_capsize) in [
                ("inline", TextDisplay::Inline, 0, false),
                ("block", TextDisplay::Block, 0, false),
                ("single", TextDisplay::Inline, 1, false),
                ("multi", TextDisplay::Inline, 2, false),
                ("capsize", TextDisplay::Inline, 0, true),
                ("cap-multi", TextDisplay::Inline, 2, true),
            ] {
                Heading { level: HeadingLevel::Two, display, max_lines, has_capsize,
                    has_truncate_tooltip: false, "data-treatment": "display-{name}",
                    "Heading Ag 123 long wrapping words for layout" }
            }
            for dir in ["ltr", "rtl"] {
                for justify in [TextJustify::Start, TextJustify::Center, TextJustify::End] {
                    Heading { level: HeadingLevel::Two, justify, dir,
                        "data-treatment": "justify-{dir}-{justify.as_str()}", "Heading Ag 123" }
                }
            }
            for text_wrap in [TextWrap::Wrap, TextWrap::NoWrap, TextWrap::Balance, TextWrap::Pretty] {
                Heading { level: HeadingLevel::Two, text_wrap,
                    "data-treatment": "wrap-{text_wrap.as_str()}",
                    "Heading Ag 123 long wrapping words for layout" }
            }
            for max_lines in [1_u32, 2] {
                for (name, word_break) in [("default", None), ("all", Some(WordBreak::BreakAll)), ("word", Some(WordBreak::BreakWord))] {
                    Heading { level: HeadingLevel::Two, max_lines, word_break,
                        has_truncate_tooltip: false, "data-treatment": "break-{max_lines}-{name}",
                        "Heading abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ words" }
                }
            }
        }
        section { id: "heading-decoration-matrix", "aria-label": "Heading decoration and clamp matrix",
            style: "min-inline-size:0;overflow:hidden",
            Heading { level: HeadingLevel::Two, "data-decoration": "default", "Heading Ag 123 long wrapping words for layout" }
            Heading { level: HeadingLevel::Two, has_capsize: false, has_strikethrough: false,
                max_lines: 0, "data-decoration": "explicit-false", "Heading Ag 123 long wrapping words for layout" }
            Heading { level: HeadingLevel::Two, has_capsize: true,
                "data-decoration": "capsize", "Heading Ag 123 long wrapping words for layout" }
            Heading { level: HeadingLevel::Two, has_strikethrough: true,
                "data-decoration": "strike", "Heading Ag 123 long wrapping words for layout" }
            Heading { level: HeadingLevel::Two, max_lines: 1, has_truncate_tooltip: false,
                "data-decoration": "single", "Heading Ag 123 long wrapping words for layout" }
            Heading { level: HeadingLevel::Two, max_lines: 2, has_truncate_tooltip: false,
                "data-decoration": "multi", "Heading Ag 123 long wrapping words for layout" }
        }
        section { id: "heading-closure-matrix", "aria-label": "Heading contract matrix",
            for (type_index, heading_type) in types.into_iter().enumerate() {
                for (weight_index, weight) in weights.into_iter().enumerate() {
                    for level in LEVELS {
                        Heading {
                            key: "{type_index}-{weight_index}-{level.number()}",
                            level, heading_type: heading_type.clone(), weight,
                            "data-closure-case": "{type_index}-{weight_index}-{level.number()}",
                            "Heading Ag 123"
                        }
                    }
                }
            }
        }
    }
}

/// All four Heading patterns and Text's HeadingLevels cross-family pattern.
#[component]
pub fn HeadingExamples() -> Element {
    let mut is_changed = use_signal(|| false);
    let mut events = use_signal(|| 0_u32);
    let mut mounts = use_signal(|| 0_u32);
    let token = "https://example.com/aVeryLongUnbrokenTokenThatIsWiderThan320pxAndMustWrapWithoutHorizontalScrolling";
    rsx! {
        div { id: "heading-patterns", style: "display:flex;flex-direction:column;gap:32px;padding:24px",
            section { id: "heading-showcase", "aria-label": "Heading", style: "display:flex;flex-direction:column;align-items:flex-start;gap:var(--spacing-2)",
                for level in LEVELS {
                    Heading { level, "data-pattern": "showcase", "Heading Level {level.number()}" }
                }
            }
            section { id: "heading-page", "aria-label": "Heading — Page Hierarchy", style: "display:flex;flex-direction:column;gap:var(--spacing-6);width:100%;max-width:400px",
                div {
                    Heading { level: HeadingLevel::One, "Dashboard Overview" }
                    Text { text_type: TextType::SUPPORTING, display: TextDisplay::Block, "Last updated 5 minutes ago" }
                }
                div {
                    Heading { level: HeadingLevel::Two, "Recent Activity" }
                    Text { display: TextDisplay::Block, "Here's what's been happening in your workspace." }
                }
                div {
                    Heading { level: HeadingLevel::Three, "Today" }
                    Text { display: TextDisplay::Block, "• Project Alpha updated" br {} "• 3 new comments" br {} "• Task completed" }
                }
            }
            // The pinned TSX renders just one card; retain it for source comparison.
            section { id: "heading-card",
                Card { width: SizeValue::Pixels(300.0), style: "max-inline-size:100%",
                    div { style: "display:flex;flex-direction:column;gap:var(--spacing-2)",
                        Heading { level: HeadingLevel::Three, "Card Title" }
                        Text { max_lines: 2, display: TextDisplay::Block,
                            "This is a card description that might be quite long and needs to be truncated after two lines to keep the card compact and uniform."
                        }
                        Text { text_type: TextType::SUPPORTING, display: TextDisplay::Block, "Updated 1 hour ago" }
                    }
                }
            }
            HeadingCardGrid {}
            section { id: "heading-truncation", "aria-label": "Heading — Truncation", style: "display:flex;flex-direction:column;gap:24px",
                div { style: "box-sizing:border-box;width:min(300px, 100%);border:1px solid var(--color-border);padding:12px",
                    Heading { id: "heading-single", level: HeadingLevel::Two, max_lines: 1,
                        "Very Long Heading That Will Be Truncated To One Line With Ellipsis"
                    }
                }
                div { style: "box-sizing:border-box;width:min(300px, 100%);border:1px solid var(--color-border);padding:12px",
                    Heading { id: "heading-multi", level: HeadingLevel::Two, max_lines: 2,
                        "Very Long Heading That Will Be Truncated To Two Lines To Keep Card Layout Compact"
                    }
                }
            }
            section { id: "text-heading-levels", style: "display:flex;flex-direction:column;gap:var(--spacing-3)",
                for level in LEVELS {
                    Heading { level, "Heading {level.number()}" }
                }
            }
            HeadingClosureProbes {}
            section { id: "heading-probes", style: "display:flex;flex-direction:column;gap:16px;max-width:400px",
                for (index, heading_type) in [HeadingType::DISPLAY_1, HeadingType::DISPLAY_2, HeadingType::DISPLAY_3].into_iter().enumerate() {
                    Heading { id: "display-{index}", level: HeadingLevel::Two, heading_type, "Hero title" }
                }
                Heading { id: "heading-bold", level: HeadingLevel::Two, heading_type: HeadingType::DISPLAY_1, weight: TextWeight::Bold, "Bold display" }
                Heading { id: "heading-custom", level: HeadingLevel::Two,
                    heading_type: HeadingType::new("hero").ok(), color: TextColor::new("brand").unwrap_or_default(), "Custom baseline"
                }
                Heading { id: "heading-outline", level: HeadingLevel::Two, accessibility_level: HeadingLevel::Four, "Outline override" }
                Heading { id: "heading-raw-outline", level: HeadingLevel::Two, accessibility_level: HeadingLevel::Three, "aria-level": "5", "Caller outline" }
                div { Heading { id: "heading-inline", level: HeadingLevel::Three, display: TextDisplay::Inline, "Inline" } }
                Heading { id: "heading-capsize", level: HeadingLevel::Two, max_lines: 2, has_capsize: true, style: "width:160px", "Capsize removes multiline clamp and trims optical edges across several lines" }
                Heading { id: "heading-treatment", level: HeadingLevel::Three, text_wrap: TextWrap::Balance,
                    has_strikethrough: true, justify: TextJustify::End, color: TextColor::SECONDARY, "Balanced end aligned heading"
                }
                Heading { id: "heading-disabled-tip", level: HeadingLevel::Two, max_lines: 1, has_truncate_tooltip: false, style: "width:150px", "Disabled tooltip still clips this long heading" }
                for placement in [LayerPlacement::Above, LayerPlacement::Below, LayerPlacement::Start, LayerPlacement::End] {
                    Heading { key: "{placement.as_str()}", id: "heading-placement-{placement.as_str()}",
                        level: HeadingLevel::Two, max_lines: 1, truncate_tooltip_placement: placement,
                        style: "width:150px", "Heading with long content and a tooltip {placement.as_str()}"
                    }
                }
                for justify in [TextJustify::Start, TextJustify::Center, TextJustify::End] {
                    Heading { key: "{justify.as_str()}", id: "heading-align-{justify.as_str()}",
                        level: HeadingLevel::Three, justify, style: "width:100%;max-width:200px",
                        span { "Align" }
                    }
                }
                Heading { id: "heading-reactive", level: HeadingLevel::Two,
                    max_lines: if is_changed() { 2 } else { 1 }, style: "width:150px",
                    onmounted: move |_| mounts += 1,
                    onclick: move |_| events += 1,
                    onwheel: move |_| events += 1,
                    oncopy: move |_| events += 1,
                    onanimationstart: move |_| events += 1,
                    ontransitionend: move |_| events += 1,
                    ondragstart: move |_| events += 1,
                    if is_changed() { "Changed heading with more than two lines of content for measurement" }
                    else { "Initial very long heading with rich " strong { "content" } }
                }
                button { id: "heading-change", onclick: move |_| is_changed.toggle(), "Change heading" }
                output { id: "heading-events", "{events}" }
                output { id: "heading-mounts", "{mounts}" }
                Heading { id: "heading-uncontrolled", level: HeadingLevel::Four, max_lines: if is_changed() { 2 } else { 1 },
                    input { id: "heading-input", initial_value: "caller-owned" }
                    "Content after input that remains caller-owned during clamp updates"
                }
                Heading { id: "heading-token", level: HeadingLevel::One, "{token}" }
                div { id: "heading-token-flex", style: "display:flex;overflow-wrap:anywhere;gap:var(--spacing-2)",
                    span { "URL" }
                    Heading { id: "heading-token-flex-child", level: HeadingLevel::Three, style: "min-width:0", "{token}" }
                }
                Banner { status: BannerStatus::INFO,
                    title_content: rsx! { Heading { id: "heading-token-banner", level: HeadingLevel::Three, "{token}" } }
                }
            }
        }
    }
}
