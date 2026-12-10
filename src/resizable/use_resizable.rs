use dioxus::prelude::*;

use super::ResizeDirection;
use super::utils::percent as bounded_percent;
pub use super::utils::{ResizePercentLimit, ResizeSize, pixel};

const FALLBACK_BASIS: f64 = 1200.0;

/// Construct a relative size (for example, `40.0` means 40 percent).
pub const fn percent(value: f64, limit: Option<ResizePercentLimit>) -> ResizeSize {
    match limit {
        Some(limit) => bounded_percent(value, limit),
        None => ResizeSize::Percent(value, None),
    }
}

fn nonnegative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Sizing and collapse configuration for a ResizeHandle region.
#[derive(Clone, PartialEq)]
pub struct ResizableOptions {
    /// Must match the handle's direction.
    pub direction: ResizeDirection,
    /// Initial size; a percentage is resolved once against the initial measurement.
    pub default_size: ResizeSize,
    /// Minimum size, recomputed when the basis changes.
    pub min_size: ResizeSize,
    /// Maximum size, recomputed when the basis changes; `None` is unbounded.
    pub max_size: Option<ResizeSize>,
    /// ID of the sizing container; omit to use the viewport.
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
            default_size: pixel(250.0),
            min_size: pixel(50.0),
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
        let mut state = self.0.write();
        let previous = state.size;
        state.collapse_from(previous);
    }

    /// Restore the size saved before collapse within the current bounds.
    pub fn expand(mut self) {
        let mut state = self.0.write();
        if state.is_collapsed {
            let previous = state.previous_size;
            state.set_size(previous);
        }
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

pub(super) struct RegionState {
    pub(super) direction: ResizeDirection,
    pub(super) size: f64,
    pub(super) min: f64,
    pub(super) max: Option<f64>,
    pub(super) basis: f64,
    pub(super) is_collapsed: bool,
    pub(super) collapsible: bool,
    threshold: f64,
    previous_size: f64,
    snaps: Vec<f64>,
    has_initial_size: bool,
}

impl RegionState {
    fn new(options: &ResizableOptions) -> Self {
        let mut state = Self {
            direction: options.direction,
            size: 0.0,
            min: 0.0,
            max: None,
            basis: FALLBACK_BASIS,
            is_collapsed: false,
            collapsible: false,
            threshold: 0.0,
            previous_size: 0.0,
            snaps: Vec::new(),
            has_initial_size: false,
        };
        state.sync(options, None);
        state
    }

    fn sync(&mut self, options: &ResizableOptions, measured_basis: Option<f64>) {
        self.direction = options.direction;
        self.collapsible = options.collapsible;
        self.threshold = nonnegative(options.collapse_threshold);
        // Keep the last real sizing basis while its element is temporarily unavailable.
        self.basis = measured_basis.unwrap_or(self.basis);
        self.max = options.max_size.and_then(|max| max.resolve(self.basis));
        self.min = options
            .min_size
            .resolve(self.basis)
            .unwrap_or(50.0)
            .min(self.max.unwrap_or(f64::INFINITY));
        self.snaps = options
            .snaps
            .iter()
            .copied()
            .filter(|point| point.is_finite())
            .map(|point| self.bound(point))
            .collect();
        self.snaps.sort_by(f64::total_cmp);
        self.snaps.dedup();
        if !self.has_initial_size {
            self.size = self.snap(options.default_size.resolve(self.basis).unwrap_or(250.0));
            self.has_initial_size = measured_basis.is_some()
                || matches!(options.default_size, ResizeSize::Pixels(_)
                if !matches!(options.min_size, ResizeSize::Percent(..)) &&
                    !matches!(options.max_size, Some(ResizeSize::Percent(..))));
        } else if !self.is_collapsed {
            self.size = self.bound(self.size);
        } else if !self.collapsible {
            self.set_size(self.previous_size);
        }
    }

    fn bound(&self, size: f64) -> f64 {
        size.clamp(self.min, self.max.unwrap_or(f64::INFINITY))
    }

    fn snap(&self, size: f64) -> f64 {
        let size = self.bound(size);
        self.closest_snap(size, self.min).unwrap_or(size)
    }

    fn closest_snap(&self, size: f64, min: f64) -> Option<f64> {
        self.snaps
            .iter()
            .copied()
            .filter(|&point| point >= min)
            .min_by(|a, b| (a - size).abs().total_cmp(&(b - size).abs()))
    }

    fn set_size(&mut self, size: f64) {
        self.has_initial_size = true;
        self.is_collapsed = false;
        self.size = self.bound(size);
    }

    fn collapse_from(&mut self, previous: f64) {
        if self.collapsible && !self.is_collapsed {
            self.has_initial_size = true;
            self.previous_size = previous;
            self.is_collapsed = true;
            self.size = 0.0;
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
        state.write().sync(&options, measurement);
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
        let mut eval = document::eval(include_str!("measure_resize_basis.js"));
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

#[cfg(test)]
mod tests {
    use super::{RegionState, ResizableOptions, ResizePercentLimit, percent, pixel};

    #[test]
    fn percentage_default_resolves_once_and_live_bounds_clamp_selection() {
        let options = ResizableOptions {
            default_size: "40%".parse().unwrap(),
            min_size: "10%".parse().unwrap(),
            max_size: Some("80%".parse().unwrap()),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        state.sync(&options, Some(500.0));
        assert_eq!(
            (state.size, state.min, state.max),
            (200.0, 50.0, Some(400.0))
        );
        state.sync(&options, Some(1000.0));
        assert_eq!(
            (state.size, state.min, state.max),
            (200.0, 100.0, Some(800.0))
        );
        state.sync(&options, Some(3000.0));
        assert_eq!(state.size, 300.0);
        state.sync(&options, Some(100.0));
        assert_eq!((state.size, state.min, state.max), (80.0, 10.0, Some(80.0)));
        state.sync(&options, Some(1000.0));
        assert_eq!(state.size, 100.0);
    }

    #[test]
    fn pixel_default_stays_selected_when_percentage_bounds_first_measure() {
        let options = ResizableOptions {
            default_size: pixel(200.0),
            min_size: "10%".parse().unwrap(),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        state.sync(&options, Some(500.0));
        assert_eq!(state.size, 200.0);
        state.set_size(275.0);
        state.sync(&options, Some(1000.0));
        assert_eq!(state.size, 275.0);
    }

    #[test]
    fn percentage_pixel_limits_remain_live_without_reselecting_default() {
        let options = ResizableOptions {
            default_size: percent(40.0, Some(ResizePercentLimit::Floor(333.0))),
            min_size: percent(40.0, Some(ResizePercentLimit::Floor(333.0))),
            max_size: Some(percent(90.0, Some(ResizePercentLimit::Ceiling(900.0)))),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        state.sync(&options, Some(500.0));
        assert_eq!(
            (state.size, state.min, state.max),
            (333.0, 333.0, Some(450.0))
        );
        state.sync(&options, Some(2000.0));
        assert_eq!(
            (state.size, state.min, state.max),
            (800.0, 800.0, Some(900.0))
        );
        state.sync(&options, None);
        assert_eq!(state.size, 800.0);
        state.sync(&options, Some(500.0));
        assert_eq!(
            (state.size, state.min, state.max),
            (450.0, 333.0, Some(450.0))
        );
    }
}
