use super::SnapPages;

#[derive(Clone, Copy)]
pub(super) struct Stops {
    pub(super) before: f64,
    pub(super) anchor: f64,
    pub(super) after: f64,
}

impl Stops {
    pub(super) fn around(stops: &[f64], origin: f64, width: f64, pages: SnapPages) -> Self {
        let index = nearest(stops, origin);
        let anchor = stops[index];
        let previous = index.saturating_sub(1);
        let next = (index + 1).min(stops.len() - 1);
        let (before, after) = match pages {
            SnapPages::Item => (previous, next),
            SnapPages::View => (
                previous.min(nearest(stops, anchor - width)),
                next.max(nearest(stops, anchor + width)),
            ),
        };
        Self {
            before: stops[before],
            anchor,
            after: stops[after],
        }
    }

    pub(super) fn constrain(self, origin: f64, distance: f64) -> f64 {
        (origin + distance).clamp(origin.min(self.before), origin.max(self.after))
    }

    pub(super) fn target(self, projected: f64) -> f64 {
        // Start with the anchor so a tie never forces a page turn.
        let stops = [self.anchor, self.before, self.after];
        stops[nearest(&stops, projected)]
    }
}

fn nearest(stops: &[f64], target: f64) -> usize {
    let mut best = 0;
    for (index, stop) in stops.iter().enumerate().skip(1) {
        if (stop - target).abs() < (stops[best] - target).abs() {
            best = index;
        }
    }
    best
}

pub(super) fn is_precise_delta(delta: f64, legacy: Option<f64>) -> bool {
    let Some(legacy) = legacy else { return false };
    if delta == 0.0 {
        return legacy == 0.0;
    }
    let fraction = (delta - delta.round()).abs();
    if (fraction > 0.0 && fraction < 0.01)
        || (legacy != 0.0 && legacy % 120.0 == 0.0 && delta % 40.0 == 0.0)
    {
        return false;
    }
    let scaled = 3.0 * delta.abs();
    (legacy.abs() - scaled).abs() <= 1.5f64.max(0.05 * scaled)
}

#[cfg(test)]
mod tests {
    use super::{SnapPages, Stops, is_precise_delta};

    #[test]
    fn different_item_widths_produce_different_item_and_view_turns() {
        let positions = [0.0, 94.0, 230.0, 310.0, 490.0, 611.0];
        let item = Stops::around(&positions, 240.0, 250.0, SnapPages::Item);
        let view = Stops::around(&positions, 240.0, 250.0, SnapPages::View);
        assert_eq!((item.before, item.anchor, item.after), (94.0, 230.0, 310.0));
        assert_eq!((view.before, view.anchor, view.after), (0.0, 230.0, 490.0));
        assert_eq!(item.constrain(240.0, 900.0), 310.0);
        assert_eq!(view.constrain(240.0, -900.0), 0.0);
    }

    #[test]
    fn a_flick_is_limited_to_its_neighbor_and_ties_keep_the_current_anchor() {
        let first = Stops::around(&[0.0, 80.0, 95.0], 3.0, 40.0, SnapPages::View);
        assert_eq!(first.target(-900.0), 0.0);
        assert_eq!(first.target(40.0), 0.0);
        assert_eq!(first.target(900.0), 80.0);
        let last = Stops::around(&[0.0, 80.0, 95.0], 90.0, 10.0, SnapPages::Item);
        assert_eq!(last.target(900.0), 95.0);
    }

    #[test]
    fn ambiguous_mouse_notches_and_fraction_noise_keep_native_handling() {
        assert!(is_precise_delta(-14.5, Some(43.5)));
        assert!(is_precise_delta(0.0, Some(0.0)));
        assert!(!is_precise_delta(40.0, Some(-120.0)));
        assert!(!is_precise_delta(29.005, Some(-87.015)));
        assert!(!is_precise_delta(30.0, Some(-50.0)));
        assert!(!is_precise_delta(30.0, None));
    }
}
