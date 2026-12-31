//! Identity, link, and menu boundaries adapted from Astryx SideNavHeading.tsx.

use dioxus::prelude::*;

use super::side_nav_collapse_context::use_side_nav_collapse;
use crate::link::{Link, LinkComponentType, render_navigation_anchor, use_link_component};
use crate::nav_menu::nav_menu_context::NavHeadingMenuScope;
use crate::popover::{Popover, PopoverRole, PopoverTriggerRenderProps};
use crate::theme::{TextColor, TextSize, TextWeight};
use crate::utils::is_renderable::is_renderable;
use crate::{Icon, IconSize, NavHeadingMenu, SpacingStep};

/// Identifies a product, suite, or account in the side navigation header.
///
/// Like the upstream identity block, the title is not a document-outline heading.
#[component]
pub fn SideNavHeading(
    /// Name of the product or application.
    heading: String,
    /// Leading noninteractive product artwork. Use `header_end_content` for controls.
    #[props(default)]
    icon: Option<Element>,
    /// Destination for the product heading.
    #[props(default)]
    heading_href: Option<String>,
    /// Text above the product heading.
    #[props(default)]
    superheading: Option<String>,
    /// Independent destination for the text above the heading.
    #[props(default)]
    superheading_href: Option<String>,
    /// Text below the product heading.
    #[props(default)]
    subheading: Option<String>,
    /// Independent destination for the text below the heading.
    #[props(default)]
    subheading_href: Option<String>,
    /// Trailing content, kept outside the link and menu trigger and hidden in a collapsed rail.
    #[props(default)]
    header_end_content: Option<Element>,
    /// Rows for the product menu (typically `NavHeadingMenuItem` children, without a menu wrapper).
    #[props(default)]
    menu: Option<Element>,
    /// Accessible name for the chevron button. Include the visible heading in localized labels.
    #[props(default)]
    menu_trigger_label: Option<String>,
    /// Overrides the provider renderer for whole-heading, leading icon, and menu title links.
    #[props(default)]
    render_link: Option<LinkComponentType>,
    /// Classes on the root.
    #[props(default)]
    class: String,
    /// Inline declarations on the root.
    #[props(default)]
    style: String,
    /// Mounted callback on the root.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Native attributes on the root.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let renderer = use_link_component(render_link);
    let is_rail_collapsed = use_side_nav_collapse().is_some_and(|state| state.is_collapsed);
    let icon = icon.filter(is_renderable);
    if is_rail_collapsed && icon.is_none() {
        return VNode::empty();
    }
    // Upstream treats empty hrefs as absent. Leave nonempty values untouched for
    // the shared destination policy and the caller's router.
    let heading_href = heading_href.filter(|href| !href.is_empty());
    let superheading_href = superheading_href.filter(|href| !href.is_empty());
    let subheading_href = subheading_href.filter(|href| !href.is_empty());
    let menu = menu.filter(is_renderable);
    let has_menu = menu.is_some();
    let is_whole_link = !has_menu
        && heading_href.is_some()
        && superheading_href.is_none()
        && subheading_href.is_none();
    let end = header_end_content.filter(is_renderable);
    let mut attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| !matches!(attr.name, "class" | "style" | "href" | "onmounted"))
        .collect();
    attributes.push(Attribute::new(
        "class",
        format!("astryx-side-nav-heading {class}"),
        None,
        false,
    ));
    if !style.is_empty() {
        attributes.push(Attribute::new("style", style, None, false));
    }
    if is_rail_collapsed && !has_menu {
        let content = rsx! { span { class: "astryx-side-nav-heading__icon", {icon} } };
        if let Some(href) = heading_href {
            attributes.push(Attribute::new("aria-label", heading, None, false));
            return render_navigation_anchor(href, renderer, attributes, content, onmounted);
        }
        return rsx! {
            div { onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } }, ..attributes, {content} }
        };
    }
    let icon = icon.map(|icon| {
        if let Some(href) = heading_href.clone().filter(|_| !is_whole_link) {
            render_navigation_anchor(
                href,
                renderer,
                vec![
                    Attribute::new("class", "astryx-side-nav-heading__icon", None, false),
                    Attribute::new("aria-label", heading.clone(), None, false),
                ],
                icon,
                None,
            )
        } else {
            rsx! { span { class: "astryx-side-nav-heading__icon", {icon} } }
        }
    });
    let title_href = heading_href.clone().filter(|_| !is_whole_link);
    let menu_title = if has_menu {
        title_href.clone().map(|href| {
            render_navigation_anchor(
                href,
                renderer,
                vec![Attribute::new(
                    "class",
                    "astryx-side-nav-heading__title astryx-side-nav-heading__menu-title-link",
                    None,
                    false,
                )],
                rsx! { "{heading}" },
                None,
            )
        })
    } else {
        None
    };
    let content = rsx! {
        {icon}
        span { class: "astryx-side-nav-heading__text",
            if let Some(text) = superheading.filter(|text| !text.is_empty()) {
                if let Some(href) = superheading_href {
                    Link { href, color: TextColor::SECONDARY, size: TextSize::ExtraSmall, "{text}" }
                } else { span { class: "astryx-side-nav-heading__secondary", "{text}" } }
            }
            if let Some(title) = menu_title { {title} }
            else if let Some(href) = title_href {
                Link { href, color: TextColor::PRIMARY, weight: TextWeight::Semibold, "{heading}" }
            } else { span { class: "astryx-side-nav-heading__title", "{heading}" } }
            if let Some(text) = subheading.filter(|text| !text.is_empty()) {
                if let Some(href) = subheading_href {
                    Link { href, color: TextColor::SECONDARY, size: TextSize::ExtraSmall, "{text}" }
                } else { span { class: "astryx-side-nav-heading__secondary", "{text}" } }
            }
        }
    };
    if let Some(menu) = menu {
        let trigger_label = menu_trigger_label
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| format!("{heading}, Open menu"));
        return rsx! {
            HeadingMenu { heading, trigger_label, menu, content, end, attributes, onmounted }
        };
    }
    let content = if let Some(href) = heading_href.filter(|_| is_whole_link) {
        if end.is_none() {
            return render_navigation_anchor(href, renderer, attributes, content, onmounted);
        }
        render_navigation_anchor(
            href,
            renderer,
            vec![Attribute::new(
                "class",
                "astryx-side-nav-heading__link",
                None,
                false,
            )],
            content,
            None,
        )
    } else {
        content
    };
    rsx! {
        div { onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } }, ..attributes,
            {content}
            if let Some(end) = end { span { class: "astryx-side-nav-heading__end", {end} } }
        }
    }
}

