use dioxus::core::AttributeValue;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use super::overlay_scrim::{OverlayAlign, OverlayPosition, OverlayScrimMode, OverlayShowOn};
use super::use_overlay::{OverlayOptions, use_overlay};

/// Places compact content and an optional scrim over a bounded surface, not
/// outside it like an anchored popover. Hover modes also reveal on keyboard
/// focus and can toggle on tap on devices without hover.
#[component]
pub fn Overlay(
    /// Content above the base media.
    content: Element,
    /// Base media or other content.
    #[props(default)]
    children: Element,
    /// Automatic reveal policy.
    #[props(default)]
    show_on: OverlayShowOn,
    /// Overrides automatic reveal when supplied.
    #[props(default)]
    is_open: Option<bool>,
    /// Backdrop and media theme.
    #[props(default)]
    scrim: OverlayScrimMode,
    /// Scrim placement.
    #[props(default)]
    position: OverlayPosition,
    /// Content alignment.
    #[props(default)]
    align: OverlayAlign,
    /// Additional classes on the container.
    #[props(default)]
    class: String,
    /// Inline container styles, including any clipping radius.
    #[props(default)]
    style: Option<String>,
    /// Native container attributes and events, including the mounted ref callback.
    #[props(extends = div, extends = GlobalAttributes)]
    mut attributes: Vec<Attribute>,
) -> Element {
    let overlay = use_overlay(OverlayOptions {
        show_on,
        is_open,
        scrim,
        position,
        align,
    });
    let mount = overlay.onmounted;
    let click = overlay.onclick;
    compose_root_listener(&mut attributes, "onmounted", move |event| {
        mount.call(event.map(|data| MountedData::from(data)));
    });
    // Automatic reveal runs before caller handlers without cancelling their event.
    compose_root_listener(&mut attributes, "onclick", move |event| {
        click.call(event.map(|data| MouseData::from(data)));
    });
    let class = if class.is_empty() {
        overlay.class.to_owned()
    } else {
        format!("{} {class}", overlay.class)
    };
    rsx! {
        div { class, style, ..attributes, {children} {overlay.render_overlay(content)} }
    }
}

fn compose_root_listener(
    attributes: &mut Vec<Attribute>,
    name: &'static str,
    handle: impl Fn(Event<PlatformEventData>) + 'static,
) {
    let callers: Vec<_> = attributes
        .extract_if(.., |attr| attr.name == name)
        .collect();
    attributes.push(Attribute::new(
        name,
        AttributeValue::listener(move |event: Event<PlatformEventData>| {
            handle(event.clone());
            for attribute in &callers {
                if let AttributeValue::Listener(callback) = &attribute.value {
                    callback.call(event.clone().into_any());
                }
            }
        }),
        None,
        false,
    ));
}
