use dioxus::core::AttributeValue;
use dioxus::events::{
    onclick as click_attribute, onmounted as mounted_attribute, onpointerdown as pointer_attribute,
};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::hooks::use_clickable_container::{
    ClickableContainerRef, UseClickableContainerOptions, use_clickable_container,
    use_clickable_container_ref, use_retained_event_attributes,
};
use crate::utils::disabled_interaction::{cancel_disabled_click, cancel_disabled_key};
use crate::utils::is_renderable::is_renderable;
use crate::utils::safe_url::is_safe_url;

/// Native element used by the static row.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemTag {
    #[default]
    Div,
    Li,
    Span,
}

/// Vertical alignment of a row's slots.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemAlign {
    #[default]
    Center,
    Start,
    FirstLine,
}

/// Padding density of an item.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

/// Arrangement of the label and description.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ItemLayout {
    #[default]
    Stacked,
    Inline,
}

/// Text or rich inline item content. Plain text ellipsizes by default.
#[derive(Clone, PartialEq)]
pub enum ItemLabel {
    Text(String),
    Rich(Element),
}

impl From<&str> for ItemLabel {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<String> for ItemLabel {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Element> for ItemLabel {
    fn from(value: Element) -> Self {
        Self::Rich(value)
    }
}

/// Row with a marker, leading content, label, description, and trailing content.
/// Static rows add no focus target. Action rows use a native button or anchor.
#[component]
pub fn Item(
    #[props(into)] label: ItemLabel,
    #[props(default)] description: Option<ItemLabel>,
    #[props(default)] marker: Option<Element>,
    #[props(default)] start_content: Option<Element>,
    #[props(default)] end_content: Option<Element>,
    #[props(default)] tag: ItemTag,
    /// Enlarges a nested control's click target without adding a tab stop.
    /// Bind the control with `interactive_ref.read().mount(event)` in `onmounted`.
    /// When present, `onclick` and `href` are ignored. The signal keeps the ref stable.
    #[props(default)]
    interactive_ref: Option<Signal<ClickableContainerRef>>,
    /// Makes the label surface a native button unless `href` is supplied.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Makes the label surface a native anchor. Unsafe destinations are inert.
    #[props(default)]
    href: Option<String>,
    /// Link target: `_self` or `_blank`. Other values are ignored.
    #[props(default)]
    target: Option<String>,
    /// Link relationship; `_blank` merges `noopener noreferrer`.
    #[props(default)]
    rel: Option<String>,
    /// Applies the highlighted fill. Defaults to false.
    #[props(default)]
    is_highlighted: bool,
    /// Applies selection styling and role-appropriate selection semantics.
    #[props(default)]
    is_selected: bool,
    /// Keeps the native action keyboard-reachable while preventing activation.
    #[props(default)]
    is_disabled: bool,
    #[props(default)] align: ItemAlign,
    #[props(default)] density: ItemDensity,
    #[props(default)] layout: ItemLayout,
    #[props(default)] label_lines: Option<u32>,
    #[props(default)] description_lines: Option<u32>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let is_delegate = interactive_ref.is_some();
    let onclick = onclick.filter(|_| !is_delegate);
    let href = href.filter(|_| !is_delegate);
    let container_ref = use_clickable_container_ref();
    let delegated = use_clickable_container(UseClickableContainerOptions {
        interactive_ref: interactive_ref.map(|reference| reference.read().clone()),
        is_disabled,
        ..UseClickableContainerOptions::new(container_ref)
    });
    let has_action = is_delegate || href.is_some() || onclick.is_some();
    let is_blocked = is_disabled || href.as_deref().is_some_and(|href| !is_safe_url(href));
    let (target, rel) = link_target_and_rel(target, rel);
    let can_select = attributes.iter().any(|attribute| {
        attribute.name == "role"
            && matches!(&attribute.value, AttributeValue::Text(role) if matches!(role.as_str(),
                "option" | "tab" | "row" | "gridcell" | "columnheader" | "rowheader" | "treeitem"))
    });
    let has_parent_role = attributes.iter().any(|attribute| {
        attribute.name == "role" && matches!(&attribute.value, AttributeValue::Text(_))
    });
    let has_current = attributes
        .iter()
        .any(|attribute| attribute.name == "aria-current");
    let description = description.filter(|description| match description {
        ItemLabel::Text(text) => !text.is_empty(),
        ItemLabel::Rich(content) => is_renderable(content),
    });
    let is_inline = layout == ItemLayout::Inline && description.is_some();
    let density = match density {
        ItemDensity::Compact => "compact",
        ItemDensity::Balanced => "balanced",
        ItemDensity::Spacious => "spacious",
    };
    let align = match align {
        ItemAlign::Center => "center",
        ItemAlign::Start => "start",
        ItemAlign::FirstLine => "first-line",
    };
    let class = format!("astryx-item {class}");
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class" | "style" | "data-density" | "data-align" | "data-layout"
            )
        })
        .collect::<Vec<_>>();
    let mut attributes = attributes;
    for (name, value) in [
        ("data-highlighted", is_highlighted.then_some("highlighted")),
        ("data-selected", is_selected.then_some("selected")),
        ("data-disabled", is_disabled.then_some("disabled")),
        ("data-astryx-item-interactive", has_action.then_some("")),
        ("aria-disabled", is_blocked.then_some("true")),
        (
            "aria-selected",
            (is_selected && can_select).then_some("true"),
        ),
        (
            "aria-current",
            (is_selected && !can_select && !has_current).then_some("true"),
        ),
    ] {
        if let Some(value) = value {
            attributes.retain(|attribute| attribute.name != name);
            attributes.push(Attribute::new(name, value, None, false));
        }
    }
    let text = rsx! {
        {render_label(label, if is_inline { Some(1) } else { label_lines }, "astryx-item__label")}
        if let Some(description) = description {
            {render_label(description, if is_inline { Some(1) } else { description_lines }, "astryx-item__description")}
        }
    };
    // A semantic parent owns focus and keyboard access, as in the upstream row.
    if has_parent_role && let Some(handler) = onclick {
        attributes.retain(|attribute| attribute.name != "onclick");
        attributes.push(Attribute::new(
            "onclick",
            AttributeValue::listener(move |event: Event<PlatformEventData>| {
                if is_blocked {
                    cancel_disabled_click(&event);
                } else {
                    handler.call(event.map(|data| MouseData::from(data)));
                }
            }),
            None,
            false,
        ));
    }
    if is_delegate {
        attributes.push(Attribute::new(
            "data-pressable-container",
            "true",
            None,
            false,
        ));
        for binding in [
            mounted_attribute(move |event| delegated.on_mounted.call(event)),
            click_attribute(move |event| delegated.on_click.call(event)),
            pointer_attribute(move |event| delegated.on_pointer_down.call(event)),
        ] {
            chain_binding(&mut attributes, binding);
        }
    }
    let attributes = use_retained_event_attributes(attributes);
    let body = if has_parent_role || is_delegate {
        rsx! { span { class: "astryx-item__content", {text} } }
    } else if href.is_some() {
        rsx! {
            a { class: "astryx-item__content astryx-item__action",
                href: href.filter(|_| !is_blocked),
                target: target.filter(|_| !is_blocked),
                rel: rel.filter(|_| !is_blocked),
                role: is_blocked.then_some("link"),
                tabindex: is_blocked.then_some(0),
                "aria-disabled": is_blocked.then_some("true"),
                onclick: move |event: MouseEvent| { if is_blocked { cancel_disabled_click(&event); } },
                onkeydown: move |event: KeyboardEvent| { if is_blocked { cancel_disabled_key(&event); } },
                {text}
            }
        }
    } else if let Some(handler) = onclick {
        rsx! {
            button { class: "astryx-item__content astryx-item__action", r#type: "button",
                "aria-disabled": is_blocked.then_some("true"),
                onclick: move |event: MouseEvent| {
                    if is_blocked { cancel_disabled_click(&event); } else { handler.call(event); }
                },
                onkeydown: move |event: KeyboardEvent| { if is_blocked { cancel_disabled_key(&event); } },
                {text}
            }
        }
    } else {
        rsx! { span { class: "astryx-item__content", {text} } }
    };
    let content = rsx! {
        {marker.filter(is_renderable)}
        if let Some(start) = start_content.filter(is_renderable) { span { class: "astryx-item__start", {start} } }
        {body}
        if let Some(end) = end_content.filter(is_renderable) { span { class: "astryx-item__end", {end} } }
    };
    let layout = if is_inline { "inline" } else { "stacked" };
    match tag {
        ItemTag::Div => {
            rsx! { div { class, style, "data-density": density, "data-align": align, "data-layout": layout, ..attributes, {content} } }
        }
        ItemTag::Li => {
            rsx! { li { class, style, "data-density": density, "data-align": align, "data-layout": layout, ..attributes, {content} } }
        }
        ItemTag::Span => {
            rsx! { span { class, style, "data-density": density, "data-align": align, "data-layout": layout, ..attributes, {content} } }
        }
    }
}

