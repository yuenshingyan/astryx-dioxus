use dioxus::core::{DynamicNode, TemplateNode, VNode};
use dioxus::prelude::*;

use super::use_hover_card::{DEFAULT_DELAY, DEFAULT_HIDE_DELAY, HoverCardOptions, use_hover_card};
use crate::LayerPlacement;

/// Dashed underline policy. Element triggers always keep their own styling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverCardIndication {
    /// Underline text triggers.
    #[default]
    Auto,
    /// Underline text triggers.
    Yes,
    /// Do not underline the trigger.
    No,
}

impl From<bool> for HoverCardIndication {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

/// An anchored, supplementary rich preview. For trigger policies and initial
/// visibility, use [`HoverCardWithOptions`].
#[component]
pub fn HoverCard(
    children: Element,
    content: Element,
    #[props(default)] label: Option<String>,
    #[props(default)] placement: LayerPlacement,
    #[props(default = DEFAULT_DELAY)] delay: u32,
    #[props(default = DEFAULT_HIDE_DELAY)] hide_delay: u32,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
) -> Element {
    render_hover_card(
        children,
        content,
        HoverCardOptions {
            label,
            placement,
            delay,
            hide_delay,
            on_open_change,
            ..Default::default()
        },
        HoverCardIndication::Auto,
    )
}

/// A [`HoverCard`] whose visibility is owned by the caller.
///
/// Hover and focus do not emit requests. Escape from the trigger or card and
/// outside clicks request closure; only a caller update to `is_open` hides it.
#[component]
pub fn ControlledHoverCard(
    children: Element,
    content: Element,
    #[props(default)] label: Option<String>,
    #[props(default)] placement: LayerPlacement,
    is_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
) -> Element {
    render_hover_card(
        children,
        content,
        HoverCardOptions {
            label,
            placement,
            is_open: Some(is_open),
            on_open_change,
            ..Default::default()
        },
        HoverCardIndication::Auto,
    )
}

/// A rich preview with configurable positioning, trigger policies and open state.
///
/// Prefer a block context. A card inside a paragraph, heading or link is hosted
/// outside that ancestor. Chromium cannot anchor to triggers in SVG foreignObject.
#[component]
pub fn HoverCardWithOptions(
    children: Element,
    content: Element,
    #[props(default)] options: HoverCardOptions,
    #[props(default, into)] has_hover_indication: HoverCardIndication,
) -> Element {
    render_hover_card(children, content, options, has_hover_indication)
}

fn render_hover_card(
    children: Element,
    content: Element,
    options: HoverCardOptions,
    indication: HoverCardIndication,
) -> Element {
    let is_text = children.as_ref().is_ok_and(is_text_only);
    let card = use_hover_card(options);
    rsx! {
        span {
            id: card.trigger_id.clone(),
            class: "astryx-hover-card__anchor",
            "data-hover-text": is_text.then_some("true"),
            "data-hover-indication": (is_text && indication != HoverCardIndication::No).then_some("true"),
            tabindex: is_text.then_some(0),
            {children}
        }
        {card.render_wrapped(content)}
    }
}

fn is_text_only(node: &VNode) -> bool {
    let mut has_text = false;
    let has_element = visit_roots(node, &mut has_text);
    has_text && !has_element
}

// Dioxus represents scalar RSX interpolation as VText and absent children as
// placeholders. Recurse through fragments, but don't inspect a child's component.
fn visit_roots(node: &VNode, has_text: &mut bool) -> bool {
    node.template.roots.iter().any(|root| match root {
        TemplateNode::Text { .. } => {
            *has_text = true;
            false
        }
        TemplateNode::Element { .. } => true,
        TemplateNode::Dynamic { id } => match node.dynamic_root(*id) {
            Some(DynamicNode::Text(_)) => {
                *has_text = true;
                false
            }
            Some(DynamicNode::Fragment(nodes)) => {
                nodes.iter().any(|node| visit_roots(node, has_text))
            }
            Some(DynamicNode::Component(_)) => true,
            Some(DynamicNode::Placeholder(_)) | None => false,
        },
    })
}
