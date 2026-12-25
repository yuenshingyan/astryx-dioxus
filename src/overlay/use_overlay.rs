use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::throw_val;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, MouseEvent as DomMouseEvent};

#[cfg(target_arch = "wasm32")]
use crate::hooks::use_clickable_container::native::allows_activation;
use crate::hooks::use_clickable_container::use_native_owner;

use super::overlay_scrim::{
    OverlayAlign, OverlayPosition, OverlayScrim, OverlayScrimMode, OverlayShowOn,
};

#[cfg(target_arch = "wasm32")]
fn overlay_has_no_hover(root: &DomElement) -> bool {
    root.owner_document()
        .and_then(|doc| doc.default_view())
        .and_then(|view| {
            view.match_media("(hover: none)")
                .unwrap_or_else(|error| throw_val(error))
        })
        .is_some_and(|query| query.matches())
}

/// Reveal and presentation options for a caller-owned overlay container.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct OverlayOptions {
    /// Automatic reveal policy.
    pub show_on: OverlayShowOn,
    /// Overrides all automatic reveal triggers when supplied.
    pub is_open: Option<bool>,
    /// Backdrop and media theme.
    pub scrim: OverlayScrimMode,
    /// Portion of the surface covered by the scrim.
    pub position: OverlayPosition,
    /// Content alignment within the scrim.
    pub align: OverlayAlign,
}

/// Bind a bounded scrim to a caller-owned container, such as a Card.
pub(super) struct OverlayHandle {
    /// Append to the container's classes to position, clip, and scope the scrim.
    pub class: &'static str,
    /// Wire to the container's native mounted callback.
    pub onmounted: EventHandler<MountedEvent>,
    /// Wire to the container's click callback before any caller action.
    pub onclick: EventHandler<MouseEvent>,
    options: OverlayOptions,
    is_touch_open: bool,
}

impl OverlayHandle {
    /// Render once as a direct child of the container, after the base content.
    pub fn render_overlay(&self, content: Element) -> Element {
        let OverlayOptions {
            show_on,
            is_open,
            scrim,
            position,
            align,
        } = self.options;
        let is_touch_open = self.is_touch_open;
        rsx! { OverlayScrim { scrim, position, align, show_on, is_open, is_touch_open, {content} } }
    }
}

/// Apply overlay behavior to an existing container without adding a wrapper.
pub(super) fn use_overlay(options: OverlayOptions) -> OverlayHandle {
    let (owner, onmounted) = use_native_owner();
    let is_touch_open = use_signal(|| false);
    let onclick = use_callback(move |event: MouseEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            let mut is_touch_open = is_touch_open;
            if options.is_open.is_some()
                || !matches!(
                    options.show_on,
                    OverlayShowOn::Hover | OverlayShowOn::HoverOrFocus
                )
            {
                return;
            }
            let Some(root) = owner.element() else { return };
            let data = event.data();
            let Some(native) = data.downcast::<DomMouseEvent>() else {
                return;
            };
            if native.detail() > 0
                && overlay_has_no_hover(&root)
                && allows_activation(native, &root, false)
            {
                is_touch_open.toggle();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&owner, event);
    });
    OverlayHandle {
        class: "astryx-overlay",
        onmounted,
        onclick,
        options,
        is_touch_open: is_touch_open(),
    }
}