// Preserve caller root listeners while installing the delegation bindings.
fn chain_binding(attributes: &mut Vec<Attribute>, binding: Attribute) {
    let Some(index) = attributes
        .iter()
        .position(|attribute| attribute.name == binding.name)
    else {
        attributes.push(binding);
        return;
    };
    let previous = attributes.remove(index);
    match (previous.value, binding.value) {
        (AttributeValue::Listener(previous), AttributeValue::Listener(next)) => {
            attributes.push(Attribute::new(
                binding.name,
                AttributeValue::listener(move |event: Event<PlatformEventData>| {
                    previous.call(event.clone().into_any());
                    next.call(event.into_any());
                }),
                None,
                false,
            ))
        }
        (_, value) => attributes.push(Attribute { value, ..binding }),
    }
}

fn link_target_and_rel(
    target: Option<String>,
    rel: Option<String>,
) -> (Option<String>, Option<String>) {
    let target = target.filter(|value| matches!(value.as_str(), "_self" | "_blank"));
    if target.as_deref() != Some("_blank") {
        return (target, rel);
    }
    let mut tokens: Vec<_> = rel
        .as_deref()
        .unwrap_or_default()
        .split_ascii_whitespace()
        .collect();
    for token in ["noopener", "noreferrer"] {
        if !tokens
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(token))
        {
            tokens.push(token);
        }
    }
    (target, Some(tokens.join(" ")))
}

fn render_label(label: ItemLabel, lines: Option<u32>, class: &'static str) -> Element {
    let (content, lines) = match label {
        ItemLabel::Text(text) => (rsx! { "{text}" }, lines.or(Some(1))),
        ItemLabel::Rich(content) => (content, lines),
    };
    let clamp = match lines {
        Some(1) => Some("single"),
        Some(lines) if lines > 1 => Some("multi"),
        _ => None,
    };
    let style = lines
        .filter(|&lines| lines > 1)
        .map(|lines| format!("-webkit-line-clamp:{lines};"));
    rsx! { span { class, "data-clamp": clamp, style, {content} } }
}
