use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use super::component::{TreeListItemData, TreeListVariant};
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

#[component]
pub(super) fn TreeListItem(
    item: TreeListItemData,
    is_initial_stop: bool,
    row_options: Option<Rc<HashMap<Vec<String>, TreeListRowOptions>>>,
    mut ancestor_ids: Vec<String>,
    variant: TreeListVariant,
) -> Element {
    let mut expansion_override = use_signal(|| None::<bool>);
    let has_children = !item.children.is_empty();
    let is_open = has_children && expansion_override().unwrap_or(item.is_expanded);
    let options = row_options.as_ref().and_then(|rows| {
        ancestor_ids.push(item.id.clone());
        rows.get(&ancestor_ids).cloned()
    });
    let TreeListRowOptions {
        start_content,
        end_content,
        href,
    } = options.unwrap_or_default();
    let destination = href.filter(|_| !has_children && item.onclick.is_none());
    let label = item.label.clone();
    let contents = rsx! {
        span { class: "astryx-tree-list__marker", "aria-hidden": "true",
            if is_open { "⌄" } else if has_children { "›" }
        }
        if let Some(content) = start_content {
            span { class: "astryx-tree-list__start", {content} }
        }
        span { "{label}" }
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
            "aria-expanded": has_children.then(|| is_open.to_string()), tabindex: if is_initial_stop { 0 } else { -1 },
            if let Some(href) = destination {
                TreeListDestination { href, label, is_disabled: item.is_disabled, children: contents }
            } else {
                div { class: "astryx-tree-list__row", onclick: move |event: MouseEvent| {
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
                            row_options: row_options.clone(),
                            ancestor_ids: ancestor_ids.clone(),
                            variant,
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
    is_disabled: bool,
    children: Element,
) -> Element {
    let renderer = use_link_component(None);
    let class = "astryx-tree-list__row astryx-tree-list__destination";
    if is_disabled || !is_safe_url(&href) {
        return rsx! {
            a { class, role: "link", "aria-disabled": "true", "aria-label": label, {children} }
        };
    }

    // The enclosing treeitem owns roving focus. Its keyboard activation clicks this anchor.
    render_navigation_anchor(
        href,
        renderer,
        vec![
            Attribute::new("class", class, None, false),
            Attribute::new("tabindex", -1, None, false),
            Attribute::new("aria-label", label, None, false),
        ],
        children,
        None,
    )
}
