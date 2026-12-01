use dioxus::prelude::*;

use astryx_dioxus::{
    Citation, CitationSource, CitationVariant, SpacingStep, Stack, StackDirection, StackWrap, Text,
    TextColor, TextTag, TextType,
};

const TYPESCRIPT_MARK: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12'%3E%3Crect width='12' height='12' fill='%233178c6'/%3E%3Ctext x='1' y='9' font-family='sans-serif' font-size='7' font-weight='bold' fill='white'%3ETS%3C/text%3E%3C/svg%3E";

fn source(title: &str, url: Option<&str>, mark: Option<&str>) -> CitationSource {
    CitationSource {
        title: Some(title.to_owned()),
        url: url.map(str::to_owned),
        icon: mark.map(|mark| rsx! { span { style: "font-size:9px;font-weight:700", "{mark}" } }),
        ..CitationSource::default()
    }
}

fn typescript_source(title: &str, url: &str) -> CitationSource {
    CitationSource {
        src: Some(TYPESCRIPT_MARK.to_owned()),
        ..source(title, Some(url), None)
    }
}

#[component]
fn CitationInlineText() -> Element {
    rsx! {
        Stack { gap: SpacingStep::Four, style: "max-width:560px",
            Text { tag: TextTag::P, text_type: TextType::BODY, style: "margin:0",
                "React uses a virtual DOM to minimize expensive DOM operations"
                Citation { source: source("React Documentation", Some("https://react.dev"), None), number: 1, variant: CitationVariant::Number }
                ". This approach was inspired by earlier functional UI frameworks"
                Citation { source: source("Elm Architecture", Some("https://guide.elm-lang.org/architecture/"), None), number: 2, variant: CitationVariant::Number }
                "."
            }
            Text { tag: TextTag::P, text_type: TextType::BODY, style: "margin:0",
                "TypeScript adds static types to JavaScript for safer refactoring"
                Citation { source: typescript_source("TypeScript Documentation", "https://www.typescriptlang.org"), number: 3 }
                "."
            }
        }
    }
}

#[component]
fn CitationShowcase() -> Element {
    rsx! {
        Stack { gap: SpacingStep::Six,
            Stack { gap: SpacingStep::Two,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Label variant" }
                Stack { direction: StackDirection::Horizontal, gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                    Citation { source: source("React Documentation", Some("https://react.dev"), None), number: 1 }
                    Citation { source: source("GitHub", Some("https://github.com"), Some("GH")), number: 2 }
                    Citation { source: source("Internal reference", None, None), number: 3 }
                }
            }
            Stack { gap: SpacingStep::Two,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Number variant" }
                Stack { direction: StackDirection::Horizontal, gap: SpacingStep::Two,
                    Citation { source: source("TypeScript Handbook", Some("https://typescriptlang.org"), None), number: 1, variant: CitationVariant::Number }
                    Citation { source: source("MDN Web Docs", Some("https://developer.mozilla.org"), None), number: 2, variant: CitationVariant::Number }
                    Citation { source: source("W3C Specification", None, None), number: 3, variant: CitationVariant::Number }
                }
            }
        }
    }
}

#[component]
fn CitationSourceList() -> Element {
    rsx! {
        footer {
            Stack { gap: SpacingStep::Three,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Sources" }
                Stack { direction: StackDirection::Horizontal, gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                    Citation { source: source("React Documentation", Some("https://react.dev"), Some("R")), number: 1 }
                    Citation { source: typescript_source("TypeScript Handbook", "https://www.typescriptlang.org/docs/handbook/"), number: 2 }
                    Citation { source: source("MDN Web Docs", Some("https://developer.mozilla.org"), Some("MDN")), number: 3 }
                    Citation { source: source("W3C WAI-ARIA Specification", Some("https://www.w3.org/TR/wai-aria/"), None), number: 4 }
                }
            }
        }
    }
}

#[component]
pub(super) fn CitationExamples() -> Element {
    rsx! {
        section { id: "citation-examples", "data-astryx-theme": "neutral",
            h2 { "Citation" }
            h3 { "Citation — Inline Text" }
            CitationInlineText {}
            h3 { "Citation — Showcase" }
            CitationShowcase {}
            h3 { "Citation — Source List" }
            CitationSourceList {}
        }
    }
}
