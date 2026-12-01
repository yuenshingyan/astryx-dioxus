use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::SideNavControlledCollapsible;
use super::side_nav_collapse_context::use_side_nav_collapse;
use crate::i18n::use_message;
use crate::link::{LinkComponentType, render_navigation_anchor_with_click, use_link_component};
use crate::utils::disabled_interaction::{cancel_disabled_click, cancel_disabled_key};
use crate::utils::is_renderable::is_renderable;
use crate::{ElementSize, SizeProvider, use_size};

/// Disclosure behavior for an item with nested destinations.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SideNavItemCollapsible {
    /// Leave the children visible in the expanded rail, without a toggle.
    #[default]
    Disabled,
    /// Let the item manage its own state, optionally notifying the caller.
    Uncontrolled {
        /// Whether the item should start collapsed.
        default_is_collapsed: bool,
        /// Receives the next state after the user toggles the disclosure.
        on_collapsed_change: Option<EventHandler<bool>>,
    },
    /// The caller owns the collapsed state and handles change requests.
    Controlled {
        /// Whether the children are currently collapsed.
        is_collapsed: bool,
        /// Requests the next state without mutating it directly.
        on_collapsed_change: EventHandler<bool>,
    },
}

impl From<bool> for SideNavItemCollapsible {
    fn from(is_enabled: bool) -> Self {
        if is_enabled {
            Self::Uncontrolled {
                default_is_collapsed: false,
                on_collapsed_change: None,
            }
        } else {
            Self::Disabled
        }
    }
}

impl From<SideNavControlledCollapsible> for SideNavItemCollapsible {
    fn from(binding: SideNavControlledCollapsible) -> Self {
        Self::Controlled {
            is_collapsed: binding.is_collapsed,
            on_collapsed_change: binding.on_collapsed_change,
        }
    }
}

#[derive(Clone, Copy)]
struct SideNavItemDepth(usize);

const ROW_CONTROL_SIZE: ElementSize = ElementSize::Small;

