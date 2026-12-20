use dioxus::prelude::*;

use super::list_context::{ListContext, ListDensity, ListEdge, ListMarkerStyle, ListSettings};
use crate::{ClickableContainerRef, Item, ItemAlign, ItemDensity, ItemLabel, ItemTag};

/// List row inheriting density, markers, dividers, and edge treatment from List.
/// Actions, links, selection, disabled state, and nested delegation are forwarded to Item.
#[component]
pub fn ListItem(
    #[props(into)] label: ItemLabel,
    #[props(default)] description: Option<ItemLabel>,
    #[props(default)] start_content: Option<Element>,
    #[props(default)] end_content: Option<Element>,
    /// Makes the label surface a native button unless `href` or `interactive_ref` is supplied.
    /// Unlike a bubbling root listener, this callback belongs to Item's native action.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Native link destination; takes precedence over `onclick`. Unsafe URLs are inert.
    #[props(default)]
    href: Option<String>,
    /// Link target: `_self` or `_blank`; other values are ignored by Item.
    #[props(default)]
    target: Option<String>,
    /// Link relationship; `_blank` merges the shared `noopener noreferrer` tokens.
    #[props(default)]
    rel: Option<String>,
    /// Enlarges a nested control's target without another action or tab stop.
    /// Bind the control with `interactive_ref.read().mount(event)` in `onmounted`.
    /// When present, Item ignores `onclick` and `href`; slot controls remain caller-owned.
    #[props(default)]
    interactive_ref: Option<Signal<ClickableContainerRef>>,
    /// Prevents Item's action or delegated surface activation, retaining keyboard reachability.
    #[props(default)]
    is_disabled: bool,
    /// Applies Item selection styling; an ordinary listitem uses `aria-current="true"`.
    #[props(default)]
    is_selected: bool,
    #[props(default)] align: ItemAlign,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let settings = try_consume_context::<ListContext>().map_or(
        ListSettings {
            density: ListDensity::Balanced,
            edge: ListEdge::Padded,
            marker_style: ListMarkerStyle::None,
            has_dividers: false,
        },
        |context| (context.0)(),
    );
    let density = match settings.density {
        ListDensity::Compact => ItemDensity::Compact,
        ListDensity::Balanced => ItemDensity::Balanced,
        ListDensity::Spacious => ItemDensity::Spacious,
    };
    let edge_class = match settings.edge {
        ListEdge::Padded => "",
        ListEdge::Flush => "astryx-list-item--flush",
        ListEdge::Outset => "astryx-list-item--outset",
        ListEdge::Bleed => "astryx-list-item--bleed",
    };
    let divider_class = if settings.has_dividers {
        "astryx-list-item--divided"
    } else {
        ""
    };
    let marker = match settings.marker_style {
        ListMarkerStyle::None => None,
        style => {
            let kind = match style {
                ListMarkerStyle::Disc => "disc",
                ListMarkerStyle::Circle => "circle",
                ListMarkerStyle::Decimal => "decimal",
                ListMarkerStyle::None => "none",
            };
            Some(
                rsx! { span { class: "astryx-list-item__marker", "data-kind": kind, "aria-hidden": "true" } },
            )
        }
    };
    rsx! {
        Item { tag: ItemTag::Li, label, description, start_content, end_content, align, density, marker,
            onclick, href, target, rel, interactive_ref, is_disabled, is_selected,
            class: format!("astryx-list-item {edge_class} {divider_class} {class}"), style, attributes,
        }
    }
}
