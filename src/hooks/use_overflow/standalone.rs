use dioxus::prelude::*;

use crate::OverflowCollapseFrom;

#[cfg(target_arch = "wasm32")]
#[path = "dom.rs"]
mod dom;

/// Which box supplies the available horizontal space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UseOverflowBehavior {
    /// Use the visible container's own width. Give it a definite available width.
    #[default]
    ObserveSelf,
    /// Use the visible container's parent's content width, allowing the container to size to its items.
    ObserveParent,
}

/// Options for single-row horizontal measurement with [`use_overflow`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UseOverflowOptions {
    /// CSS-pixel gap between items. Defaults to zero; negative or nonfinite values are treated as zero.
    pub gap: f64,
    /// Minimum number to keep visible, even if those items don't fit. Defaults to zero.
    pub min_visible_items: usize,
    /// Logical edge to collapse, defaulting to [`OverflowCollapseFrom::End`].
    pub collapse_from: OverflowCollapseFrom,
    /// Width source, defaulting to [`UseOverflowBehavior::ObserveSelf`].
    pub behavior: UseOverflowBehavior,
}

/// Mounted bindings and current horizontal fit for [`use_overflow`].
#[derive(Clone, Copy)]
pub struct UseOverflow {
    /// Bind to `onmounted` on the visible HTML container.
    pub container_ref: EventHandler<MountedEvent>,
    /// Bind to `onmounted` on the hidden but layout-measurable HTML container.
    pub measure_ref: EventHandler<MountedEvent>,
    /// Number of items to render on the visible side (initially the full item count).
    pub visible_count: usize,
    /// Whether some items are not visible.
    pub has_overflow: bool,
}

/// Measure how many items fit in one horizontal row. `item_count` excludes the indicator.
///
/// Render all items as direct children of the measurement container and, optionally, put a
/// `data-overflow-indicator` element last to reserve space when items collapse. Keep that copy
/// out of flow, hidden and inert (not `display: none`) and size its children like the visible
/// items. Use `visible_count` to render the prefix for `End` or suffix for `Start`, with your
/// own indicator when `has_overflow` is true. Apply the configured gap to your own layout.
///
/// Mount both containers in the component owning the hook. For conditionally mounted pairs,
/// put the hook and both containers in the same conditional child so dropping it stops observation.
/// The hook does not render or style DOM; on SSR both bindings are inert and all items start visible.
///
/// ```compile_fail,E0061
/// use astryx_dioxus::{UseOverflowOptions, use_overflow};
/// use_overflow(UseOverflowOptions::default()); // missing the required item count
/// ```
pub fn use_overflow(item_count: usize, options: UseOverflowOptions) -> UseOverflow {
    #[cfg(target_arch = "wasm32")]
    let (container_ref, measure_ref, visible_count) = dom::use_controller(item_count, options);
    #[cfg(not(target_arch = "wasm32"))]
    let (container_ref, measure_ref, visible_count) = {
        let _ = options;
        (use_callback(|_| ()), use_callback(|_| ()), item_count)
    };

    UseOverflow {
        container_ref,
        measure_ref,
        visible_count,
        has_overflow: visible_count < item_count,
    }
}
