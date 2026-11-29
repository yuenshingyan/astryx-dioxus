use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::component::{TreeListItemData, TreeListRows, TreeListVariant};
use crate::link::{render_navigation_anchor, use_link_component};
use crate::utils::safe_url::is_safe_url;

/// Additional content for a Tree List row.
#[derive(Clone, Default, PartialEq)]
pub struct TreeListRowOptions {
    /// Content before the label. Use noninteractive content in destination rows.
    pub start_content: Option<Element>,
    /// Content after the label. Use noninteractive content in destination rows.
    pub end_content: Option<Element>,
    /// Destination for a leaf without an action callback. Branches and action rows ignore it.
    pub href: Option<String>,
}

/// Styling for the painted row surface (not its treeitem or child group).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct TreeListRowStyle {
    /// Native CSS classes for the row, including any class-based overrides
    /// used in place of upstream StyleX styles.
    pub class: String,
    /// Inline CSS declarations for the row.
    pub style: Option<String>,
}

#[component]
pub(super) fn TreeListItem(
    item: TreeListItemData,
    is_initial_stop: bool,
    rows: Option<Rc<TreeListRows>>,
    mut ancestor_ids: Vec<String>,
    variant: TreeListVariant,
    has_expandable_items: bool,
) -> Element {
    let mut expansion_override = use_signal(|| None::<bool>);
    let has_children = !item.children.is_empty();
    let is_open = has_children && expansion_override().unwrap_or(item.is_expanded);
    if rows.is_some() {
        ancestor_ids.push(item.id.clone());
    }
    let options = rows
        .as_ref()
        .and_then(|rows| rows.options.get(&ancestor_ids));
    let description = rows
        .as_ref()
        .and_then(|rows| rows.descriptions.get(&ancestor_ids));
    let styling = rows
        .as_ref()
        .and_then(|rows| rows.styles.get(&ancestor_ids));
    let description_id =
        description.map(|_| format!("astryx-tree-list-description-{}", current_scope_id().0));
    let TreeListRowOptions {
        start_content,
        end_content,
        href,
    } = options.cloned().unwrap_or_default();
    let destination = href.filter(|_| !has_children && item.onclick.is_none());
    let is_actionable = !item.is_disabled && (has_children || item.onclick.is_some());
    let mut class = String::from("astryx-tree-list__row");
    if destination.is_some() {
        class.push_str(" astryx-tree-list__destination");
    }
    if let Some(extra_class) = styling
        .map(|row| row.class.trim())
        .filter(|class| !class.is_empty())
    {
        class.push(' ');
        class.push_str(extra_class);
    }
    let style = styling.and_then(|row| row.style.clone());
    let label = item.label.clone();
    let contents = rsx! {
        if has_expandable_items {
            span { class: "astryx-tree-list__marker", "aria-hidden": "true",
                if has_children {
                    svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                        stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                        path { d: "m6 4 4 4-4 4" }
                    }
                }
            }
        }
        if let Some(content) = start_content {
            span { class: "astryx-tree-list__start", {content} }
        }
        if let Some(description) = description {
            span { class: "astryx-tree-list__text",
                span { "{label}" }
                span { id: description_id.clone(), class: "astryx-tree-list__description", "{description}" }
            }
        } else {
            span { "{label}" }
        }
        if let Some(content) = end_content {
            span { class: "astryx-tree-list__end", {content} }
        }
    };
    let group_class = match variant {
        TreeListVariant::LineGuides => "astryx-tree-list__group",
        TreeListVariant::NoGuides => "astryx-tree-list__group astryx-tree-list__group--no-guides",
    };
    rsx! {
        div { class: "astryx-tree-list__item", role: "treeitem", "aria-label": item.label.clone(),
            "aria-selected": item.is_selected.to_string(), "aria-disabled": item.is_disabled.then_some("true"),
            "aria-describedby": description_id.clone(),
            "aria-expanded": has_children.then(|| is_open.to_string()), tabindex: if is_initial_stop { 0 } else { -1 },
            if let Some(href) = destination {
                TreeListDestination { href, label, description_id: description_id.clone(), is_disabled: item.is_disabled, class, style, children: contents }
            } else {
                div { class, style, "data-actionable": is_actionable.then_some("true"), onclick: move |event: MouseEvent| {
                    if item.is_disabled { return; }
                    if let Some(handler) = item.onclick { handler.call(event.clone()); }
                    if has_children && event.default_action_enabled() {
                        let was_open = expansion_override.peek().unwrap_or(item.is_expanded);
                        expansion_override.set(Some(!was_open));
                    }
                }, {contents} }
            }
            if has_children {
                div { class: group_class, role: "group", hidden: !is_open,
                    for child in item.children {
                        TreeListItem {
                            key: "{child.id}",
                            item: child,
                            is_initial_stop: false,
                            rows: rows.clone(),
                            ancestor_ids: ancestor_ids.clone(),
                            variant,
                            has_expandable_items,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TreeListDestination(
    href: String,
    label: String,
    description_id: Option<String>,
    is_disabled: bool,
    class: String,
    #[props(default)] style: Option<String>,
    children: Element,
) -> Element {
    let renderer = use_link_component(None);
    if is_disabled || !is_safe_url(&href) {
        return rsx! {
            a { class, style, role: "link", "aria-disabled": "true", "aria-label": label,
                "aria-describedby": description_id, {children}
            }
        };
    }

    // The enclosing treeitem owns roving focus. Its keyboard activation clicks this anchor.
    let mut attributes = vec![
        Attribute::new("class", class, None, false),
        Attribute::new("tabindex", -1, None, false),
        Attribute::new("aria-label", label, None, false),
    ];
    if let Some(id) = description_id {
        attributes.push(Attribute::new("aria-describedby", id, None, false));
    }
    if let Some(style) = style {
        attributes.push(Attribute::new("style", style, None, false));
    }
    render_navigation_anchor(href, renderer, attributes, children, None)
}
