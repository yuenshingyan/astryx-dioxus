use super::ResizeDirection;
use super::resizable_model::{DEFAULT_MIN, DEFAULT_SIZE_FALLBACK, SERVER_BASIS};
use super::use_resizable::ResizableOptions;

#[derive(Clone, Copy, PartialEq)]
enum InitialDefault {
    Pending,
    Final(f64),
}

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Pending,
    Committed(f64),
}

#[derive(Clone, Copy, PartialEq)]
struct Bounds {
    min: f64,
    max: Option<f64>,
}

#[derive(Clone, PartialEq)]
pub(super) struct RegionState {
    pub(super) direction: ResizeDirection,
    pub(super) size: f64,
    pub(super) min: f64,
    pub(super) max: Option<f64>,
    pub(super) basis: f64,
    pub(super) is_collapsed: bool,
    pub(super) collapsible: bool,
    pub(super) threshold: f64,
    pub(super) previous_size: f64,
    pub(super) snaps: Vec<f64>,
    initial_default: InitialDefault,
    selection: Selection,
    committed_bounds: Option<Bounds>,
}

fn nonnegative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

impl RegionState {
    pub(super) fn new(options: &ResizableOptions) -> Self {
        let mut state = Self {
            direction: options.direction,
            size: 0.0,
            min: 0.0,
            max: None,
            basis: SERVER_BASIS,
            is_collapsed: false,
            collapsible: false,
            threshold: 0.0,
            previous_size: 0.0,
            snaps: Vec::new(),
            initial_default: InitialDefault::Pending,
            selection: Selection::Pending,
            committed_bounds: None,
        };
        state.sync(options, None);
        state
    }

    pub(super) fn sync(&mut self, options: &ResizableOptions, measured_basis: Option<f64>) {
        self.direction = options.direction;
        self.collapsible = options.collapsible;
        self.threshold = nonnegative(options.collapse_threshold);
        let needs_basis = options.min_size.depends_on_basis()
            || options.max_size.is_some_and(|size| size.depends_on_basis())
            || (self.initial_default == InitialDefault::Pending
                && options.default_size.depends_on_basis());
        let measured_basis = measured_basis.filter(|basis| basis.is_finite() && *basis > 0.0);
        let is_basis_measured = measured_basis.is_some() || !needs_basis;
        self.basis = measured_basis.unwrap_or(SERVER_BASIS);
        self.max = options.max_size.and_then(|max| max.resolve(self.basis));
        self.min = options
            .min_size
            .resolve(self.basis)
            .unwrap_or(DEFAULT_MIN)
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

        let default_px = match self.initial_default {
            InitialDefault::Final(value) => value,
            InitialDefault::Pending => {
                let value = options
                    .default_size
                    .resolve(self.basis)
                    .unwrap_or(DEFAULT_SIZE_FALLBACK);
                if is_basis_measured {
                    self.initial_default = InitialDefault::Final(value);
                }
                value
            }
        };
        if self.selection == Selection::Pending && is_basis_measured {
            self.selection = Selection::Committed(self.snap(default_px));
        }
        let bounds = Bounds {
            min: self.min,
            max: self.max,
        };
        // Temporary bounds affect the paint, not the recorded selection or
        // the last real bounds against which that selection was committed.
        if is_basis_measured && self.committed_bounds != Some(bounds) {
            self.committed_bounds = Some(bounds);
            if let Selection::Committed(value) = self.selection {
                self.selection = Selection::Committed(self.snap(value));
            }
        }
        let selected = match self.selection {
            Selection::Pending => default_px,
            Selection::Committed(value) => value,
        };
        self.previous_size = self.snap(selected);
        if !self.collapsible {
            self.is_collapsed = false;
        }
        self.size = if self.is_collapsed {
            0.0
        } else {
            self.previous_size
        };
    }

    pub(super) fn bound(&self, size: f64) -> f64 {
        size.clamp(self.min, self.max.unwrap_or(f64::INFINITY))
    }

    pub(super) fn snap(&self, size: f64) -> f64 {
        let size = self.bound(size);
        self.closest_snap(size, self.min).unwrap_or(size)
    }

    pub(super) fn closest_snap(&self, size: f64, min: f64) -> Option<f64> {
        self.snaps
            .iter()
            .copied()
            .filter(|&point| point >= min)
            .min_by(|a, b| (a - size).abs().total_cmp(&(b - size).abs()))
    }

    pub(super) fn set_size(&mut self, size: f64) {
        self.is_collapsed = false;
        self.size = self.bound(size);
        self.previous_size = self.size;
        self.selection = Selection::Committed(self.size);
    }

