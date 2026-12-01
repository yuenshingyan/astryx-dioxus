use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

/// A matched HTML cell or the element that should receive focus for it.
#[derive(Clone, Debug, PartialEq)]
pub struct GridFocusElement {
    #[cfg(target_arch = "wasm32")]
    element: HtmlElement,
}

impl GridFocusElement {
    /// Find the first matching HTML descendant, or `None` for no match or an invalid selector.
    pub fn query_selector(&self, selector: &str) -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        {
            self.element
                .query_selector(selector)
                .ok()??
                .dyn_into::<HtmlElement>()
                .ok()
                .map(|element| Self { element })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = selector;
            None
        }
    }

    /// Access the underlying HTML element in the browser.
    #[cfg(target_arch = "wasm32")]
    pub fn as_element(&self) -> &HtmlElement {
        &self.element
    }
}

/// An arrow move past the available destinations in one direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridFocusNavigation {
    /// Zero-based destination column; horizontal moves wrap the column, vertical moves retain it.
    pub column: usize,
    /// Step magnitude: one for horizontal moves, the column count for vertical moves.
    pub offset: usize,
}

/// Configuration for [`use_grid_focus`]. Start with [`UseGridFocusOptions::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct UseGridFocusOptions {
    /// Number of columns in DOM order. Zero disables keyboard navigation.
    pub columns: usize,
    /// Match every position in DOM order, including disabled and empty cells, to preserve geometry.
    /// Defaults to `button:not([disabled]), [tabindex]:not([tabindex="-1"])`.
    /// Custom selectors should not depend on the managed `tabindex` in roving mode.
    pub cell_selector: String,
    /// Optional destination filter. Without it, every matched cell is considered focusable.
    pub is_cell_focusable: Option<Callback<GridFocusElement, bool>>,
    /// Resolve an inner HTML target (or the cell itself). `None` from the resolver skips the cell;
    /// omitting the resolver uses the cell directly.
    pub get_focus_target: Option<Callback<GridFocusElement, Option<GridFocusElement>>>,
    /// Called when an arrow search runs before the grid.
    pub on_navigate_before: Option<EventHandler<GridFocusNavigation>>,
    /// Called when an arrow search runs after the grid.
    pub on_navigate_after: Option<EventHandler<GridFocusNavigation>>,
    /// Receives the original Dioxus key event for PageUp, including its modifiers.
    pub on_page_up: Option<EventHandler<KeyboardEvent>>,
    /// Receives the original Dioxus key event for PageDown, including its modifiers.
    pub on_page_down: Option<EventHandler<KeyboardEvent>>,
    /// When enabled, seed a target with `tabindex="0"` or let the first eligible target become
    /// tabbable. Other targets get `-1`. By default the hook does not change tab indices.
    pub has_roving_tab_index: bool,
}

impl UseGridFocusOptions {
    /// Create options with the required column count and default focus-only behavior.
    pub fn new(columns: usize) -> Self {
        Self {
            columns,
            cell_selector: r#"button:not([disabled]), [tabindex]:not([tabindex="-1"])"#.into(),
            is_cell_focusable: None,
            get_focus_target: None,
            on_navigate_before: None,
            on_navigate_after: None,
            on_page_up: None,
            on_page_down: None,
            has_roving_tab_index: false,
        }
    }
}

/// Grid bindings and imperative focus operations returned by [`use_grid_focus`].
#[derive(Clone)]
pub struct UseGridFocus {
    /// Attach to the grid container's `onmounted`.
    pub grid_ref: EventHandler<MountedEvent>,
    /// Attach to the same container's `onkeydown`.
    pub handle_key_down: EventHandler<KeyboardEvent>,
    /// Attach to bubbling `onfocusin` to keep the roving stop in sync. Otherwise a no-op.
    pub handle_focus: EventHandler<FocusEvent>,
    focus_cell: Callback<i32, bool>,
    focus_first: Callback<(), bool>,
    focus_last: Callback<(), bool>,
}

impl UseGridFocus {
    /// Clamp a DOM-order index and find a focusable target, searching forward before backward.
    /// Returns whether the target received focus.
    pub fn focus_cell(&self, index: i32) -> bool {
        self.focus_cell.call(index)
    }

    /// Focus the first eligible cell. Returns whether the target received focus.
    pub fn focus_first(&self) -> bool {
        self.focus_first.call(())
    }

    /// Focus the last eligible cell. Returns whether the target received focus.
    pub fn focus_last(&self) -> bool {
        self.focus_last.call(())
    }
}

/// Manage keyboard focus within an existing grid. The caller supplies its markup, accessible
/// names, selection, and any cross-grid or page navigation. Before mount and in SSR the bindings
/// do not move focus or change markup.
pub fn use_grid_focus(options: UseGridFocusOptions) -> UseGridFocus {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = options;
        UseGridFocus {
            grid_ref: use_callback(|_| ()),
            handle_key_down: use_callback(|_| ()),
            handle_focus: use_callback(|_| ()),
            focus_cell: use_callback(|_| false),
            focus_first: use_callback(|()| false),
            focus_last: use_callback(|()| false),
        }
    }
}
