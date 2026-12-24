use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::SideNavControlledCollapsible;
use super::side_nav_collapse_context::{SideNavCollapseContext, use_side_nav_collapse};
use crate::i18n::use_message;
use crate::link::{LinkComponentType, render_navigation_anchor_with_click, use_link_component};
use crate::utils::disabled_interaction::{cancel_disabled_click, cancel_disabled_key};
use crate::utils::is_renderable::is_renderable;
use crate::{
    ElementSize, Icon, IconSize, LayerPlacement, Popover, PopoverAlignment,
    PopoverTriggerRenderProps, SizeProvider,
};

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
    let size = size.unwrap_or(ElementSize::Medium).as_str();
    let has_rail_icon = icon.as_ref().is_some_and(is_renderable);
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
    let has_children = is_renderable(&children);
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
    if is_rail_collapsed && !has_rail_icon {
        return VNode::empty();
    }
    if is_rail_collapsed && has_children {
        return rsx! {
            SideNavItemRail {
                label, icon, size, class, style, is_selected, is_disabled, children,
            }
        };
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
            if uses_row_toggle { SideNavItemChevron { is_closed, is_in_row: true } }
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
                    "data-disabled": is_disabled.then_some("true"),
                    "data-has-actions": has_actions.then_some("true"),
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
                    "aria-label": label, "aria-hidden": is_closed.to_string(),
                    "data-collapsed": is_closed.then_some("true"), inert: is_closed.then_some(true),
                    div { class: "astryx-side-nav-item__children-inner",
                        SideNavItemChildren { depth: depth + 1, {children} }
                    }
                }
            }
        }
    }
}

// The pinned SideNavItem owns its rail flyout inline; keep it with that owner.
#[component]
fn SideNavItemRail(
    label: String,
    icon: Option<Element>,
    size: String,
    class: String,
    style: String,
    is_selected: bool,
    is_disabled: bool,
    children: Element,
) -> Element {
    let mut is_open = use_signal(|| false);
    let request = use_callback(move |next: bool| {
        if !next || !is_disabled {
            is_open.set(next);
        }
    });
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let submenu_label = use_message("@astryx.sideNavItem.submenuLabel", "{label} submenu")
        .replace("{label}", &label);
    let title = label.clone();
    rsx! {
        div { class: "astryx-side-nav-item-root",
            Popover {
                label: submenu_label,
                is_open: is_open(),
                on_open_change: move |next| request.call(next),
                is_enabled: !is_disabled,
                placement: LayerPlacement::End,
                alignment: PopoverAlignment::Start,
                has_close_button: false,
                class: "astryx-side-nav-item__flyout-layer",
                style: "--_popover-padding:0px;",
                trigger: move |binding: PopoverTriggerRenderProps| {
                    let panel_id = binding.controls.clone();
                    let icon = icon.clone();
                    let label = label.clone();
                    let size = size.clone();
                    let style = style.clone();
                    rsx! {
                        button {
                            id: binding.anchor_id,
                            class: "astryx-side-nav-item {class}", style,
                            r#type: "button", "data-size": size, "data-rail-item": "true",
                            "aria-label": label,
                            "aria-current": is_selected.then_some("page"),
                            "aria-disabled": is_disabled.then_some("true"),
                            "aria-expanded": binding.is_expanded.to_string(),
                            "aria-controls": binding.controls,
                            onclick: move |event| {
                                if is_disabled { cancel_disabled_click(&event); }
                                else { binding.onclick.call(event); }
                            },
                            onkeydown: move |event| {
                                if is_disabled { cancel_disabled_key(&event); }
                            },
                            onmounted: move |_| {
                                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                                // Configure only this consumer. The shared bridge still receives
                                // its original string ID; other consumers retain their defaults.
                                let mut eval = document::eval(&format!(
                                    "{{ const id = await dioxus.recv(); const panel = document.getElementById(id); if (panel) {{ panel.dataset.showDelay = '150'; panel.dataset.hideDelay = '200'; panel.dataset.clickGuardMs = '0'; }} }}\n{}",
                                    include_str!("../hooks/use_menu_hover.js"),
                                ));
                                let _ = eval.send(panel_id.clone());
                                let _ = eval.send(panel_id.clone());
                                controller.set(Some(eval));
                                spawn(async move {
                                    while let Ok(next) = eval.recv::<bool>().await { request.call(next); }
                                });
                            },
                            span { class: "astryx-side-nav-item__icon", "aria-hidden": "true", {icon} }
                        }
                    }
                },
                content: rsx! {
                    div { class: "astryx-side-nav-item__flyout", onclick: move |_| request.call(false),
                        div { class: "astryx-side-nav-item__flyout-header", "{title}" }
                        SideNavItemFlyoutChildren { {children} }
                    }
                },
            }
        }
    }
}

#[component]
fn SideNavItemFlyoutChildren(children: Element) -> Element {
    // A flyout is a fresh list, not another collapsed rail or indent level.
    use_context_provider(|| Signal::new(SideNavCollapseContext(None)));
    use_context_provider(|| SideNavItemDepth(0));
    children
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
fn SideNavItemChevron(is_closed: bool, #[props(default)] is_in_row: bool) -> Element {
    rsx! {
        span { class: "astryx-side-nav-item__chevron", "aria-hidden": "true",
            "data-expanded": (!is_closed).then_some("true"),
            "data-in-row": is_in_row.then_some("true"),
            Icon { icon: "chevronDown", size: IconSize::Small, color: "inherit",
                style: "font-size:inherit;width:1em;height:1em" }
        }
    }
}
