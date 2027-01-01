use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use crate::utils::disabled_interaction::{cancel_disabled_click, cancel_disabled_key};
use crate::utils::safe_url::is_safe_url;

use super::link_context::LinkContext;
use super::types::{LinkComponentType, LinkRenderProps, LinkRouterDestinationValue, is_to};

/// Resolves a raw renderer before the nearest provider. `None` means native.
/// Use [`use_safe_link_component`] to render destinations supplied to a shared component.
pub fn use_link_component(component: Option<LinkComponentType>) -> Option<LinkComponentType> {
    let inherited = try_consume_context::<LinkContext>().map(|context| (context.0)());
    component.or(inherited)
}

/// A choice of native anchor or application renderer, with checked rendering.
/// Equality follows the chosen callback's identity (or the native anchor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkComponent {
    /// A native anchor, even under a provider. Use for downloads or out-of-app links.
    Native,
    /// An application-supplied renderer, independent of any particular router.
    Custom(LinkComponentType),
}

/// Resolves the explicit choice, nearest provider, or native anchor, in that order.
/// Render with [`LinkComponent::render`] to check both destinations before handoff.
pub fn use_safe_link_component(component: Option<LinkComponent>) -> LinkComponent {
    component.unwrap_or_else(|| {
        use_link_component(None).map_or(LinkComponent::Native, LinkComponent::Custom)
    })
}

impl LinkComponent {
    /// Renders an anchor without a destination if either `href` or `to` is rejected.
    /// Accepted custom links can read the original destinations through `props.href`
    /// and [`LinkRenderProps::to`]; `to` is never emitted on a native anchor.
    pub fn render(self, mut props: LinkRenderProps) -> Element {
        let is_safe = has_safe_destinations(props.href.as_deref(), &props.attributes);
        // The explicit href field is authoritative; spread attributes must not override it.
        props
            .attributes
            .retain(|attribute| !attribute.name.eq_ignore_ascii_case("href"));
        if is_safe && let Self::Custom(renderer) = self {
            return renderer.call(props);
        }
        props.attributes.retain(|attribute| !is_to(attribute.name));
        rsx! {
            a {
                href: props.href.filter(|_| is_safe), target: props.target, rel: props.rel,
                onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
                ..props.attributes, {props.children}
            }
        }
    }
}

// Keep the existing callback type and identity for custom renderers. Native
// selection can therefore also reset a provider without changing its props API.
impl From<LinkComponent> for LinkComponentType {
    fn from(component: LinkComponent) -> Self {
        match component {
            LinkComponent::Custom(renderer) => renderer,
            LinkComponent::Native => Self::new(|props| LinkComponent::Native.render(props)),
        }
    }
}

/// The common handoff for controls that preserve the legacy callback API.
/// Validation happens before a router can observe either destination.
pub(crate) fn render_checked_link(renderer: LinkComponentType, props: LinkRenderProps) -> Element {
    LinkComponent::Custom(renderer).render(props)
}

pub(crate) fn has_safe_destinations(href: Option<&str>, attributes: &[Attribute]) -> bool {
    href.is_none_or(is_safe_url)
        && attributes
            .iter()
            .filter(|attribute| is_to(attribute.name))
            .all(|attribute| match &attribute.value {
                AttributeValue::Text(to) => is_safe_url(to),
                AttributeValue::None => true,
                AttributeValue::Any(value) => value
                    .as_any()
                    .downcast_ref::<LinkRouterDestinationValue>()
                    .is_some_and(LinkRouterDestinationValue::is_safe),
                _ => false,
            })
}

/// Remove router-only metadata and resolve the checked native destination.
pub(crate) fn prepare_native_link(
    href: Option<String>,
    attributes: &mut Vec<Attribute>,
) -> Option<String> {
    let is_safe = has_safe_destinations(href.as_deref(), attributes);
    attributes
        .retain(|attribute| !is_to(attribute.name) && !attribute.name.eq_ignore_ascii_case("href"));
    href.filter(|_| is_safe)
}

/// Renders a navigation heading anchor without the inline Link treatment.
pub(crate) fn render_navigation_anchor(
    href: String,
    renderer: Option<LinkComponentType>,
    attributes: Vec<Attribute>,
    children: Element,
    onmounted: Option<EventHandler<MountedEvent>>,
) -> Element {
    render_navigation_anchor_with_click(href, renderer, attributes, children, onmounted, None)
}

pub(crate) fn render_navigation_anchor_with_click(
    href: String,
    renderer: Option<LinkComponentType>,
    mut attributes: Vec<Attribute>,
    children: Element,
    onmounted: Option<EventHandler<MountedEvent>>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let is_safe = has_safe_destinations(Some(&href), &attributes);
    if let Some(renderer) = renderer.filter(|_| is_safe) {
        return render_checked_link(
            renderer,
            LinkRenderProps {
                href: Some(href),
                target: None,
                rel: None,
                attributes,
                children,
                onclick: onclick.unwrap_or_default(),
                onkeydown: EventHandler::default(),
                onmounted: onmounted.unwrap_or_default(),
            },
        );
    }
    attributes
        .retain(|attribute| !is_to(attribute.name) && !attribute.name.eq_ignore_ascii_case("href"));
    rsx! {
        a { href: is_safe.then_some(href), role: (!is_safe).then_some("link"),
            tabindex: (!is_safe).then_some("0"), "aria-disabled": (!is_safe).then_some("true"),
            onclick: move |event| {
                if !is_safe { cancel_disabled_click(&event); }
                else if let Some(handler) = onclick { handler.call(event); }
            },
            onkeydown: move |event| { if !is_safe { cancel_disabled_key(&event); } },
            onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } },
            ..attributes, {children}
        }
    }
}
