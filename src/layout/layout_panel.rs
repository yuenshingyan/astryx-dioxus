//! Side region adapted from Astryx Layout/LayoutPanel.tsx.

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::layout_area_context::LayoutAreaContext;
use super::layout_slots_context::layout_slots;
use super::padding::spacing_step_css;
use crate::hooks::use_scroll_region_props::use_scroll_region;
use crate::i18n::use_message;
use crate::resizable::ResizableRegion;
use crate::utils::types::{SizeValue, SpacingStep};

// NUL isn't valid HTML label text. Keep an explicit "Content" or empty string
// distinct from an omitted fallback without changing the existing String prop.
const DEFAULT_SCROLL_LABEL_MARKER: &str = "\0";

/// Non-shrinking side panel with optional scrolling and an inset divider.
#[component]
pub fn LayoutPanel(
    /// Panel width in pixels or CSS. Numeric zero clips the content.
    /// Ignored when `resizable` is supplied.
    #[props(default, into)]
    width: Option<SizeValue>,
    /// A hook-owned region driving the panel's width. Pass the same region to an
    /// adjacent `ResizeHandleWithOptions` with a matching axis; the handle moves
    /// focus out of the panel and makes it inert on collapse.
    #[props(default)]
    resizable: Option<ResizableRegion>,
    /// Draw a divider toward the content when placed in a Layout side slot.
    /// Independent of the Layout default; leave off beside a divided resize handle.
    #[props(default)]
    has_divider: bool,
    /// Uniform inset; zero removes padding.
    #[props(default)]
    padding: Option<SpacingStep>,
    /// Scroll overflowing content rather than clipping it.
    #[props(default = true)]
    is_scrollable: bool,
    /// Caller-provided accessible name.
    #[props(default)]
    label: Option<String>,
    /// Caller override for the translated “Content” name of an unnamed overflowing panel.
    #[props(default = DEFAULT_SCROLL_LABEL_MARKER.to_owned())]
    scroll_label: String,
    /// Caller CSS classes on the panel.
    #[props(default)]
    class: String,
    /// Caller inline declarations on the panel.
    #[props(default)]
    style: String,
    /// Panel content.
    #[props(default = rsx! {})]
    children: Element,
    /// Native attributes and callbacks on the panel, including `role` and `onmounted`.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    const MARKER: &str = "data-astryx-panel-scroll";
    let area = try_consume_context::<LayoutAreaContext>().unwrap_or_default();
    let slots = layout_slots();
    let width = resizable
        .map(|region| SizeValue::from(region.size()))
        .or(width);
    let is_zero_width = matches!(width, Some(SizeValue::Pixels(value)) if value == 0.0);
    let width = width.map(|value| value.as_css()).transpose()?;
    let has_attribute = |name| {
        attributes
            .iter()
            .any(|attr| attr.name == name && !matches!(attr.value, AttributeValue::None))
    };
    let id = format!("layout-panel-{}", current_scope_id().0);
    let can_scroll = is_scrollable && !is_zero_width;
    let should_measure = can_scroll && !has_attribute("role");
    let is_group = use_scroll_region(MARKER, id.clone(), false, should_measure);
    let label = if has_attribute("aria-label") {
        None
    } else {
        label.or_else(|| {
            is_group.then(|| {
                if scroll_label == DEFAULT_SCROLL_LABEL_MARKER {
                    use_message("@astryx.scrollRegion.label", "Content")
                } else {
                    scroll_label
                }
            })
        })
    };
    let mut classes = String::from("astryx-layout-panel");
    for (name, enabled) in [
        ("start", area.is_end_panel == Some(false)),
        ("end", area.is_end_panel == Some(true)),
        ("open-header", !slots.has_header),
        ("open-footer", !slots.has_footer),
        // Even with border-box sizing, a 1px border keeps a zero-width panel 1px wide.
        ("divider", has_divider && !is_zero_width),
        (
            "collapse-gap",
            !has_divider && padding.is_none() && !is_zero_width,
        ),
        ("scrollable", can_scroll),
        ("zero-width", is_zero_width),
    ] {
        if enabled {
            classes.push_str(" astryx-layout-panel--");
            classes.push_str(name);
        }
    }
    if !class.is_empty() {
        classes.push(' ');
        classes.push_str(&class);
    }
    let mut css = width
        .map(|value| format!("width:{value};"))
        .unwrap_or_default();
    if let Some(padding) = padding {
        css.push_str(&format!(
            "--_layout-panel-padding:{};",
            spacing_step_css(padding)
        ));
    }
    css.push_str(&style);
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(attr.name, "class" | "style" | MARKER)
                && !(matches!(attr.value, AttributeValue::None)
                    && matches!(attr.name, "role" | "aria-label"))
        })
        .collect();
    rsx! {
        div {
            class: classes, style: (!css.is_empty()).then_some(css),
            "data-astryx-panel-scroll": should_measure.then_some(id),
            role: is_group.then_some("group"), "aria-label": label,
            ..attributes,
            {children}
        }
    }
}