    pub(super) fn collapse(&mut self) {
        if self.collapsible && !self.is_collapsed {
            self.previous_size = self.size;
            self.is_collapsed = true;
            self.size = 0.0;
        }
    }

    pub(super) fn expand(&mut self) {
        if self.is_collapsed {
            self.is_collapsed = false;
            self.size = self.previous_size;
        }
    }

    pub(super) fn collapse_from(&mut self, previous: f64) {
        if self.collapsible && !self.is_collapsed {
            self.selection = Selection::Committed(self.bound(previous));
            self.previous_size = self.bound(previous);
            self.is_collapsed = true;
            self.size = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RegionState;
    use crate::{ResizableOptions, percent, pixel};

    fn percentage_bounds(default_size: f64) -> ResizableOptions {
        ResizableOptions {
            default_size: pixel(default_size),
            min_size: percent(25.0, None),
            max_size: Some(percent(50.0, None)),
            basis_id: Some("basis".into()),
            ..ResizableOptions::default()
        }
    }

    #[test]
    fn temporary_minimum_paints_without_replacing_the_selection() {
        let options = percentage_bounds(250.0);
        let mut state = RegionState::new(&options);
        assert_eq!(state.size, 300.0);
        state.sync(&options, Some(600.0));
        assert_eq!(state.size, 250.0);
        state.sync(&options, None);
        assert_eq!(state.size, 300.0);
        state.sync(&options, Some(600.0));
        assert_eq!(state.size, 250.0);
    }

    #[test]
    fn temporary_maximum_does_not_commit_its_clamp() {
        let options = percentage_bounds(1000.0);
        let mut state = RegionState::new(&options);
        state.sync(&options, Some(3000.0));
        assert_eq!(state.size, 1000.0);
        state.sync(&options, Some(0.0));
        assert_eq!(state.size, 600.0);
        state.sync(&options, Some(3000.0));
        assert_eq!(state.size, 1000.0);
    }

    #[test]
    fn changed_real_bounds_commit_the_clamp_once() {
        let options = percentage_bounds(250.0);
        let mut state = RegionState::new(&options);
        state.sync(&options, Some(600.0));
        state.sync(&options, Some(400.0));
        assert_eq!(state.size, 200.0);
        state.sync(&options, None);
        assert_eq!(state.size, 300.0);
        state.sync(&options, Some(600.0));
        assert_eq!(state.size, 200.0);
    }

    #[test]
    fn collapse_while_pending_does_not_select_the_temporary_default() {
        let options = ResizableOptions {
            default_size: percent(50.0, None),
            min_size: pixel(0.0),
            collapsible: true,
            basis_id: Some("late".into()),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        assert_eq!(state.size, 600.0);
        state.collapse();
        state.sync(&options, Some(333.0));
        assert_eq!(state.size, 0.0);
        state.expand();
        assert_eq!(state.size, 167.0);
    }

    #[test]
    fn explicit_selection_before_measurement_survives_default_resolution() {
        let options = ResizableOptions {
            default_size: percent(50.0, None),
            min_size: pixel(0.0),
            basis_id: Some("late".into()),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        state.set_size(93.0);
        state.sync(&options, Some(333.0));
        assert_eq!(state.size, 93.0);
    }

    #[test]
    fn first_real_default_is_final_across_default_and_basis_changes() {
        let mut options = ResizableOptions {
            default_size: percent(50.0, None),
            min_size: pixel(0.0),
            basis_id: Some("late".into()),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        options.default_size = percent(40.0, None);
        state.sync(&options, None);
        assert_eq!(state.size, 480.0);
        state.sync(&options, Some(333.0));
        assert_eq!(state.size, 133.0);
        options.default_size = percent(80.0, None);
        state.sync(&options, Some(500.0));
        assert_eq!(state.size, 133.0);
    }

    #[test]
    fn invalid_percentage_default_does_not_need_a_basis() {
        let mut options = ResizableOptions {
            default_size: percent(101.0, None),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        assert_eq!(state.size, 250.0);
        options.default_size = pixel(600.0);
        state.sync(&options, None);
        assert_eq!(state.size, 250.0);
    }

    #[test]
    fn snap_only_projection_does_not_replace_the_recorded_selection() {
        let mut options = ResizableOptions {
            default_size: pixel(300.0),
            min_size: pixel(0.0),
            max_size: Some(pixel(1000.0)),
            ..ResizableOptions::default()
        };
        let mut state = RegionState::new(&options);
        options.snaps = vec![200.0, 400.0];
        state.sync(&options, None);
        assert_eq!(state.size, 200.0);
        options.snaps.clear();
        state.sync(&options, None);
        assert_eq!(state.size, 300.0);
    }
}
