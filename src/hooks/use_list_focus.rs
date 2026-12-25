use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
use self::dom::Controller;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::dom::{CompositeListFocus, CompositeListKind, menu_destination};

/// Arrow keys that navigate a linear list in DOM order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListFocusOrientation {
    /// Left and Right, reversed in RTL.
    Horizontal,
    /// Up and Down (the default).
    #[default]
    Vertical,
    /// All four arrows, with Left and Right reversed in RTL.
    Both,
}

/// Configuration for [`use_list_focus`].
#[derive(Clone, Debug, PartialEq)]
pub struct UseListFocusOptions {
    /// CSS selector for focus targets. Defaults to `[role="menuitem"]`.
    /// With roving tabindex, use a selector that doesn't depend on its managed value.
    pub item_selector: String,
    /// When set, the list root and any nested list roots should match this selector.
    pub boundary_selector: Option<String>,
    /// Whether arrow navigation wraps. Defaults to `true`.
    pub wrap: bool,
    /// When present, consumes Escape and runs this callback.
    pub on_escape: Option<EventHandler<()>>,
    /// Which arrows navigate the list. Defaults to vertical.
    pub orientation: ListFocusOrientation,
    /// Whether Home/End jump to the first/last enabled target. Defaults to `true`.
    pub has_home_end: bool,
    /// Whether PageUp/PageDown navigate by viewport. Defaults to `false`.
    pub has_paging: bool,
    /// Whether to own a single tab stop among enabled targets. Defaults to `false`.
    pub has_roving_tab_index: bool,
    /// Whether to leave caret movement and selection to inline editors. Defaults to `false`.
    pub has_caret_guard: bool,
}

impl Default for UseListFocusOptions {
    fn default() -> Self {
        Self {
            item_selector: "[role=\"menuitem\"]".into(),
            boundary_selector: None,
            wrap: true,
            on_escape: None,
            orientation: ListFocusOrientation::Vertical,
            has_home_end: true,
            has_paging: false,
            has_roving_tab_index: false,
            has_caret_guard: false,
        }
    }
}

/// A DOM-order target returned by [`UseListFocus::get_items`].
#[derive(Clone, Debug, PartialEq)]
pub struct ListFocusItem {
    #[cfg(target_arch = "wasm32")]
    element: web_sys::HtmlElement,
}

impl ListFocusItem {
    /// Text of this target, for example for caller-owned typeahead.
    pub fn text_content(&self) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            self.element.text_content()
        }
        #[cfg(not(target_arch = "wasm32"))]
        None
    }

    /// Access the browser's actual focus target.
    #[cfg(target_arch = "wasm32")]
    pub fn as_element(&self) -> &web_sys::HtmlElement {
        &self.element
    }
}

/// List bindings and imperative focus operations returned by [`use_list_focus`].
#[derive(Clone)]
pub struct UseListFocus {
    /// Attach to the list root's `onmounted`.
    pub list_ref: EventHandler<MountedEvent>,
    /// Attach to the list root's `onkeydown`, or call from the consumer's handler.
    pub handle_key_down: EventHandler<KeyboardEvent>,
    /// Attach to bubbling `onfocusin` to synchronize roving tabindex; otherwise a no-op.
    pub handle_focus: EventHandler<FocusEvent>,
    #[cfg(target_arch = "wasm32")]
    controller: Controller,
    #[cfg(not(target_arch = "wasm32"))]
    has_boundary: bool,
}

impl UseListFocus {
    /// Focus a target by DOM-order index, clamped to the list bounds.
    /// Unlike the first/last helpers, this does not skip disabled items.
    pub fn focus_item(&self, index: i32) {
        #[cfg(target_arch = "wasm32")]
        if let Some(dom) = self.controller.current() {
            dom.focus_item(index);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = index;
    }

    /// Return whether an enabled target received focus, starting at the first item.
    pub fn focus_first(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.controller
                .current()
                .is_some_and(|dom| dom.focus_first())
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// Return whether an enabled target received focus, starting at the last item.
    pub fn focus_last(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.controller
                .current()
                .is_some_and(|dom| dom.focus_last())
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// Determine whether a key originated on this level, not a nested boundary.
    /// Use to guard consumer-owned Enter, Space, or typeahead handling.
    pub fn owns_event(&self, event: &KeyboardEvent) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.controller.owns_event(event)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
            !self.has_boundary
        }
    }

    /// Collect own-level targets in DOM order, including disabled matches.
    /// Returns an empty list before mounting or without a browser DOM.
    pub fn get_items(&self) -> Vec<ListFocusItem> {
        #[cfg(target_arch = "wasm32")]
        {
            self.controller.get_items()
        }
        #[cfg(not(target_arch = "wasm32"))]
        Vec::new()
    }
}

/// Attach linear keyboard navigation to an existing Dioxus list or composite.
///
/// Call in the component that owns the list root. The caller still owns roles,
/// labeling, activation and selection. In browser Wasm, the bindings operate on
/// the mounted DOM. For SSR they install no behavior and do not rewrite markup.
pub fn use_list_focus(options: UseListFocusOptions) -> UseListFocus {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    UseListFocus {
        list_ref: use_callback(|_| ()),
        handle_key_down: use_callback(|_| ()),
        handle_focus: use_callback(|_| ()),
        has_boundary: options.boundary_selector.is_some(),
    }
}
