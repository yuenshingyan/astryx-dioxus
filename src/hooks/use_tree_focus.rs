use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod typeahead;
#[cfg(target_arch = "wasm32")]
pub(crate) use typeahead::TreeTypeahead;

/// A treeitem passed to tree navigation and activation callbacks.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeFocusItem {
    #[cfg(target_arch = "wasm32")]
    element: HtmlElement,
}

impl TreeFocusItem {
    /// Read one of the item's rendered attributes.
    pub fn attribute(&self, name: &str) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            self.element.get_attribute(name)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = name;
            None
        }
    }

    /// Access the actual item element in the browser.
    #[cfg(target_arch = "wasm32")]
    pub fn as_element(&self) -> &HtmlElement {
        &self.element
    }
}

type TreeFocusActivation = Callback<(TreeFocusItem, Option<String>), Option<bool>>;

/// Configuration for hierarchical keyboard navigation via [`use_tree_focus`].
#[derive(Clone, Debug, PartialEq)]
pub struct UseTreeFocusOptions {
    /// CSS selector for treeitems, in DOM order. Defaults to `[role="treeitem"]`.
    /// Do not select by the managed `tabindex` when using roving tabindex.
    pub item_selector: String,
    /// Overrides the default disabled check (`data-tree-disabled` is present or
    /// `aria-disabled="true"`). Called during navigation and tab-stop repair.
    pub is_item_disabled: Option<Callback<TreeFocusItem, bool>>,
    /// Overrides the 1-based `aria-level` lookup, which falls back to level `1`.
    pub get_level: Option<Callback<TreeFocusItem, u32>>,
    /// Toggles caller-owned expansion state for an item's `data-tree-id`.
    pub on_toggle_expand: Option<EventHandler<String>>,
    /// Receives the item and optional `data-tree-id` on Enter or Space.
    /// Return `Some(true)` to handle activation; otherwise a parent toggles expansion.
    pub on_activate: Option<TreeFocusActivation>,
    /// Reports the optional `data-tree-id` after the hook moves focus to an item.
    pub on_active_change: Option<EventHandler<Option<String>>>,
    /// Own a single tab stop across enabled visible items. Defaults to `false`.
    pub has_roving_tab_index: bool,
    /// Enable folded prefix matching against item text. Defaults to `true`.
    pub typeahead: bool,
}

impl Default for UseTreeFocusOptions {
    fn default() -> Self {
        Self {
            item_selector: "[role=\"treeitem\"]".into(),
            is_item_disabled: None,
            get_level: None,
            on_toggle_expand: None,
            on_activate: None,
            on_active_change: None,
            has_roving_tab_index: false,
            typeahead: true,
        }
    }
}

/// Container bindings and imperative operations returned by [`use_tree_focus`].
#[derive(Clone)]
pub struct UseTreeFocus {
    /// Attach to `onmounted` on the container with `role="tree"`.
    pub tree_ref: EventHandler<MountedEvent>,
    /// Attach to `onkeydown` on the same container.
    pub handle_key_down: EventHandler<KeyboardEvent>,
    /// Attach to the container's bubbling `onfocusin` to track pointer and programmatic
    /// focus with roving tabindex. A no-op without roving tabindex.
    pub handle_focus: EventHandler<FocusEvent>,
    focus_first: Callback<(), bool>,
    focus_last: Callback<(), bool>,
}

impl UseTreeFocus {
    /// Focus the first enabled visible treeitem. Returns whether focus landed on it.
    pub fn focus_first(&self) -> bool {
        self.focus_first.call(())
    }

    /// Focus the last enabled visible treeitem. Returns whether focus landed on it.
    pub fn focus_last(&self) -> bool {
        self.focus_last.call(())
    }
}

/// Add the WAI-ARIA tree keyboard model to a hierarchical widget, not a linear
/// list or grid. Render `aria-expanded` from caller-owned expansion state and
/// update that state via `on_toggle_expand`. Without roving tabindex, callers
/// must supply focusable items and manage tab stops themselves. In SSR or before
/// mount, these bindings do not change markup or move focus.
pub fn use_tree_focus(options: UseTreeFocusOptions) -> UseTreeFocus {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = options;
        UseTreeFocus {
            tree_ref: use_callback(|_| ()),
            handle_key_down: use_callback(|_| ()),
            handle_focus: use_callback(|_| ()),
            focus_first: use_callback(|()| false),
            focus_last: use_callback(|()| false),
        }
    }
}
