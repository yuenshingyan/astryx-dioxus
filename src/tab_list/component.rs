#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::core::current_scope_id;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

#[cfg(target_arch = "wasm32")]
use super::overflow::TabOverflow;
use super::tab_list_context::{TabListContext, TabListState};
use super::{TabListLayout, TabListOverflow};
#[cfg(target_arch = "wasm32")]
use crate::hooks::use_list_focus::{CompositeListFocus, CompositeListKind};
use crate::{ElementSize, Icon, IconSize, SizeProvider, use_size};

/// The semantics of a horizontal tab strip.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TabListMode {
    /// Use a navigation landmark unless an explicit role is supplied.
    #[default]
    Navigation,
    /// Use the tabs pattern when no explicit role is supplied.
    Panels,
}

/// A controlled strip of tabs. Defaults to a navigation landmark.
///
/// Set `role` to `tablist` to switch panels in place. In that pattern, supply
/// only tabs, link each with `TabMode::Panel`, and render the panels separately.
/// Other explicit roles are passed through and retain navigation behavior.
/// `mode` is supported for callers that used it before `role` was added.
#[component]
pub fn TabList(
    value: String,
    on_change: EventHandler<String>,
    children: Element,
    #[props(default)] mode: TabListMode,
    #[props(default = "Tabs".to_owned())] label: String,
    #[props(default)] size: Option<ElementSize>,
    #[props(default, into)] layout: TabListLayout,
    #[props(default)] has_divider: bool,
    #[props(default)] is_full_bleed: bool,
    #[props(default)] role: Option<String>,
    #[props(default, into)] overflow: TabListOverflow,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let role = role.filter(|role| !role.trim().is_empty());
    let is_panel_list = role
        .as_deref()
        .map_or(mode == TabListMode::Panels, |role| role == "tablist");
    let state = TabListState {
        value,
        on_change,
        is_panel_list,
    };
    let mut context = use_context_provider(|| TabListContext(Signal::new(state.clone())));
    if *context.0.peek() != state {
        context.0.set(state);
    }
    let size = use_size(size);
    let owner = use_hook(|| format!("astryx-tab-list-{}", current_scope_id().0));
    #[cfg(target_arch = "wasm32")]
    let mount = use_tab_list_browser();
    #[cfg(not(target_arch = "wasm32"))]
    let mount = |_: MountedEvent| ();
    let class = format!("astryx-tab-list {class}");
    let fill = (layout == TabListLayout::Fill).then_some("fill");
    let divider = has_divider.then_some("true");
    let full_bleed = is_full_bleed.then_some("true");
    let is_scrollable = overflow != TabListOverflow::Visible;
    let scroll = is_scrollable.then_some("true");
    let strip = rsx! {
        div { class: "astryx-tab-strip",
            role: is_panel_list.then_some("tablist"),
            "aria-label": is_panel_list.then(|| label.clone()),
            "data-astryx-tab-list-owner": is_panel_list.then(|| owner.clone()),
            SizeProvider { size, {children} }
        }
        if is_scrollable {
            button { class: "astryx-tab-scroll-button", "data-scroll-edge": "left", r#type: "button", tabindex: -1, "aria-hidden": "true",
                Icon { icon: "chevronLeft", size: IconSize::Small }
            }
            button { class: "astryx-tab-scroll-button", "data-scroll-edge": "right", r#type: "button", tabindex: -1, "aria-hidden": "true",
                Icon { icon: "chevronRight", size: IconSize::Small }
            }
        }
    };
    if is_panel_list {
        rsx! { div { class, style, "data-size": size.as_str(), "data-layout": fill,
            "data-divider": divider, "data-full-bleed": full_bleed, "data-scroll": scroll,
            onmounted: mount, {strip}
        } }
    } else {
        rsx! { nav { class, style, role, "aria-label": label, "data-astryx-tab-list-owner": owner,
            "data-size": size.as_str(), "data-layout": fill, "data-divider": divider,
            "data-full-bleed": full_bleed, "data-scroll": scroll,
            onmounted: mount, {strip}
        } }
    }
}

#[cfg(target_arch = "wasm32")]
fn use_tab_list_browser() -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = binding.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    use_callback(move |event: MountedEvent| {
        binding.borrow_mut().take();
        if let Some(root) = event.data().downcast::<DomElement>()
            && let Ok(Some(strip)) = root.query_selector(":scope > .astryx-tab-strip")
        {
            let widget = if root.has_attribute("data-astryx-tab-list-owner") {
                root
            } else {
                &strip
            };
            *binding.borrow_mut() = Some((
                CompositeListFocus::attach(widget, CompositeListKind::Tabs),
                TabOverflow::attach(root, widget, &strip),
            ));
        }
    })
}
