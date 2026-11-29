use std::fmt::Write;

use dioxus::prelude::*;

use crate::link::{LinkComponentType, render_navigation_anchor, use_link_component};

use super::use_scroll_spy::use_scroll_spy;

/// A heading destination in document order. IDs must be unique in the outline.
#[derive(Clone, PartialEq, Eq)]
pub struct OutlineItem {
    pub id: String,
    pub label: String,
    pub level: u8,
}

/// Vertical spacing between outline links.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum OutlineDensity {
    #[default]
    Default,
    Compact,
}

/// Table of contents with native fragment links and automatic current-location tracking.
/// Supply `active_id` to own the current location and disable scroll tracking.
#[component]
pub fn Outline(
    items: Vec<OutlineItem>,
    #[props(default)] active_id: Option<String>,
    #[props(default = "Table of contents".to_owned())] label: String,
    #[props(default)] density: OutlineDensity,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let renderer = use_link_component(None);
    let is_compact = density == OutlineDensity::Compact;
    let tracked_ids = if active_id.is_none() {
        items
            .iter()
            .filter(|item| !item.id.is_empty())
            .map(|item| item.id.clone())
            .collect()
    } else {
        Vec::new()
    };
    let (tracked_id, scroll_scope) = use_scroll_spy(tracked_ids);
    let active_id = active_id.or(tracked_id);
    let active_row = active_id.as_deref().and_then(|id| {
        items
            .iter()
            .filter(|item| !item.id.is_empty())
            .position(|item| item.id == id)
    });
    rsx! {
        nav { class: "astryx-outline {class}", style, "aria-label": label, "data-density": if is_compact { "compact" } else { "default" },
            "data-astryx-outline-spy": scroll_scope.map(|scope| scope.to_string()),
            div { class: "astryx-outline__track-area",
                ul { class: "astryx-outline__list", role: "list",
                    for item in items.into_iter().filter(|item| !item.id.is_empty()) {
                        li { key: "{item.id}",
                            {render_item(item, active_id.as_deref(), renderer)}
                        }
                    }
                }
                span {
                    class: "astryx-outline__indicator",
                    "aria-hidden": "true",
                    hidden: active_row.is_none(),
                    style: active_row.map(|row| format!("--astryx-outline-active-row: {row}")),
                }
            }
        }
    }
}

fn render_item(
    item: OutlineItem,
    active_id: Option<&str>,
    renderer: Option<LinkComponentType>,
) -> Element {
    let mut attributes = vec![
        Attribute::new("class", "astryx-outline-item", None, false),
        Attribute::new(
            "data-indent",
            item.level.saturating_sub(1).clamp(1, 4).to_string(),
            None,
            false,
        ),
    ];
    if active_id == Some(item.id.as_str()) {
        attributes.push(Attribute::new("aria-current", "location", None, false));
    }
    let label = item.label;
    render_navigation_anchor(
        fragment(&item.id),
        renderer,
        attributes,
        rsx! { span { "{label}" } },
        None,
    )
}

fn fragment(id: &str) -> String {
    let mut href = String::from("#");
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            href.push(char::from(byte));
        } else {
            let _ = write!(href, "%{byte:02X}");
        }
    }
    href
}
