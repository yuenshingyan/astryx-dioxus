use dioxus::prelude::*;

use super::ResizeDirection;
use super::create_resizable::RegionState;
use super::resizable_model::{
    DEFAULT_MIN, DEFAULT_SIZE_FALLBACK, load_persisted_state, persist_state,
};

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

/// Who owns the single region's collapse state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeCollapseControl {
    /// The region owns collapse; persistence wins over this initial value.
    Uncontrolled { default_is_collapsed: bool },
    /// The caller owns collapse. Requests report without changing this value.
    Controlled {
        is_collapsed: bool,
        /// Initial uncontrolled fallback, retained if control is later released.
        default_is_collapsed: bool,
    },
}

impl ResizeCollapseControl {
    /// Caller-controlled collapse with the source's initially expanded fallback.
    pub const fn controlled(is_collapsed: bool) -> Self {
        Self::Controlled {
            is_collapsed,
            default_is_collapsed: false,
        }
    }
}

impl Default for ResizeCollapseControl {
    fn default() -> Self {
        Self::Uncontrolled {
            default_is_collapsed: false,
        }
    }
}

/// Additive single-region configuration with persistence and caller callbacks.
///
/// Construct with [`Self::new`]. The existing [`ResizableOptions`] literal and
/// [`use_resizable`] entry point remain unchanged.
#[derive(Clone, PartialEq)]
pub struct UseResizableSingleConfig {
    options: ResizableOptions,
    auto_save_id: Option<String>,
    collapse_control: ResizeCollapseControl,
    on_size_change: Option<EventHandler<f64>>,
    on_collapse_change: Option<EventHandler<bool>>,
}

impl Default for UseResizableSingleConfig {
    fn default() -> Self {
        Self::new(ResizableOptions::default())
    }
}

impl UseResizableSingleConfig {
    /// Configure sizing using the existing options and default uncontrolled collapse.
    pub fn new(options: ResizableOptions) -> Self {
        Self {
            options,
            auto_save_id: None,
            collapse_control: ResizeCollapseControl::default(),
            on_size_change: None,
            on_collapse_change: None,
        }
    }

    /// Persist expanded size and collapse under the source localStorage key prefix.
    /// An empty key disables persistence. Storage failures are best-effort.
    pub fn with_auto_save_id(mut self, id: impl Into<String>) -> Self {
        self.auto_save_id = Some(id.into());
        self
    }

    /// Select caller-controlled or initially uncontrolled collapse.
    pub fn with_collapse_control(mut self, control: ResizeCollapseControl) -> Self {
        self.collapse_control = control;
        self
    }

    /// Report interaction sizes; measurement/configuration corrections do not report.
    pub fn with_on_size_change(mut self, callback: EventHandler<f64>) -> Self {
        self.on_size_change = Some(callback);
        self
    }

    /// Report collapse/expand requests before the corresponding size callback.
    pub fn with_on_collapse_change(mut self, callback: EventHandler<bool>) -> Self {
        self.on_collapse_change = Some(callback);
        self
    }
}

#[derive(Clone)]
struct SingleBehavior {
    config: UseResizableSingleConfig,
    written: Option<(String, f64, bool)>,
}

#[derive(Clone, Copy)]
enum Notification {
    None,
    Size(f64),
    Collapse { is_collapsed: bool, size: f64 },
}

#[derive(Clone, Copy, PartialEq)]
struct RegionInputs {
    options: Signal<ResizableOptions>,
    measurement: Signal<Option<f64>>,
}

