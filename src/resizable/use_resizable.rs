use dioxus::prelude::*;

use super::ResizeDirection;
use super::create_resizable::RegionState;
use super::resizable_model::{DEFAULT_MIN, DEFAULT_SIZE_FALLBACK};

/// A pixel bound applied to a percentage measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizePercentLimit {
    /// The percentage cannot resolve below these pixels.
    Floor(f64),
    /// The percentage cannot resolve above these pixels.
    Ceiling(f64),
}

/// A measurement for a resizable region.
///
/// Exact `Npx` and `N%` strings implement `FromStr`. Pixels retain fractions;
/// percentages must be in `0..=100` and round before their optional pixel limit.
/// Regions validate numeric constructors when resolving each configured role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizeSize {
    /// An absolute pixel size.
    Pixels(f64),
    /// A percentage of the region's sizing basis, with an optional pixel limit.
    Percent(f64, Option<ResizePercentLimit>),
}

/// Construct an absolute size in pixels.
pub const fn pixel(value: f64) -> ResizeSize {
    ResizeSize::Pixels(value)
}

/// Construct a relative size (for example, `40.0` means 40 percent).
pub const fn percent(value: f64, limit: Option<ResizePercentLimit>) -> ResizeSize {
    ResizeSize::Percent(value, limit)
}

/// Sizing and collapse configuration for a ResizeHandle region.
#[derive(Clone, PartialEq)]
pub struct ResizableOptions {
    /// Must match the handle's direction.
    pub direction: ResizeDirection,
    /// Initial size; a percentage is resolved once against the initial measurement.
    /// Invalid input uses the source's 250px default before applying bounds.
    pub default_size: ResizeSize,
    /// Minimum size, recomputed when the basis changes; invalid input uses 50px.
    pub min_size: ResizeSize,
    /// Maximum size, recomputed when the basis changes.
    /// `None`, positive infinity and invalid maximum input are unbounded.
    pub max_size: Option<ResizeSize>,
    /// ID of the sizing container; omit for the source's viewport-width basis on either axis.
    pub basis_id: Option<String>,
    /// Whether the region may collapse to zero.
    pub collapsible: bool,
    /// Pixel threshold below which a collapsible region closes on release or shrink.
    pub collapse_threshold: f64,
    /// Pixel positions used by the drag and arrow keys.
    pub snaps: Vec<f64>,
}

impl Default for ResizableOptions {
    fn default() -> Self {
        Self {
            direction: ResizeDirection::Horizontal,
            default_size: pixel(DEFAULT_SIZE_FALLBACK),
            min_size: pixel(DEFAULT_MIN),
            max_size: None,
            basis_id: None,
            collapsible: false,
            collapse_threshold: 40.0,
            snaps: Vec::new(),
        }
    }
}

/// Reactive region owned by [`use_resizable`]. Pass the same region to the handle
/// and read its size to lay out the controlled element.
#[derive(Clone, Copy, PartialEq)]
pub struct ResizableRegion(Signal<RegionState>);

impl ResizableRegion {
    /// Current size in pixels (zero when collapsed).
    pub fn size(self) -> f64 {
        self.0.read().size
    }

    /// Whether the region is collapsed.
    pub fn is_collapsed(self) -> bool {
        self.0.read().is_collapsed
    }

    /// Collapse a collapsible region, preserving its expanded size.
    pub fn collapse(mut self) {
        self.0.write().collapse();
    }

    /// Restore the size saved before collapse within the current bounds.
    pub fn expand(mut self) {
        self.0.write().expand();
    }

    /// Resize to a bounded, snapped size in pixels.
    pub fn resize(mut self, size: f64) {
        if size.is_finite() {
            let mut state = self.0.write();
            let snapped = state.snap(size);
            state.set_size(snapped);
        }
    }

    pub(super) fn with_state<T>(self, read: impl FnOnce(&RegionState) -> T) -> T {
        read(&self.0.read())
    }

