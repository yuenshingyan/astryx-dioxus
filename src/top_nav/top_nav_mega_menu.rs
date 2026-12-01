use dioxus::core::current_scope_id;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{FocusOptions, HtmlElement, window};

use super::top_nav_context::TopNavMegaMenuCloseContext;
use super::top_nav_render_context::{TopNavRenderMode, use_top_nav_render_mode};
use crate::popover::use_popover;
use crate::utils::is_renderable::is_renderable;

/// A group of navigation destinations with an optional featured slot.
/// Presents a desktop hover panel or an inline disclosure in drawer mode.
#[component]
pub fn TopNavMegaMenu(
    /// Visible trigger and accessible group name.
    label: String,
    /// Usually `TopNavMegaMenuItem` elements; custom content is also supported.
    #[props(default)]
    items: Option<Element>,
    /// Content beside the desktop items or below the drawer items.
    #[props(default)]
    featured: Option<Element>,
    /// Reports desktop panel state changes; visibility is managed internally.
    #[props(default)]
    on_open_change: Option<EventHandler<bool>>,
    /// Delay in milliseconds before opening a desktop hover preview.
    #[props(default = 150)]
    delay: u32,
    /// Delay in milliseconds before closing a desktop hover preview.
    #[props(default = 250)]
    hide_delay: u32,
) -> Element {
    let items = items.filter(is_renderable);
    let featured = featured.filter(is_renderable);
    match use_top_nav_render_mode() {
        TopNavRenderMode::Default => rsx! {
            DesktopMegaMenu { label, items, featured, on_open_change, delay, hide_delay }
        },
        TopNavRenderMode::Drawer => rsx! {
            DrawerMegaMenu { label, items, featured }
        },
        TopNavRenderMode::MobileBar => rsx! {},
    }
}

#[component]
fn DesktopMegaMenu(
    label: String,
    items: Option<Element>,
    featured: Option<Element>,
    on_open_change: Option<EventHandler<bool>>,
    delay: u32,
    hide_delay: u32,
) -> Element {
    let id = use_hook(|| format!("astryx-top-nav-mega-menu-{}", current_scope_id().0));
    let (is_open, request, mount_popover) = use_popover(id.clone(), None, on_open_change);
    let trigger_id = format!("{id}-trigger");
    let close_trigger_id = trigger_id.clone();
    let close_on_pick = use_callback(move |()| {
        if is_open {
            request.call(false);
            focus_trigger(&close_trigger_id);
        }
    });
    use_context_provider(|| TopNavMegaMenuCloseContext(close_on_pick));
    let hover_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        button { id: trigger_id.clone(), class: "astryx-top-nav-mega-menu__trigger", r#type: "button",
            "aria-expanded": is_open.to_string(), "aria-controls": id.clone(),
            onclick: move |_| request.call(!is_open),
            "{label}"
            Chevron {}
        }
        div { id: id.clone(), class: "astryx-top-nav-mega-menu", popover: "manual", tabindex: -1,
            role: "group", "aria-labelledby": trigger_id, "data-open": is_open.to_string(),
            "data-show-delay": delay.min(i32::MAX as u32).to_string(),
            "data-hide-delay": hide_delay.min(i32::MAX as u32).to_string(),
            style: "position-anchor:var(--_top-nav-mega-menu-anchor, --{id})",
            onmounted: move |event: MountedEvent| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(include_str!("../hooks/use_menu_hover.js"));
                let _ = eval.send(hover_id.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(next) = eval.recv::<bool>().await { request.call(next); }
                });
                mount_popover.call(event);
            },
            if let Some(items) = items { div { class: "astryx-top-nav-mega-menu__items", {items} } }
            if let Some(featured) = featured { div { class: "astryx-top-nav-mega-menu__featured", {featured} } }
        }
    }
}

fn focus_trigger(id: &str) {
    // A touch or pen pick need not have moved focus into the panel, so the
    // shared popover's conditional focus restoration does not cover every pick.
    #[cfg(target_arch = "wasm32")]
    if let Some(trigger) = window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .and_then(|element| element.dyn_into::<HtmlElement>().ok())
    {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = trigger.focus_with_options(&options);
    }
    let _ = id;
}

#[component]
fn DrawerMegaMenu(label: String, items: Option<Element>, featured: Option<Element>) -> Element {
    let id = use_hook(|| format!("astryx-top-nav-mega-menu-{}", current_scope_id().0));
    let mut expanded = use_signal(|| false);
    let is_expanded = expanded();
    rsx! {
        div { class: "astryx-top-nav-mega-menu__drawer",
            button { class: "astryx-top-nav-mega-menu__trigger", r#type: "button",
                "aria-expanded": is_expanded.to_string(), "aria-controls": id.clone(),
                onclick: move |_| expanded.set(!is_expanded),
                "{label}"
                Chevron {}
            }
            div { id, class: "astryx-top-nav-mega-menu__drawer-items",
                "aria-hidden": (!is_expanded).to_string(), inert: (!is_expanded).then_some(true),
                div { class: "astryx-top-nav-mega-menu__drawer-inner",
                    {items}
                    if let Some(featured) = featured {
                        div { class: "astryx-top-nav-mega-menu__featured", {featured} }
                    }
                }
            }
        }
    }
}

#[component]
fn Chevron() -> Element {
    rsx! {
        svg { class: "astryx-top-nav-mega-menu__chevron", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
            "aria-hidden": "true", path { d: "m6 9 6 6 6-6" }
        }
    }
}
