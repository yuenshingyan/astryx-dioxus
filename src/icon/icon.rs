// Adapted from Meta Astryx Icon.tsx, baseline 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

use super::global_icon_registry::resolve_named_icon;
use super::svg_ref::IconSvgRef;
#[cfg(target_arch = "wasm32")]
use super::svg_ref::use_svg_ref;
use super::{IconSize, use_icon_size};
use crate::theme::use_theme_definition;

/// Artwork passed directly or looked up by a semantic or namespaced name.
#[derive(Clone, PartialEq)]
pub enum IconSource {
    /// Caller-owned, noninteractive artwork, normally an SVG component.
    Artwork(Element),
    /// A semantic name or a registered extension key such as `editor:bold`.
    Name(String),
}

impl From<Element> for IconSource {
    fn from(value: Element) -> Self {
        Self::Artwork(value)
    }
}

impl From<String> for IconSource {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

impl From<&str> for IconSource {
    fn from(value: &str) -> Self {
        Self::Name(value.to_owned())
    }
}

/// Renders contextual-size SVG artwork or a semantic or namespaced icon name.
///
/// `color` accepts Astryx color names as well as existing raw CSS values.
/// `xstyle` composes CSS declarations before the caller's `style` declarations.
/// A missing, empty, or whitespace-only label is decorative; leave it unset
/// inside a control that already has its own name. `svg_ref` is web-only.
#[component]
pub fn Icon(
    #[props(into)] icon: IconSource,
    #[props(default)] size: Option<IconSize>,
    #[props(default)] color: Option<String>,
    #[props(default)] label: Option<String>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] xstyle: String,
    #[props(default)] svg_ref: Option<IconSvgRef>,
) -> Element {
    let size = use_icon_size(size);
    let theme = use_theme_definition(matches!(&icon, IconSource::Name(_)));
    let (glyph, is_empty) = match icon {
        IconSource::Artwork(glyph) => (glyph, false),
        IconSource::Name(name) => {
            let glyph = resolve_named_icon(&name, size, theme.as_ref());
            let is_empty = glyph
                .as_ref()
                .is_ok_and(|node| *node == VNode::placeholder());
            (glyph, is_empty)
        }
    };
    #[cfg(target_arch = "wasm32")]
    let attributes = vec![use_svg_ref(&glyph, is_empty, svg_ref)];
    #[cfg(not(target_arch = "wasm32"))]
    let attributes = {
        let _ = svg_ref;
        Vec::new()
    };

    if is_empty {
        return glyph;
    }
    let style = if xstyle.is_empty() {
        style
    } else {
        format!("{xstyle};{style}")
    };
    render_icon(glyph, size, color, label, class, style, attributes)
}

fn color_value(color: &str) -> &str {
    match color {
        "primary" => "var(--color-icon-primary,var(--color-text-primary))",
        "secondary" | "tertiary" => "var(--color-icon-secondary)",
        "disabled" => "var(--color-icon-disabled)",
        "accent" => "var(--color-accent)",
        "info" => "var(--color-icon-info,var(--color-text-blue))",
        "success" => "var(--color-icon-success)",
        "warning" => "var(--color-icon-warning)",
        "error" => "var(--color-icon-error)",
        "blue" => "var(--color-icon-blue,blue)",
        "red" => "var(--color-icon-red,red)",
        "green" => "var(--color-icon-green,green)",
        "gray" => "var(--color-icon-gray,gray)",
        "cyan" => "var(--color-icon-cyan,cyan)",
        "teal" => "var(--color-icon-teal,teal)",
        "yellow" => "var(--color-icon-yellow,yellow)",
        "orange" => "var(--color-icon-orange,orange)",
        "pink" => "var(--color-icon-pink,pink)",
        "purple" => "var(--color-icon-purple,purple)",
        "" => "inherit",
        _ => color,
    }
}

pub(crate) fn render_icon(
    icon: Element,
    size: IconSize,
    color: Option<String>,
    label: Option<String>,
    class: String,
    style: String,
    attributes: Vec<Attribute>,
) -> Element {
    let dimension = size.dimension();
    let color = color_value(color.as_deref().unwrap_or_default().trim());
    let label = label
        .as_deref()
        .map(str::trim)
        .filter(|label| !label.is_empty());
    let width = format!("var(--_icon-width, {dimension})");
    let height = format!("var(--_icon-height, {dimension})");
    let styles = format!(
        "display:inline-flex;flex-shrink:0;align-items:center;justify-content:center;width:{width};height:{height};font-size:min({width}, {height});color:{color};{style}"
    );
    rsx! {
        span {
            class: "astryx-icon {class}",
            style: styles,
            "data-size": size.as_str(),
            role: label.map(|_| "img"),
            "aria-label": label,
            "aria-hidden": label.is_none().then_some("true"),
            ..attributes,
            span { class: "astryx-icon__glyph", "aria-hidden": "true", {icon} }
        }
    }
}
