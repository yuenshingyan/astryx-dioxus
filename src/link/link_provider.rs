use dioxus::prelude::*;

use super::link_context::LinkContext;
use super::types::LinkComponentType;

/// Supplies the default router-aware link component without adding a DOM wrapper.
///
/// The nearest provider wins; an explicit control renderer takes precedence.
/// Pass [`LinkComponent::Native`](crate::LinkComponent::Native) to reset a subtree
/// to anchors, including inside another provider. Disabled Link controls bypass
/// the renderer. Accepted destinations retain their original text; custom
/// adapters read a text route or href fallback with
/// [`LinkRenderProps::to`](crate::LinkRenderProps::to), or retain an application's
/// typed route with [`LinkRouterDestinationValue`](crate::LinkRouterDestinationValue).
/// The existing `href` prop remains the canonical native URL; typed route
/// objects travel through `to` without serialization or prop-type changes.
///
/// Adapters must forward root attributes, mounted/keyboard/click handlers and
/// children. Run the caller's click handler before intercepting an unmodified
/// primary click; honor cancellation, targets and downloads.
#[component]
pub fn LinkProvider(
    /// Application renderer or the native-anchor choice.
    #[props(into)]
    component: LinkComponentType,
    /// The subtree receiving the default renderer, without a wrapper element.
    children: Element,
) -> Element {
    let mut context = use_context_provider(|| LinkContext(Signal::new(component)));
    if *context.0.peek() != component {
        context.0.set(component);
    }
    children
}

/// Compatibility spelling of LinkProvider with the provisional `render` prop.
/// New code should use `LinkProvider { component: ... }`.
#[component]
pub fn ButtonLinkProvider(#[props(into)] render: LinkComponentType, children: Element) -> Element {
    rsx! { LinkProvider { component: render, {children} } }
}
