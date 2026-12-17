// Adapted from the pinned Astryx Icon catalog templates. See THIRD_PARTY_NOTICES.md.
use astryx_dioxus::{
    HStack, Icon, IconSize, SpacingStep, StackCrossAlignment, StackWrap, Text, TextType, VStack,
    use_icon,
};
use dioxus::prelude::*;

#[path = "use_icon.rs"]
mod use_icon_example;
use use_icon_example::UseIconHookUsage;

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
            UseIconHookUsage {}
            IconRefContract {}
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

// This fixture observes the public callback; it does not query for an SVG on
// behalf of Icon. The browser suite checks which actual node got the marker.
#[cfg(target_arch = "wasm32")]
#[component]
fn IconRefContract() -> Element {
    let mut state = use_signal(|| RefGlyph::Named);
    let mut observation = use_signal(String::new);
    let svg_ref = use_callback(move |node: Option<web_sys::Element>| {
        let next = node.map_or_else(
            || "null".to_owned(),
            |node| {
                let _ = node.set_attribute("data-icon-ref-reached", "true");
                format!(
                    "{}:{}",
                    node.tag_name(),
                    node.namespace_uri().unwrap_or_default()
                )
            },
        );
        if *observation.peek() != next {
            observation.set(next);
        }
    });
    rsx! {
        div { id: "icon-ref-contract",
            button { id: "icon-ref-named", onclick: move |_| state.set(RefGlyph::Named), "Named SVG" }
            button { id: "icon-ref-direct", onclick: move |_| state.set(RefGlyph::Direct), "Direct SVG" }
            button { id: "icon-ref-text", onclick: move |_| state.set(RefGlyph::Text), "No SVG" }
            button { id: "icon-ref-hide", onclick: move |_| state.set(RefGlyph::Hidden), "Unmount icon" }
            output { id: "icon-ref-observation", "{observation}" }
            div { id: "icon-ref-target",
                if state() == RefGlyph::Named {
                    Icon { icon: "search", svg_ref }
                } else if state() != RefGlyph::Hidden {
                    Icon {
                        icon: rsx! {
                            if state() == RefGlyph::Direct {
                                svg { view_box: "0 0 24 24", circle { cx: "12", cy: "12", r: "8" } }
                            } else {
                                "Glyph without SVG"
                            }
                        },
                        size: IconSize::Small,
                        color: "rgb(12, 34, 56)",
                        class: "icon-ref-custom",
                        xstyle: "opacity:0.5",
                        style: "opacity:0.75",
                        svg_ref,
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
enum RefGlyph {
    Named,
    Direct,
    Text,
    Hidden,
}

#[cfg(not(target_arch = "wasm32"))]
#[component]
fn IconRefContract() -> Element {
    rsx! {}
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
