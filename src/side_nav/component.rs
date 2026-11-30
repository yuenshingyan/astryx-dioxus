use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use super::side_nav_collapse_context::SideNavCollapseContext;
use super::{
    SideNavCollapseButton, SideNavCollapseHandle, SideNavCollapsible, SideNavControlledCollapsible,
};
use crate::utils::is_renderable::is_renderable;
use crate::{ElementSize, SizeProvider, use_app_shell_mobile};

/// Navigation rail with independently scrolling items and optional collapse.
#[component]
pub fn SideNav(
    children: Element,
    /// Landmark label used when no native `aria-label` is supplied.
    #[props(default = "Side navigation".to_owned())]
    label: String,
    #[props(default)] header: Option<Element>,
    #[props(default)] top_content: Option<Element>,
    #[props(default)] footer: Option<Element>,
    #[props(default)] footer_icons: Option<Element>,
    /// Enable collapse with `true`, or supply a configuration. Set `has_button`
    /// to `false` when placing your own `SideNavCollapseButton`.
    #[props(default, into)]
    collapsible: SideNavCollapsible,
    /// Deprecated imperative alternative for an external button. Prefer shared controlled props.
    #[props(default)]
    handle_ref: Option<Signal<Option<SideNavCollapseHandle>>>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let is_mobile = use_app_shell_mobile().is_mobile;
    let is_collapsible = !matches!(collapsible, SideNavCollapsible::Disabled) && !is_mobile;
    let config = match collapsible {
        SideNavCollapsible::Config(config) => config,
        _ => Default::default(),
    };
    let mut internal = use_signal(|| config.default_is_collapsed.unwrap_or_default());
    let is_collapsed = is_collapsible && config.is_collapsed.unwrap_or_else(|| internal());
    let on_collapsed_change = use_callback(move |next: bool| {
        if !is_collapsible || next == config.is_collapsed.unwrap_or_else(|| *internal.peek()) {
            return;
        }
        if config.is_collapsed.is_none() {
            internal.set(next);
        }
        if let Some(handler) = config.on_collapsed_change {
            handler.call(next);
        }
    });
    let state = is_collapsible.then_some(SideNavControlledCollapsible {
        is_collapsed,
        on_collapsed_change,
    });
    let mut context = use_context_provider(|| Signal::new(SideNavCollapseContext(state)));
    if context.peek().0 != state {
        context.set(SideNavCollapseContext(state));
    }
    use_legacy_collapse_handle(handle_ref, state);
    let has_button = is_collapsible && config.has_button.unwrap_or(true);

    let header = header.filter(is_renderable);
    let top_content = top_content.filter(is_renderable);
    let footer = footer.filter(is_renderable);
    let footer_icons = footer_icons.filter(is_renderable);
    let has_top = header.is_some() || top_content.is_some();
    let has_bottom = footer.is_some() || footer_icons.is_some() || has_button;
    let mut aria_label = AttributeValue::Text(label);
    let attributes = attributes
        .into_iter()
        .filter_map(|attr| match attr.name {
            "class" | "style" | "role" | "data-collapsed" => None,
            "aria-label" => {
                // Upstream spreads native naming attributes after the default.
                // Emit one label so SSR and the client use the same precedence.
                if !matches!(attr.value, AttributeValue::None) {
                    aria_label = attr.value;
                }
                None
            }
            _ => Some(attr),
        })
        .collect::<Vec<_>>();
    rsx! {
        nav { class: format!("astryx-side-nav {class}"), style, "aria-label": aria_label,
            "data-collapsed": is_collapsed.then_some("true"), ..attributes,
            if has_top {
                div { class: "astryx-side-nav__top",
                    {header}
                    if let Some(top_content) = top_content { div { {top_content} } }
                }
            }
            div { class: "astryx-side-nav__scrollable", "data-has-top": has_top.then_some("true"), "data-has-bottom": has_bottom.then_some("true"), {children} }
            if has_bottom {
                div { class: "astryx-side-nav__bottom",
                    {footer}
                    if footer_icons.is_some() || has_button {
                        div { class: "astryx-side-nav__footer-row",
                            SizeProvider { size: ElementSize::Small,
                                if has_button { SideNavCollapseButton { label: config.button_label } }
                                if let Some(icons) = footer_icons {
                                    div { class: "astryx-side-nav__footer-icons", {icons} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn use_legacy_collapse_handle(
    handle_ref: Option<Signal<Option<SideNavCollapseHandle>>>,
    state: Option<SideNavControlledCollapsible>,
) {
    let mut active_handle = use_signal(|| None::<Signal<Option<SideNavCollapseHandle>>>);
    use_effect(use_reactive(
        (&handle_ref, &state),
        move |(handle, state)| {
            if *active_handle.peek() != handle {
                if let Some(mut previous) = *active_handle.peek()
                    && let Ok(mut binding) = previous.try_write()
                {
                    *binding = None;
                }
                active_handle.set(handle);
            }
            if let Some(mut handle) = handle
                && let Ok(mut binding) = handle.try_write()
            {
                *binding = state;
            }
        },
    ));
    use_drop(move || {
        if let Some(mut handle) = *active_handle.peek()
            && let Ok(mut binding) = handle.try_write()
        {
            *binding = None;
        }
    });
}
