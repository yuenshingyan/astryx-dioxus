use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, ClickableContainerRef, Item, ItemAlign, ItemDensity, ItemLayout, ItemTag,
};

#[component]
pub(super) fn ItemExamples() -> Element {
    let mut activation_count = use_signal(|| 0_u32);
    let mut is_action_disabled = use_signal(|| true);
    let interactive_ref = use_signal(ClickableContainerRef::default);
    let mut delegated_count = use_signal(|| 0_u32);
    let mut independent_count = use_signal(|| 0_u32);
    let mut ignored_count = use_signal(|| 0_u32);
    let mut is_delegate_disabled = use_signal(|| false);
    rsx! {
        section { id: "item-examples",
            h2 { "Item" }
            h3 { "Delegated control" }
            button { id: "item-before-delegate", "Before delegated row" }
            Item { id: "item-delegate", label: "Delegated checkbox", interactive_ref,
                is_disabled: is_delegate_disabled(),
                href: "#item-must-not-navigate",
                onclick: move |_| ignored_count += 1,
                start_content: rsx! { input { id: "item-delegate-control", r#type: "checkbox",
                    "aria-label": "Delegated checkbox",
                    onmounted: move |event| interactive_ref.read().mount(event),
                    onclick: move |_| delegated_count += 1,
                } },
                end_content: rsx! { button { id: "item-delegate-independent", onclick: move |_| independent_count += 1, "Independent action" } },
            }
            button { id: "item-after-delegate", "After delegated row" }
            button { id: "item-toggle-delegate", onclick: move |_| is_delegate_disabled.toggle(), "Toggle delegation disabled" }
            output { id: "item-delegate-count", "{delegated_count}" }
            output { id: "item-independent-count", "{independent_count}" }
            output { id: "item-ignored-count", "{ignored_count}" }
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
            h3 { "States and native actions" }
            div { id: "item-action-fixtures", style: "width: 280px",
                Item { id: "item-state-default", label: "Default state" }
                Item { id: "item-state-highlighted", label: "Highlighted", is_highlighted: true }
                Item { id: "item-state-selected", label: "Selected", is_selected: true }
                Item { id: "item-state-disabled", label: "Disabled", is_disabled: true }
                button { id: "item-before-disabled", "Before disabled action" }
                Item { id: "item-disabled-action", label: "Disabled action", is_disabled: is_action_disabled(),
                    onclick: move |_| activation_count += 1,
                }
                Item { id: "item-disabled-link", label: "Disabled link", href: "#item-disabled-destination", target: "_blank", is_disabled: true }
                button { id: "item-after-disabled", "After disabled link" }
                button { id: "item-toggle-disabled", onclick: move |_| is_action_disabled.toggle(), "Toggle action disabled" }
                output { id: "item-activation-count", "{activation_count}" }
                Item { id: "item-enabled-action", label: "Enabled action", onclick: move |_| activation_count += 1 }
                Item { id: "item-enabled-link", label: "Enabled link", href: "#item-enabled-destination", target: "_self" }
                Item { id: "item-blank-link", label: "New tab", href: "#item-enabled-destination", target: "_blank", rel: "nofollow NOOPENER" }
            }
            h3 { "Content and arbitrary line counts" }
            div { style: "width: 220px",
                for count in [7_u32, 19] {
                    Item { id: "item-lines-{count}", label: "A long label repeated across enough words to wrap over several lines in a narrow row",
                        description: Some("Secondary supporting text that also wraps over multiple lines in this narrow row".into()),
                        label_lines: count, description_lines: count + 1,
                    }
                }
                Item { id: "item-plain-truncate", label: "A very long plain label that must automatically truncate rather than wrap at this narrow width" }
                Item { id: "item-rich-slots", label: rsx! { strong { "Rich title" } },
                    marker: rsx! { span { "data-item-slot": "marker", "•" } },
                    start_content: rsx! {
                        span { role: "img", "aria-label": "Document icon", "◆" }
                        img { alt: "Person avatar", width: 16, height: 16, src: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16'/%3E" }
                        input { r#type: "checkbox", "aria-label": "Select rich row" }
                    },
                    description: Some(rsx! { em { "Rich details" } }.into()),
                    end_content: rsx! {
                        Badge { label: "Draft" }
                        time { datetime: "2026-01-01", "Yesterday" }
                        span { "Metadata" }
                        button { "Row action" }
                    },
                }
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
