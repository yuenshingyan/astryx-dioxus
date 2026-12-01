// Adapted from the pinned Astryx Icon catalog templates. See THIRD_PARTY_NOTICES.md.
use astryx_dioxus::{
    HStack, Icon, IconSize, SpacingStep, StackCrossAlignment, StackWrap, Text, TextType, VStack,
    use_icon,
};
use dioxus::prelude::*;

const PALETTE: [&str; 10] = [
    "blue", "red", "green", "gray", "cyan", "teal", "yellow", "orange", "pink", "purple",
];
const SEMANTIC: [(&str, &str); 8] = [
    ("search", "primary"),
    ("menu", "secondary"),
    ("info", "tertiary"),
    ("clock", "disabled"),
    ("calendar", "accent"),
    ("success", "success"),
    ("error", "error"),
    ("warning", "warning"),
];

#[component]
pub fn IconExamples() -> Element {
    let statuses = [
        ("success", "success", "Deployed successfully"),
        ("warning", "warning", "Build has warnings"),
        ("error", "error", "Pipeline failed"),
        ("info", "accent", "New version available"),
    ];
    let sizes = [
        IconSize::ExtraSmall,
        IconSize::Small,
        IconSize::Medium,
        IconSize::Large,
    ];
    rsx! {
        section { id: "icon-examples",
            h2 { "Icon" }
            div { id: "IconShowcase", Icon { icon: "search", color: "primary", size: IconSize::Medium } }
            h2 { "Icon — Non-Semantic Colors" }
            HStack { id: "IconNonSemanticColors", gap: SpacingStep::Four, wrap: StackWrap::Wrap,
                for color in PALETTE {
                    ColorSample { key: "{color}", glyph: "search", color }
                }
            }
            h2 { "Icon — Semantic Colors" }
            HStack { id: "IconSemanticColors", gap: SpacingStep::Four, wrap: StackWrap::Wrap,
                for (glyph, color) in SEMANTIC {
                    ColorSample { key: "{color}", glyph, color }
                }
            }
            h2 { "Icon — Size Variants" }
            HStack { id: "IconSizes", gap: SpacingStep::Four,
                for size in sizes {
                    VStack { key: "{size.as_str()}", gap: SpacingStep::One, h_align: StackCrossAlignment::Center,
                        Icon { icon: "search", size }
                        Text { text_type: TextType::SUPPORTING, "{size.as_str()}" }
                    }
                }
            }
            h2 { "Icon — Status Indicators" }
            VStack { id: "IconStatusIcons", gap: SpacingStep::Three,
                for (glyph, color, label) in statuses {
                    HStack { key: "{label}", gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                        Icon { icon: glyph, color: color.to_owned(), size: IconSize::Small }
                        Text { "{label}" }
                    }
                }
            }
            UseIconRawGlyph {}
        }
    }
}

#[component]
fn UseIconRawGlyph() -> Element {
    let success = use_icon("success");
    rsx! {
        div { id: "use-icon-raw-glyph",
            h2 { "useIcon — Raw Glyph" }
            p { id: "use-icon-inherited-glyph", {success} " Passed" }
            Icon { icon: "success", size: IconSize::Large, color: "success", label: "Deployment succeeded" }
        }
    }
}

#[component]
fn ColorSample(glyph: &'static str, color: &'static str) -> Element {
    rsx! {
        VStack { gap: SpacingStep::One, h_align: StackCrossAlignment::Center,
            Icon { icon: glyph, color: color.to_owned() }
            Text { text_type: TextType::SUPPORTING, "{color}" }
        }
    }
}
