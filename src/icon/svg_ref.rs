#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use dioxus::{core::AttributeValue, html::PlatformEventData};

/// The actual SVG DOM node in a web renderer.
#[cfg(target_arch = "wasm32")]
pub type IconSvgElement = web_sys::Element;

/// Native/SSR builds do not expose a web SVG node.
#[cfg(not(target_arch = "wasm32"))]
pub enum IconSvgElement {}

/// Receives the glyph's SVG, or `None` when absent or detached (web only).
pub type IconSvgRef = Callback<Option<IconSvgElement>>;

#[cfg(target_arch = "wasm32")]
pub(super) fn use_svg_ref(
    glyph: &Element,
    is_empty: bool,
    callback: Option<IconSvgRef>,
) -> Attribute {
    let mut wrapper = use_signal(|| None::<IconSvgElement>);
    let attached = use_hook(|| Rc::new(RefCell::new(None::<(IconSvgRef, Option<IconSvgElement>)>)));
    let last = Rc::clone(&attached);
    use_drop(move || {
        if let Some((callback, Some(_))) = last.take() {
            callback.call(None);
        }
    });
    use_effect(use_reactive(
        (glyph, &callback, &is_empty),
        move |(_, callback, is_empty)| {
            let svg = if is_empty {
                None
            } else {
                let Some(root) = wrapper().filter(|root| root.is_connected()) else {
                    return;
                };
                root.query_selector("svg").ok().flatten()
            };
            let next = callback.map(|callback| (callback, svg.clone()));
            let previous = attached.replace(next.clone());
            if previous == next {
                return;
            }
            if let Some((old_callback, Some(_))) =
                previous.filter(|(old, _)| Some(*old) != callback)
            {
                old_callback.call(None);
            }
            if let Some((callback, svg)) = next {
                callback.call(svg);
            }
        },
    ));

    // Mount listeners need to exist on the first render, even if the app adds
    // a ref later while keeping the same Icon node.
    Attribute::new(
        "onmounted",
        AttributeValue::listener(move |event: Event<PlatformEventData>| {
            let mounted = event.map(|data| MountedData::from(data));
            wrapper.set(mounted.data().downcast::<IconSvgElement>().cloned());
        }),
        None,
        false,
    )
}