    pub(super) fn arrow(mut self, grows: bool, shifted: bool) {
        let mut state = self.0.write();
        let step = if shifted { 50.0 } else { 10.0 };
        if state.is_collapsed {
            if grows {
                let size = state.bound((state.min + step).max(state.threshold));
                let next = state
                    .closest_snap(size, state.bound(state.threshold))
                    .unwrap_or(size);
                state.set_size(next);
            }
        } else if state.snaps.is_empty() {
            let next = if grows {
                state.size + step
            } else {
                state.size - step
            };
            if !grows && state.collapsible && next < state.threshold {
                let previous = state.size;
                state.collapse_from(previous);
            } else {
                state.set_size(next);
            }
        } else {
            let count = if shifted { 2 } else { 1 };
            let next = if grows {
                state
                    .snaps
                    .iter()
                    .copied()
                    .filter(|&p| p > state.size)
                    .take(count)
                    .last()
            } else {
                state
                    .snaps
                    .iter()
                    .rev()
                    .copied()
                    .filter(|&p| p < state.size)
                    .take(count)
                    .last()
            };
            if let Some(next) = next {
                if !grows && state.collapsible && next < state.threshold {
                    let previous = state.size;
                    state.collapse_from(previous);
                } else {
                    state.set_size(next);
                }
            }
        }
    }

    pub(super) fn jump(mut self, is_end: bool) {
        let mut state = self.0.write();
        let next = if is_end { state.max } else { Some(state.min) };
        if let Some(next) = next {
            state.set_size(next);
        }
    }

    pub(super) fn drag(mut self, target: f64, start: f64, was_collapsed: bool, is_release: bool) {
        if !target.is_finite() {
            return;
        }
        let mut state = self.0.write();
        if state.collapsible && target < state.threshold {
            if is_release || was_collapsed {
                let previous = if was_collapsed {
                    state.previous_size
                } else {
                    start
                };
                state.collapse_from(previous);
            } else {
                let min = state.min;
                state.set_size(min);
            }
        } else {
            let size = state.bound(target);
            let snap_min = if was_collapsed {
                state.bound(state.threshold)
            } else {
                state.min
            };
            let next = state.closest_snap(size, snap_min).unwrap_or(size);
            state.set_size(next);
        }
    }
}

/// Provide the bounded size and collapse state used by a ResizeHandle.
/// The caller owns the sized element and sets its dimensions from the region.
pub fn use_resizable(options: ResizableOptions) -> ResizableRegion {
    let mut state = use_signal(|| RegionState::new(&options));
    let measurement = use_basis(options.basis_id.clone(), options.direction);
    use_effect(use_reactive(&options, move |options| {
        let measurement = measurement();
        let mut next = state.peek().clone();
        next.sync(&options, measurement);
        // Invalid external floats can compare unequal to themselves. Do not
        // turn an unchanged resolved fallback into a render/effect loop.
        if *state.peek() != next {
            state.set(next);
        }
    }));
    ResizableRegion(state)
}

fn use_basis(id: Option<String>, direction: ResizeDirection) -> Signal<Option<f64>> {
    let mut measurement = use_signal(|| None::<f64>);
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut generation = use_signal(|| 0_u64);
    use_effect(use_reactive(&(id, direction), move |(id, direction)| {
        let current = generation.peek().wrapping_add(1);
        generation.set(current);
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
        measurement.set(None);
        let mut eval = document::eval(concat!(
            include_str!("../utils/shared_resize_observer.js"),
            "\n",
            include_str!("resizable_model.js"),
            "\n",
            include_str!("measure_resize_basis.js"),
        ));
        let _ = eval.send((id, direction == ResizeDirection::Vertical));
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(next) = eval.recv::<Option<f64>>().await {
                if *generation.peek() != current {
                    break;
                }
                if *measurement.peek() != next {
                    measurement.set(next);
                }
            }
        });
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    measurement
}
