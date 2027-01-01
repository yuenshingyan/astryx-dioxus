//! Product identity and interaction boundaries from Astryx TopNavHeading.tsx.

use dioxus::prelude::*;

use crate::link::{Link, LinkComponentType, render_navigation_anchor, use_link_component};
use crate::nav_menu::nav_menu_context::NavHeadingMenuScope;
use crate::popover::{Popover, PopoverRole, PopoverTriggerRenderProps};
use crate::theme::{TextColor, TextSize, TextWeight};
use crate::utils::is_renderable::is_renderable;
use crate::{Icon, IconSize, NavHeadingMenu, SpacingStep};

/// Identifies a product or suite in the top navigation and optionally links to it.
/// The product name is navigation text, not a heading in the page outline.
#[component]
pub fn TopNavHeading(
    /// Product name. Without it or a menu, only the logo is shown.
    #[props(default)]
    heading: Option<String>,
    /// Product logo or other leading artwork. When using links or a menu, use
    /// passive artwork here and place independent controls in `header_end_content`.
    #[props(default)]
    logo: Option<Element>,
    /// Name for a linked logo without adjacent text. Supply it for a logo-only link
    /// if the artwork does not already provide an accessible name.
    #[props(default)]
    logo_label: Option<String>,
    /// Destination for the product heading or logo.
    #[props(default)]
    heading_href: Option<String>,
    /// Text above the product name.
    #[props(default)]
    superheading: Option<String>,
    /// Independent destination for the text above the product name.
    #[props(default)]
    superheading_href: Option<String>,
    /// Text below the product name.
    #[props(default)]
    subheading: Option<String>,
    /// Independent destination for the text below the product name.
    #[props(default)]
    subheading_href: Option<String>,
    /// Trailing content when a heading or menu is present, kept outside any heading link.
    #[props(default)]
    header_end_content: Option<Element>,
    /// Rows for the product menu (typically `NavHeadingMenuItem` children, without a menu wrapper).
    /// The chevron is automatic. The row opens the menu, except for links and independent controls.
    #[props(default)]
    menu: Option<Element>,
    /// Accessible name for the chevron button. Include the visible heading in localized labels.
    #[props(default)]
    menu_trigger_label: Option<String>,
    /// Overrides the provider renderer for whole-heading, logo, and menu title links.
    #[props(default)]
    render_link: Option<LinkComponentType>,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline declarations on the root.
    #[props(default)]
    style: String,
    /// Mounted callback for the root.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Native root attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let renderer = use_link_component(render_link);
    let heading = heading.filter(|text| !text.is_empty());
    let logo_label = logo_label.filter(|label| !label.trim().is_empty());
    let heading_href = heading_href.filter(|href| !href.is_empty());
    let superheading = superheading.filter(|text| !text.is_empty());
    let subheading = subheading.filter(|text| !text.is_empty());
    // A destination on an omitted line must not split the visible product link.
    let superheading_href =
        superheading_href.filter(|href| superheading.is_some() && !href.is_empty());
    let subheading_href = subheading_href.filter(|href| subheading.is_some() && !href.is_empty());
    let menu = menu.filter(is_renderable);
    let has_menu = menu.is_some();
    let has_independent_links = superheading_href.is_some()
        || subheading_href.is_some()
        || (has_menu && heading_href.is_some());
    let mut attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| !matches!(attr.name, "class" | "style" | "href" | "onmounted"))
        .collect();
    attributes.push(Attribute::new(
        "class",
        format!("astryx-top-nav-heading {class}"),
        None,
        false,
    ));
    if !style.is_empty() {
        attributes.push(Attribute::new("style", style, None, false));
    }
    let logo = logo.filter(is_renderable);
    if heading.is_none() && !has_menu {
        let content = rsx! { if let Some(logo) = logo { span { class: "astryx-top-nav-heading__logo", {logo} } } };
        if let Some(href) = heading_href {
            if let Some(label) =
                logo_label.filter(|_| !attributes.iter().any(|attr| attr.name == "aria-label"))
            {
                attributes.push(Attribute::new("aria-label", label, None, false));
            }
            return render_navigation_anchor(href, renderer, attributes, content, onmounted);
        }
        return rsx! { div { onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } }, ..attributes, {content} } };
    }
    let logo = logo.map(|logo| {
        if let Some(href) = heading_href.clone().filter(|_| has_independent_links) {
            let mut link_attributes = vec![Attribute::new(
                "class",
                "astryx-top-nav-heading__logo",
                None,
                false,
            )];
            if let Some(label) = logo_label.or_else(|| heading.clone()) {
                link_attributes.push(Attribute::new("aria-label", label, None, false));
            }
            render_navigation_anchor(href, renderer, link_attributes, logo, None)
        } else {
            rsx! { span { class: "astryx-top-nav-heading__logo", {logo} } }
        }
    });
    let title_href = heading_href.clone().filter(|_| has_independent_links);
    let menu_title = if has_menu {
        heading
            .as_ref()
            .zip(title_href.as_ref())
            .map(|(text, href)| {
                render_navigation_anchor(
                    href.clone(),
                    renderer,
                    vec![Attribute::new(
                        "class",
                        "astryx-top-nav-heading__title",
                        None,
                        false,
                    )],
                    rsx! { "{text}" },
                    None,
                )
            })
    } else {
        None
    };
    let text_class = if has_independent_links {
        "astryx-top-nav-heading__text astryx-top-nav-heading__text--linked"
    } else {
        "astryx-top-nav-heading__text"
    };
    let content = rsx! {
        {logo}
        span { class: text_class,
            if let Some(text) = superheading {
                if let Some(href) = superheading_href {
                    Link { href, color: TextColor::SECONDARY, size: TextSize::ExtraSmall, "{text}" }
                } else { span { class: "astryx-top-nav-heading__secondary", "{text}" } }
            }
            if let Some(title) = menu_title { {title} }
            else if let Some(text) = &heading {
                if let Some(href) = title_href {
                    Link { href, color: TextColor::PRIMARY, weight: TextWeight::Semibold, "{text}" }
                } else { span { class: "astryx-top-nav-heading__title", "{text}" } }
            }
            if let Some(text) = subheading {
                if let Some(href) = subheading_href {
                    Link { href, color: TextColor::SECONDARY, size: TextSize::ExtraSmall, "{text}" }
                } else { span { class: "astryx-top-nav-heading__secondary", "{text}" } }
            }
        }
    };
    let end = header_end_content.filter(is_renderable);
    if let Some(menu) = menu {
        let trigger_label = menu_trigger_label
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| match &heading {
                Some(heading) => format!("{heading}, Open menu"),
                None => "Open navigation menu".to_owned(),
            });
        return rsx! {
            HeadingMenu { heading, trigger_label, menu, content, end, attributes, onmounted }
        };
    }
    let content = if let Some(href) = heading_href.filter(|_| !has_independent_links) {
        if end.is_none() {
            return render_navigation_anchor(href, renderer, attributes, content, onmounted);
        }
        render_navigation_anchor(
            href,
            renderer,
            vec![Attribute::new(
                "class",
                "astryx-top-nav-heading__link",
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
            if let Some(end) = end { span { class: "astryx-top-nav-heading__end", {end} } }
        }
    }
}

#[component]
fn HeadingMenu(
    heading: Option<String>,
    trigger_label: String,
    menu: Element,
    content: Element,
    end: Option<Element>,
    attributes: Vec<Attribute>,
    onmounted: Option<EventHandler<MountedEvent>>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let menu_label = heading.unwrap_or_else(|| "Navigation menu".to_owned());
    rsx! {
        Popover {
            role: PopoverRole::None,
            is_modal: false,
            has_close_button: false,
            padding: SpacingStep::One,
            class: "astryx-top-nav-heading__popover",
            is_open: is_open(),
            on_open_change: move |next| is_open.set(next),
            trigger: move |props: PopoverTriggerRenderProps| rsx! {
                div { id: props.anchor_id, class: "astryx-top-nav-heading__menu-anchor",
                    div { "data-top-nav-heading-menu": "true",
                        onmounted: move |event| {
                            if let Some(handler) = onmounted { handler.call(event); }
                        },
                        ..attributes.clone(),
                        {content.clone()}
                        button { r#type: "button", class: "astryx-top-nav-heading__chevron",
                            "aria-label": trigger_label.clone(), "aria-haspopup": "menu",
                            "aria-expanded": props.is_expanded.to_string(), "aria-controls": props.controls,
                            onclick: props.onclick,
                            Icon { icon: "chevronDown", size: IconSize::Small }
                        }
                        if let Some(end) = &end { span { class: "astryx-top-nav-heading__end", {end.clone()} } }
                    }
                }
            },
            content: rsx! {
              NavHeadingMenuScope {
                dismiss: move |()| is_open.set(false), should_close_on_select: true,
                button { r#type: "button", class: "astryx-top-nav-heading__close-menu",
                    "aria-label": "{menu_label}, Close menu", onclick: move |_| is_open.set(false),
                    "{menu_label}"
                    Icon { icon: "chevronDown", size: IconSize::Small }
                }
                NavHeadingMenu { "aria-label": "{menu_label}", tabindex: -1, "data-autofocus": "true", {menu} }
              }
            },
        }
    }
}