/// Reactive region owned by [`use_resizable`]. Pass the same region to the handle
/// and read its size to lay out the controlled element.
#[derive(Clone, Copy, PartialEq)]
pub struct ResizableRegion(
    Signal<RegionState>,
    Option<Signal<SingleBehavior>>,
    RegionInputs,
);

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
        let notification = {
            let mut state = self.0.write();
            if state.collapsible && !state.is_collapsed {
                state.collapse();
                Notification::Collapse {
                    is_collapsed: true,
                    size: 0.0,
                }
            } else {
                Notification::None
            }
        };
        self.finish(notification);
    }

    /// Restore the size saved before collapse within the current bounds.
    pub fn expand(mut self) {
        let notification = {
            let mut state = self.0.write();
            let was_collapsed = state.is_collapsed;
            state.expand();
            if was_collapsed {
                Notification::Collapse {
                    is_collapsed: false,
                    size: state.previous_size,
                }
            } else {
                Notification::Size(state.previous_size)
            }
        };
        self.finish(notification);
    }

    /// Resize to a bounded, snapped size in pixels.
    pub fn resize(mut self, size: f64) {
        if !size.is_finite() || (self.1.is_some() && size < 0.0) {
            return;
        }
        let notification = {
            let mut state = self.0.write();
            let was_collapsed = state.is_collapsed;
            let snapped = state.snap(size);
            state.set_size(snapped);
            if was_collapsed {
                Notification::Collapse {
                    is_collapsed: false,
                    size: snapped,
                }
            } else {
                Notification::Size(snapped)
            }
        };
        self.finish(notification);
    }

    fn finish(mut self, notification: Notification) {
        self.persist();
        let Some(behavior) = self.1 else {
            return;
        };
        let (on_collapse, on_size) = {
            let behavior = behavior.peek();
            (
                behavior.config.on_collapse_change,
                behavior.config.on_size_change,
            )
        };
        match notification {
            Notification::None => {}
            Notification::Size(size) => {
                if let Some(callback) = on_size {
                    callback.call(size);
                }
            }
            Notification::Collapse { is_collapsed, size } => {
                if let Some(callback) = on_collapse {
                    callback.call(is_collapsed);
                }
                if let Some(callback) = on_size {
                    callback.call(size);
                }
            }
        }
    }

    fn persist(&mut self) {
        let Some(mut behavior) = self.1 else {
            return;
        };
        let Ok(state) = self.0.try_peek() else {
            return;
        };
        let Some((size, is_collapsed)) = state.persistence_value() else {
            return;
        };
        drop(state);
        let write = {
            let Ok(mut behavior) = behavior.try_write() else {
                return;
            };
            let Some(key) = behavior
                .config
                .auto_save_id
                .as_ref()
                .filter(|key| !key.is_empty())
            else {
                return;
            };
            let next = (key.clone(), size, is_collapsed);
            if behavior.written.as_ref() == Some(&next) {
                return;
            }
            behavior.written = Some(next.clone());
            next
        };
        persist_state(&write.0, write.1, write.2);
    }

    fn current_inputs(self) -> Option<(ResizableOptions, Option<f64>)> {
        let options = self.2.options.try_peek().ok()?.clone();
        let measurement = *self.2.measurement.try_peek().ok()?;
        Some((options, measurement))
    }

    pub(super) fn begin_gesture(mut self) {
        let inputs = self.current_inputs();
        let mut state = self.0.write();
        if let Some((options, measurement)) = inputs {
            state.sync(&options, measurement);
        }
        state.begin_gesture();
    }

    pub(super) fn end_gesture(mut self) {
        let inputs = self.current_inputs();
        if let Ok(mut state) = self.0.try_write() {
            if !state.end_gesture() {
                return;
            }
            if let Some((options, measurement)) = inputs {
                state.sync(&options, measurement);
            }
        } else {
            return;
        }
        // The source forces one final write even for a no-movement gesture.
        // A still-missing real basis leaves this write pending, not fabricated.
        if let Some(mut behavior) = self.1
            && let Ok(mut behavior) = behavior.try_write()
        {
            behavior.written = None;
        }
        self.persist();
    }

    pub(super) fn with_state<T>(self, read: impl FnOnce(&RegionState) -> T) -> T {
        read(&self.0.read())
    }

    pub(super) fn arrow(mut self, grows: bool, shifted: bool) {
        let notification = {
            let mut state = self.0.write();
            let step = if shifted { 50.0 } else { 10.0 };
            if state.is_collapsed {
                if grows {
                    let size = state.bound((state.min + step).max(state.threshold));
                    let next = state
                        .closest_snap(size, state.bound(state.threshold))
                        .unwrap_or(size);
                    state.set_size(next);
                    Notification::Collapse {
                        is_collapsed: false,
                        size: next,
                    }
                } else {
                    Notification::None
                }
            } else {
                let next = if state.snaps.is_empty() {
                    Some(state.size + if grows { step } else { -step })
                } else {
                    let count = if shifted { 2 } else { 1 };
                    if grows {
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
                    }
                };
                if let Some(next) = next {
                    if !grows && state.collapsible && next < state.threshold {
                        let previous = state.size;
                        state.collapse_from(previous);
                        Notification::Collapse {
                            is_collapsed: true,
                            size: 0.0,
                        }
                    } else {
                        state.set_size(next);
                        Notification::Size(state.previous_size)
                    }
                } else {
                    Notification::None
                }
            }
        };
        self.finish(notification);
    }

    pub(super) fn jump(mut self, is_end: bool) {
        let state = self.0.peek();
        let next = if is_end { state.max } else { Some(state.min) };
        drop(state);
        if let Some(next) = next {
            if self.1.is_some() {
                self.resize(next);
            } else {
                self.0.write().set_size(next);
            }
        }
    }

    pub(super) fn drag(mut self, target: f64, start: f64, was_collapsed: bool, is_release: bool) {
        if !target.is_finite() {
            return;
        }
        let notification = {
            let mut state = self.0.write();
            if state.collapsible && target < state.threshold {
                if is_release || was_collapsed {
                    let previous = if was_collapsed {
                        state.previous_size
                    } else {
                        start
                    };
                    let can_close = !state.is_collapsed;
                    state.collapse_from(previous);
                    if can_close {
                        Notification::Collapse {
                            is_collapsed: true,
                            size: 0.0,
                        }
                    } else {
                        Notification::None
                    }
                } else {
                    let min = state.min;
                    let reopens = state.is_collapsed;
                    state.set_size(min);
                    if reopens {
                        Notification::Collapse {
                            is_collapsed: false,
                            size: min,
                        }
                    } else {
                        Notification::Size(min)
                    }
                }
            } else if is_release && self.1.is_some() {
                Notification::None
            } else {
                let size = state.bound(target);
                let snap_min = if was_collapsed {
                    state.bound(state.threshold)
                } else {
                    state.min
                };
                let next = state.closest_snap(size, snap_min).unwrap_or(size);
                let reopens = state.is_collapsed;
                state.set_size(next);
                if reopens {
                    Notification::Collapse {
                        is_collapsed: false,
                        size: next,
                    }
                } else {
                    Notification::Size(next)
                }
            }
        };
        self.finish(notification);
    }
}

