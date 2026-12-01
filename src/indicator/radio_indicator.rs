//! Decorative radio visual, adapted from Astryx Indicator/RadioIndicator.tsx.

use dioxus::core::{DynamicNode, TemplateNode};
use dioxus::prelude::*;

use super::check_indicator::{CheckIndicatorState, IndicatorSize};

/// Selection state shared with the check indicator.
pub type RadioIndicatorState = CheckIndicatorState;

/// Paints a decorative radio circle. The host owns input and focus semantics.
#[component]
pub fn RadioIndicator(
    /// Caller-owned selection state.
    state: RadioIndicatorState,
    /// Circle and dot size.
    #[props(default)]
    size: IndicatorSize,
    /// Draw the disabled appearance.
    #[props(default)]
    is_disabled: bool,
    /// Replace the inner mark with children. Absent children and empty text fall back.
    /// For conditional content, pass `children: is_busy.then(|| rsx! { ... })` so
    /// the absent branch is not wrapped in a fragment. Fragments are not inspected.
    #[props(default)]
    children: Option<Element>,
    /// Explicit inner replacement, used when there are no renderable children.
    /// Unlike `children`, this can intentionally blank the mark with `rsx! {}`.
    #[props(default)]
    replacement: Option<Element>,
    /// Host theme targets and caller classes.
    #[props(default)]
    class: String,
    /// Caller inline CSS.
    #[props(default)]
    style: String,
    /// Native root attributes and callbacks, including `onmounted`.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let replacement = children.filter(is_renderable_child).or(replacement);
    let is_checked = state == RadioIndicatorState::Checked;
    let size = match size {
        IndicatorSize::Small => "sm",
        IndicatorSize::Medium => "md",
    };
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attribute| {
            !matches!(
                attribute.name,
                "class" | "style" | "aria-hidden" | "data-size" | "data-checked" | "data-disabled"
            )
        })
        .collect();
    rsx! {
        span {
            class: "astryx-radio-indicator {class}",
            style: (!style.is_empty()).then_some(style),
            "aria-hidden": "true",
            "data-size": size,
            "data-checked": is_checked.then_some("checked"),
            "data-disabled": is_disabled.then_some("disabled"),
            ..attributes,
            if let Some(replacement) = replacement {
                {replacement}
            } else if is_checked {
                span { class: "astryx-radio-indicator-dot", "data-size": size }
            }
        }
    }
}

fn is_renderable_child(child: &Element) -> bool {
    // Keep errors in the render path so error boundaries can handle them.
    let Ok(node) = child else { return true };
    match node.template.roots {
        [] => false,
        [TemplateNode::Text { text }] => !text.is_empty(),
        [TemplateNode::Dynamic { .. }] => match node.dynamic_root(0) {
            Some(DynamicNode::Placeholder(_)) => false,
            Some(DynamicNode::Text(text)) => !text.value.is_empty(),
            _ => true,
        },
        _ => true,
    }
}
