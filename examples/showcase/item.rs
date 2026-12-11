use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarPixelSize, AvatarSize, Badge, BadgeVariant, ButtonSize, ButtonVariant,
    ClickableContainerRef, Icon, IconButton, IconSize, Item, ItemAlign, ItemDensity, ItemLayout,
    ItemTag,
};

// The glyph paths are the outline Heroicons used by the pinned catalog recipes.
fn document_icon(is_active: bool) -> Element {
    let color = if is_active { "primary" } else { "secondary" };
    rsx! { Icon { size: IconSize::Small, color, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M19.5 14.25v-2.625a3.375 3.375 0 0 0-3.375-3.375h-1.5A1.125 1.125 0 0 1 13.5 7.125v-1.5A3.375 3.375 0 0 0 10.125 2.25H6A2.25 2.25 0 0 0 3.75 4.5v15A2.25 2.25 0 0 0 6 21.75h12a2.25 2.25 0 0 0 2.25-2.25V12A9.75 9.75 0 0 0 10.5 2.25" }
        }
    } } }
}

fn action_icon(is_add: bool) -> Element {
    let path = if is_add {
        "M12 4.5v15m7.5-7.5h-15"
    } else {
        "M6 18 18 6M6 6l12 12"
    };
    rsx! { Icon { size: IconSize::Small, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            path { stroke_linecap: "round", stroke_linejoin: "round", d: path }
        }
    } } }
}

#[component]
pub(super) fn ItemBasicItem() -> Element {
    rsx! { div { id: "item-basic-recipe",
        for (label, description, timestamp) in [
            ("Quarterly planning", "Agenda, notes, and action items", "Today"),
            ("Customer research", "Interview notes from the latest study", "Yesterday"),
            ("Launch checklist", "Remaining tasks before release", "Fri"),
        ] {
            Item { label, description: Some(description.into()),
                end_content: rsx! { span { class: "astryx-item-demo__metadata", "{timestamp}" } },
            }
        }
    } }
}

#[component]
pub(super) fn ItemDocumentTabs() -> Element {
    rsx! { div { id: "item-document-tabs-recipe", class: "astryx-item-demo__documents",
        div { class: "astryx-item-demo__strip", role: "group", "aria-label": "Open documents",
            for (index, name) in ["Project brief", "Research notes", "Interaction prototype"].into_iter().enumerate() {
                if index > 0 {
                    div { class: "astryx-item-demo__separator", role: "separator", "aria-orientation": "vertical",
                        style: if index == 1 { "visibility: hidden" } else { "" },
                    }
                }
                Item { class: "astryx-item-demo__tab", label: name, density: ItemDensity::Compact,
                    is_selected: index == 0, onclick: move |_| {},
                    start_content: document_icon(index == 0),
                    end_content: rsx! { IconButton {
                        class: "astryx-item-demo__close", label: "Close {name}", variant: ButtonVariant::Ghost,
                        size: ButtonSize::Small, icon: action_icon(false),
                    } },
                }
            }
        }
        IconButton { id: "item-document-add", label: "New document", tooltip: "New document",
            variant: ButtonVariant::Ghost, size: ButtonSize::Small, icon: action_icon(true),
        }
    } }
}

#[component]
pub(super) fn ItemShowcase() -> Element {
    rsx! { div { id: "item-showcase-recipe",
        Item { label: "Alice Johnson", description: Some("Engineering Lead".into()), onclick: move |_| {},
            start_content: rsx! { Avatar { name: "Alice Johnson", size: AvatarSize::Pixels(AvatarPixelSize::Px40) } },
            end_content: rsx! { Badge { label: "Admin" } },
        }
        Item { label: "Build completed successfully", description: Some("Pipeline #4521 — all 42 tests passed".into()),
            description_lines: 1, onclick: move |_| {},
            start_content: rsx! { Icon { size: IconSize::Small, icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9a6 6 0 0 0-12 0v.75a8.967 8.967 0 0 1-2.312 6.022 23.848 23.848 0 0 0 5.455 1.31m5.714 0a3 3 0 1 1-5.714 0m5.714 0a24.255 24.255 0 0 1-5.714 0" }
                }
            } } },
            end_content: rsx! { span { class: "astryx-item-demo__metadata", "5h ago" } },
        }
        Item { label: "design-spec.pdf", description: Some("Modified 2 hours ago".into()), is_selected: true,
            onclick: move |_| {}, start_content: document_icon(true),
            end_content: rsx! { span { class: "astryx-item-demo__metadata", "2.4 MB" } },
        }
        Item { label: "Compact menu item", density: ItemDensity::Compact, onclick: move |_| {},
            start_content: rsx! { Icon { size: IconSize::Small, icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M15.75 6a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0ZM4.501 20.118a7.5 7.5 0 0 1 14.998 0 17.933 17.933 0 0 1-7.499 1.632 17.933 17.933 0 0 1-7.499-1.632Z" }
                }
            } } },
        }
    } }
}

#[component]
pub(super) fn ItemWithMedia() -> Element {
    rsx! { div { id: "item-media-recipe",
        Item { label: "Ada Lovelace", description: Some("Design systems engineer".into()), onclick: move |_| {},
            start_content: rsx! { Avatar { name: "Ada Lovelace", size: AvatarSize::Small } },
            end_content: rsx! { Badge { label: "Owner", variant: BadgeVariant::PURPLE } },
        }
        Item { label: "Grace Hopper", description: Some("Compiler platform".into()), onclick: move |_| {},
            start_content: rsx! { Avatar { name: "Grace Hopper", size: AvatarSize::Small } },
            end_content: rsx! { span { class: "astryx-item-demo__metadata", "Online" } },
        }
        Item { label: "Review handoff notes", description: Some("Updated guidance is ready for the team".into()), onclick: move |_| {},
            start_content: rsx! { Icon { icon: "info", size: IconSize::Small, color: "secondary" } },
            end_content: rsx! { Badge { label: "New", variant: BadgeVariant::BLUE } },
        }
    } }
}

#[component]
pub(super) fn ItemWithMetadata() -> Element {
    rsx! { div { id: "item-metadata-recipe",
        Item { label: "Build passed", description: Some("Production deploy completed".into()),
            start_content: rsx! { Icon { icon: "check", size: IconSize::Small, color: "success" } },
            end_content: rsx! { span { class: "astryx-item-demo__metadata", "2m ago" } },
        }
        Item { label: "High memory usage", description: Some("Worker pool is above the warning threshold".into()),
            is_highlighted: true,
            start_content: rsx! { Icon { icon: "warning", size: IconSize::Small, color: "warning" } },
            end_content: rsx! { Badge { label: "Warning", variant: BadgeVariant::WARNING } },
        }
        Item { label: "Sync failed", description: Some("Retry after checking service credentials".into()),
            is_selected: true,
            start_content: rsx! { Icon { icon: "error", size: IconSize::Small, color: "error" } },
            end_content: rsx! { Badge { label: "Action", variant: BadgeVariant::ERROR } },
        }
    } }
}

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
            h3 { "Item — Basic" }
            ItemBasicItem {}
            h3 { "Item — Document Tabs" }
            ItemDocumentTabs {}
            h3 { "Item compositions" }
            ItemShowcase {}
            h3 { "Item — Start Content" }
            ItemWithMedia {}
            h3 { "Item — Metadata" }
            ItemWithMetadata {}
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
