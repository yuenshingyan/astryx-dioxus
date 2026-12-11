use dioxus::prelude::*;

use astryx_dioxus::{Badge, Item, ItemAlign, ItemDensity, ItemLayout, ItemTag};

#[component]
pub(super) fn ItemExamples() -> Element {
    rsx! {
        section { id: "item-examples",
            h2 { "Item" }
            h3 { "Basic rows" }
            Item { label: "Quarterly planning", description: Some("Agenda, notes, and action items".into()) }
            Item { label: "Customer research", description: Some("Interview notes from the latest study".into()) }
            Item { label: "Launch checklist", description: Some("Remaining tasks before release".into()) }
            h3 { "Alignment and density" }
            div { id: "item-closure-fixtures", style: "width: 280px",
                for (name, align) in [
                    ("center", ItemAlign::Center),
                    ("start", ItemAlign::Start),
                    ("first-line", ItemAlign::FirstLine),
                ] {
                    Item { id: "item-align-{name}", align,
                        label: "First line", description: Some("Second line".into()),
                        start_content: rsx! { span { style: "display: block; width: 8px; height: 8px", "data-item-mark": "small" } },
                        end_content: rsx! { span { style: "display: block; width: 8px; height: 8px", "data-item-mark": "small" } },
                    }
                }
                Item { id: "item-align-tall", align: ItemAlign::FirstLine,
                    label: "First line", description: Some("Second line".into()),
                    start_content: rsx! { span { style: "display: block; width: 32px; height: 64px", "data-item-mark": "tall" } },
                }
                Item { id: "item-density-default", label: "Balanced" }
                Item { id: "item-density-compact", density: ItemDensity::Compact, label: "Compact" }
                Item { id: "item-density-spacious", density: ItemDensity::Spacious, label: "Spacious" }
                Item { id: "item-root-span", tag: ItemTag::Span, label: "Span root" }
                ul { Item { id: "item-root-li", tag: ItemTag::Li, label: "List root" } }
            }
            h3 { "Inline metadata" }
            div { style: "width: min(100%, 270px)",
                Item { id: "item-inline-preview", label: "Report", description: Some("Published by the documentation team".into()),
                    density: ItemDensity::Compact, layout: ItemLayout::Inline,
                    end_content: rsx! { Badge { label: "Draft" } },
                }
            }
        }
    }
}