/// A navigation destination, action, or parent of nested destinations.
#[component]
pub fn SideNavItem(
    label: String,
    #[props(default)] href: Option<String>,
    #[props(default)] render_link: Option<LinkComponentType>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] icon: Option<Element>,
    #[props(default)] selected_icon: Option<Element>,
    /// Passive trailing content such as a badge or count.
    #[props(default)]
    end_content: Option<Element>,
    /// Separately named row controls, hidden when the rail is collapsed.
    #[props(default)]
    actions: Option<Element>,
    /// Nested destinations, indented inside their full-width rows.
    #[props(default = VNode::empty())]
    children: Element,
    /// Enable disclosure with `true` (initially expanded), or supply a collapse configuration.
    #[props(default, into)]
    collapsible: SideNavItemCollapsible,
    #[props(default)] is_selected: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let renderer = use_link_component(render_link);
    let size = use_size(size).as_str();
    let icon = selected_icon
        .filter(|icon| is_selected && is_renderable(icon))
        .or_else(|| icon.filter(is_renderable));
    let is_rail_collapsed = use_side_nav_collapse().is_some_and(|state| state.is_collapsed);
    let depth = try_consume_context::<SideNavItemDepth>().map_or(0, |depth| depth.0);
    let group_id = use_hook(|| format!("astryx-side-nav-item-{}-children", current_scope_id().0));
    let internal = use_signal(|| {
        matches!(
            collapsible,
            SideNavItemCollapsible::Uncontrolled {
                default_is_collapsed: true,
                ..
            }
        )
    });
    // Inline children belong to the expanded rail. The collapsed-rail flyout
    // will need to supply its own expanded rail context and reset the depth.
    let has_children = !is_rail_collapsed && is_renderable(&children);
    let has_toggle = has_children && !matches!(collapsible, SideNavItemCollapsible::Disabled);
    let is_closed = has_toggle
        && match collapsible {
            SideNavItemCollapsible::Controlled { is_collapsed, .. } => is_collapsed,
            _ => internal(),
        };
    let toggle = move || {
        let next = !is_closed;
        match collapsible {
            SideNavItemCollapsible::Disabled => {}
            SideNavItemCollapsible::Uncontrolled {
                on_collapsed_change,
                ..
            } => {
                let mut internal = internal;
                internal.set(next);
                if let Some(handler) = on_collapsed_change {
                    handler.call(next);
                }
            }
            SideNavItemCollapsible::Controlled {
                on_collapsed_change,
                ..
            } => on_collapsed_change.call(next),
        }
    };
    if is_rail_collapsed && icon.is_none() {
        return VNode::empty();
    }
    let href = href.filter(|href| !href.is_empty());
    let has_separate_toggle = has_toggle && (href.is_some() || onclick.is_some());
    let uses_row_toggle = has_toggle && !has_separate_toggle;
    let actions = actions.filter(|actions| !is_rail_collapsed && is_renderable(actions));
    let has_actions = actions.is_some();
    let toggle_label = has_separate_toggle.then(|| disclosure_label(&label, is_closed));
    let content = rsx! {
        if let Some(icon) = icon { span { class: "astryx-side-nav-item__icon", "aria-hidden": "true", {icon} } }
        if !is_rail_collapsed {
            span { class: "astryx-side-nav-item__label", "{label}" }
            if let Some(end_content) = end_content.filter(is_renderable) {
                span { class: "astryx-side-nav-item__end", {end_content} }
            }
            if uses_row_toggle { SideNavItemChevron { is_closed } }
        }
    };
    let mut attributes = vec![
        Attribute::new(
            "class",
            format!("astryx-side-nav-item {class}"),
            None,
            false,
        ),
        Attribute::new("data-size", size, None, false),
    ];
    if is_rail_collapsed {
        attributes.push(Attribute::new("data-rail-item", "true", None, false));
        attributes.push(Attribute::new("aria-label", label.clone(), None, false));
    }
    let style = if depth > 0 {
        format!("--_side-nav-depth:{depth};{style}")
    } else {
        style
    };
    if !style.is_empty() {
        attributes.push(Attribute::new("style", style, None, false));
    }
    if is_selected {
        attributes.push(Attribute::new("aria-current", "page", None, false));
    }
    let expanded = (!is_closed).to_string();
    if uses_row_toggle {
        attributes.push(Attribute::new(
            "aria-expanded",
            expanded.clone(),
            None,
            false,
        ));
        attributes.push(Attribute::new(
            "aria-controls",
            group_id.clone(),
            None,
            false,
        ));
    }
    let primary = if let Some(href) = href.filter(|_| !is_disabled) {
        render_navigation_anchor_with_click(href, renderer, attributes, content, None, onclick)
    } else {
        rsx! {
            button { r#type: "button", "aria-disabled": is_disabled.then_some("true"),
                onclick: move |event| {
                    if is_disabled { cancel_disabled_click(&event); }
                    else if uses_row_toggle { toggle(); }
                    else if let Some(handler) = onclick { handler.call(event); }
                },
                onkeydown: move |event| { if is_disabled { cancel_disabled_key(&event); } },
                ..attributes, {content}
            }
        }
    };
    rsx! {
        div { class: "astryx-side-nav-item-root",
            if has_separate_toggle || has_actions {
                div { class: "astryx-side-nav-item__row", "data-size": size,
                    "data-selected": is_selected.then_some("true"),
                    {primary}
                    if let Some(toggle_label) = toggle_label {
                        button { class: "astryx-side-nav-item__toggle", r#type: "button",
                            "data-size": ROW_CONTROL_SIZE.as_str(), "aria-label": toggle_label,
                            "aria-expanded": expanded, "aria-controls": group_id.clone(),
                            onclick: move |_| toggle(),
                            SideNavItemChevron { is_closed }
                        }
                    }
                    if let Some(actions) = actions {
                        span { class: "astryx-side-nav-item__actions",
                            SizeProvider { size: ROW_CONTROL_SIZE, {actions} }
                        }
                    }
                }
            } else { {primary} }
            if has_children {
                div { id: group_id, class: "astryx-side-nav-item__children", role: "group",
                    "aria-label": label, hidden: is_closed.then_some(true), inert: is_closed.then_some(true),
                    SideNavItemChildren { depth: depth + 1, {children} }
                }
            }
        }
    }
}

fn disclosure_label(label: &str, is_closed: bool) -> String {
    let (key, fallback) = if is_closed {
        ("@astryx.sideNavItem.expand", "Expand {label}")
    } else {
        ("@astryx.sideNavItem.collapse", "Collapse {label}")
    };
    use_message(key, fallback).replace("{label}", label)
}

#[component]
fn SideNavItemChildren(depth: usize, children: Element) -> Element {
    use_context_provider(|| SideNavItemDepth(depth));
    children
}

#[component]
fn SideNavItemChevron(is_closed: bool) -> Element {
    rsx! {
        svg { class: "astryx-side-nav-item__chevron", "aria-hidden": "true", "data-expanded": (!is_closed).then_some("true"),
            view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            path { d: "m6 9 6 6 6-6", stroke_linecap: "round", stroke_linejoin: "round" }
        }
    }
}