#[component]
fn HeadingMenu(
    heading: String,
    trigger_label: String,
    menu: Element,
    content: Element,
    end: Option<Element>,
    attributes: Vec<Attribute>,
    onmounted: Option<EventHandler<MountedEvent>>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let should_close_on_select = use_side_nav_collapse().is_some_and(|state| state.is_collapsed);
    rsx! {
        Popover {
            role: PopoverRole::None,
            is_modal: false,
            has_close_button: false,
            padding: SpacingStep::One,
            class: "astryx-side-nav-heading__popover",
            is_open: is_open(),
            on_open_change: move |next| is_open.set(next),
            trigger: move |props: PopoverTriggerRenderProps| rsx! {
                div { id: props.anchor_id, class: "astryx-side-nav-heading__menu-anchor",
                    div { "data-has-menu": "true",
                        onmounted: move |event| {
                            if let Some(handler) = onmounted { handler.call(event); }
                        },
                        ..attributes.clone(),
                        {content.clone()}
                        if let Some(end) = &end { span { class: "astryx-side-nav-heading__end", {end.clone()} } }
                        button { r#type: "button", class: "astryx-side-nav-heading__chevron",
                            "aria-label": trigger_label.clone(), "aria-haspopup": "menu",
                            "aria-expanded": props.is_expanded.to_string(), "aria-controls": props.controls,
                            onclick: props.onclick,
                            Icon { icon: "chevronDown", size: IconSize::Small }
                        }
                    }
                }
            },
            content: rsx! {
              NavHeadingMenuScope {
                dismiss: move |()| is_open.set(false), should_close_on_select,
                button { r#type: "button", class: "astryx-side-nav-heading__close-menu",
                    "aria-label": "{heading}, Close menu", onclick: move |_| is_open.set(false),
                    "{heading}"
                    Icon { icon: "chevronDown", size: IconSize::Small }
                }
                NavHeadingMenu { "aria-label": "{heading}", tabindex: -1, "data-autofocus": "true", {menu} }
              }
            },
        }
    }
}
