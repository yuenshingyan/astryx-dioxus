use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use super::top_nav_context::{TopNavMegaMenuCloseContext, pick_closes};
use super::top_nav_render_context::{TopNavRenderMode, use_top_nav_render_mode};
use crate::app_shell::AppShellMobileContext;
use crate::link::{LinkComponentType, render_navigation_anchor_with_click, use_link_component};
use crate::utils::is_renderable::is_renderable;

/// A desktop mega-menu tile or compact drawer row.
/// Desktop tiles without a destination or action are static.
#[component]
pub fn TopNavMegaMenuItem(
    /// Primary item text.
    title: String,
    /// Supporting text beneath the title.
    #[props(default)]
    description: Option<String>,
    /// Caller-supplied artwork.
    #[props(default)]
    icon: Option<Element>,
    /// Link destination, if the tile navigates.
    #[props(default)]
    href: Option<String>,
    /// Optional activation callback, including for link tiles.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Close the desktop panel and return focus on keyboard, touch, or pen activation.
    /// Mouse picks leave the panel open. Set false for results shown in place.
    /// Drawer rows use the surrounding AppShell's drawer dismissal instead.
    #[props(default = true)]
    has_close_on_select: bool,
    /// Overrides the nearest LinkProvider for link tiles.
    #[props(default)]
    render_link: Option<LinkComponentType>,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline root declarations.
    #[props(default)]
    style: Option<String>,
    /// Mounted callback for the selected root element.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Native root attributes, including caller-managed tabindex.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let is_drawer = use_top_nav_render_mode() == TopNavRenderMode::Drawer;
    let renderer = use_link_component(render_link);
    let close_panel = try_consume_context::<TopNavMegaMenuCloseContext>();
    let mobile_shell = try_consume_context::<AppShellMobileContext>();
    let href = href.filter(|href| !href.is_empty());
    let is_link = href.is_some();
    let activate = move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if is_drawer {
            // Modified link clicks that keep the browser's default behavior
            // open elsewhere and need not dismiss the current drawer.
            if is_link
                && event.default_action_enabled()
                && (!event.modifiers().is_empty()
                    || event
                        .trigger_button()
                        .is_some_and(|button| button != MouseButton::Primary))
            {
                return;
            }
            if let Some(AppShellMobileContext(state)) = mobile_shell {
                let toggle = {
                    let state = state.peek();
                    state.toggle_mobile_nav.filter(|_| state.is_mobile_nav_open)
                };
                if let Some(toggle) = toggle {
                    toggle.call(());
                }
            }
        } else if has_close_on_select
            && pick_closes(&event)
            && let Some(TopNavMegaMenuCloseContext(close)) = close_panel
        {
            close.call(());
        }
    };
    let content = rsx! {
        if let Some(icon) = icon.filter(is_renderable) {
            span { class: "astryx-top-nav-mega-menu-item__icon", {icon} }
        }
        span { class: "astryx-top-nav-mega-menu-item__content",
            span { class: "astryx-top-nav-mega-menu-item__title", "{title}" }
            if let Some(description) = description.filter(|text| !text.is_empty()) {
                span { class: "astryx-top-nav-mega-menu-item__description", "{description}" }
            }
        }
    };
    let mut attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attribute| {
            !matches!(
                attribute.name,
                "class" | "style" | "href" | "type" | "onclick" | "onmounted"
            )
        })
        .collect();
    let mode_class = if is_drawer {
        " astryx-top-nav-mega-menu-item--drawer"
    } else {
        ""
    };
    attributes.push(Attribute::new(
        "class",
        format!("astryx-top-nav-mega-menu-item {class}{mode_class}"),
        None,
        false,
    ));
    if let Some(style) = style {
        attributes.push(Attribute::new("style", style, None, false));
    }
    if let Some(href) = href {
        return render_navigation_anchor_with_click(
            href,
            renderer,
            attributes,
            content,
            onmounted,
            Some(EventHandler::new(activate)),
        );
    }
    if onclick.is_some() || is_drawer {
        return rsx! { button { r#type: "button", onclick: activate, onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } }, ..attributes, {content} } };
    }
    rsx! { div { onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } }, ..attributes, {content} } }
}