/// Provide the bounded size and collapse state used by a ResizeHandle.
/// The caller owns the sized element and sets its dimensions from the region.
pub fn use_resizable(options: ResizableOptions) -> ResizableRegion {
    let mut state = use_signal(|| RegionState::new(&options));
    let mut current_options = use_signal(|| options.clone());
    let measurement = use_basis(options.basis_id.clone(), options.direction);
    let inputs = RegionInputs {
        options: current_options,
        measurement,
    };
    use_effect(use_reactive(&options, move |options| {
        let measurement = measurement();
        current_options.set(options.clone());
        let mut next = state.peek().clone();
        next.sync(&options, measurement);
        // Invalid external floats can compare unequal to themselves. Do not
        // turn an unchanged resolved fallback into a render/effect loop.
        if *state.peek() != next {
            state.set(next);
        }
    }));
    use_drop(move || ResizableRegion(state, None, inputs).end_gesture());
    ResizableRegion(state, None, inputs)
}

/// A source single region with opt-in persistence, collapse control and callbacks.
///
/// Persistence is synchronous in the browser and absent during server rendering.
/// The caller continues to own the sized element and application operations.
pub fn use_resizable_single(config: UseResizableSingleConfig) -> ResizableRegion {
    let initial_config = config.clone();
    let mut state = use_signal(|| {
        let persisted = initial_config
            .auto_save_id
            .as_deref()
            .filter(|key| !key.is_empty())
            .and_then(load_persisted_state);
        RegionState::new_single(
            &initial_config.options,
            initial_config.collapse_control,
            persisted,
        )
    });
    let mut behavior = use_signal(|| SingleBehavior {
        config: config.clone(),
        written: None,
    });
    let mut current_options = use_signal(|| config.options.clone());
    let measurement = use_basis(config.options.basis_id.clone(), config.options.direction);
    let inputs = RegionInputs {
        options: current_options,
        measurement,
    };
    use_effect(use_reactive(&config, move |config| {
        let measurement = measurement();
        let changed_key = behavior.peek().config.auto_save_id != config.auto_save_id;
        let mut next = state.peek().clone();
        if changed_key {
            let persisted = config
                .auto_save_id
                .as_deref()
                .filter(|key| !key.is_empty())
                .and_then(load_persisted_state);
            next.update_persisted_observation(persisted);
        }
        next.set_collapse_control(config.collapse_control);
        current_options.set(config.options.clone());
        next.sync(&config.options, measurement);
        behavior.write().config = config;
        if *state.peek() != next {
            state.set(next);
        }
        ResizableRegion(state, Some(behavior), inputs).persist();
    }));
    use_drop(move || ResizableRegion(state, Some(behavior), inputs).end_gesture());
    ResizableRegion(state, Some(behavior), inputs)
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
