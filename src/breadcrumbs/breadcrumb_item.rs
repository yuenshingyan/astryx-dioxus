//! Non-menu breadcrumb item adapted from Astryx Breadcrumbs/BreadcrumbItem.tsx.

use dioxus::core::{DynamicNode, TemplateNode, current_scope_id};
use dioxus::prelude::*;

use super::component::BreadcrumbContext;
use crate::link::{LinkComponentType, render_navigation_anchor_with_click, use_link_component};
use crate::utils::is_renderable::is_renderable;

/// One item in a breadcrumb ordered list. The current page is not interactive.
#[component]
pub fn BreadcrumbItem(
    /// Label content, optionally including rich text.
    children: Element,
    /// Navigation destination for a non-current item.
    #[props(default)]
    href: Option<String>,
    /// Activation handler for a non-current item, with or without a destination.
    #[props(default)]
    on_click: Option<EventHandler<MouseEvent>>,
    /// Explicitly select or exclude this item as current; omitted enables last-item detection.
    #[props(default)]
    is_current: Option<bool>,
    /// Artwork before the label.
    #[props(default)]
    start_icon: Option<Element>,
    /// Override the link renderer supplied by LinkProvider.
    #[props(default)]
    render_link: Option<LinkComponentType>,
    /// Caller classes on the list item.
    #[props(default)]
    class: String,
    /// Caller inline declarations on the list item.
    #[props(default)]
    style: String,
    /// Mounted callback for the native list item.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Native attributes and events on the list item.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    const MARKER: &str = "data-astryx-breadcrumb-item";
    let id = format!("breadcrumb-item-{}", current_scope_id().0);
    let renderer = use_link_component(render_link);
    let settings = try_consume_context::<BreadcrumbContext>()
        .map(|context| (context.0)())
        .unwrap_or_default();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    let content = rsx! {
        if let Some(icon) = start_icon.filter(is_renderable) {
            span { class: "astryx-breadcrumb-item__icon", {icon} }
        }
        {children}
    };
    let state = match is_current {
        Some(true) => "current",
        Some(false) => "excluded",
        None => "auto",
    };
    let label = if is_current == Some(true) || (href.is_none() && on_click.is_none()) {
        rsx! { span { class: "astryx-breadcrumb-item__content", "aria-current": (is_current == Some(true)).then_some("page"), {content} } }
    } else if let Some(href) = href {
        render_navigation_anchor_with_click(
            href,
            renderer,
            vec![Attribute::new(
                "class",
                "astryx-breadcrumb-item__content astryx-breadcrumb-item__link",
                None,
                false,
            )],
            content,
            None,
            on_click,
        )
    } else {
        rsx! { button { r#type: "button", class: "astryx-breadcrumb-item__content astryx-breadcrumb-item__link", onclick: on_click.unwrap_or_default(), {content} } }
    };
    let separator = settings.separator.filter(|node| !is_slash_separator(node));
    let mount_id = id.clone();
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class" | "style" | MARKER | "data-current" | "data-variant" | "onmounted"
            )
        })
        .collect();
    rsx! {
        li { class: "astryx-breadcrumb-item {class}", style: (!style.is_empty()).then_some(style),
            "data-astryx-breadcrumb-item": id, "data-current": state, "data-variant": settings.variant.as_str(),
            onmounted: move |event| {
                if let Some(previous) = *controller.peek() { let _ = previous.send(false); }
                let eval = document::eval(include_str!("breadcrumb_current.js"));
                let _ = eval.send(mount_id.clone());
                controller.set(Some(eval));
                if let Some(callback) = onmounted { callback.call(event); }
            },
            ..attributes,
            span { class: "astryx-breadcrumb-item__separator", "aria-hidden": "true",
                if let Some(separator) = separator { {separator} }
                else { span { class: "astryx-breadcrumb-item__slash", "/" } }
            }
            {label}
        }
    }
}

fn is_slash_separator(separator: &Element) -> bool {
    let Ok(node) = separator else {
        return false;
    };
    // The pinned separator mirrors bare slash text, not custom nodes that render a slash.
    match node.template.roots {
        [TemplateNode::Text { text: "/" }] => true,
        [TemplateNode::Dynamic { .. }] => {
            matches!(node.dynamic_root(0), Some(DynamicNode::Text(text)) if text.value == "/")
        }
        _ => false,
    }
}
