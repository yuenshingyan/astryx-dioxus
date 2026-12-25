pub(super) fn fit_list(
    widths: &[f64],
    available: f64,
    gap: f64,
    indicator: Option<f64>,
    floor: usize,
    cap: usize,
    is_from_start: bool,
) -> usize {
    let floor = floor.min(widths.len());
    let mut count = cap.clamp(floor, widths.len());
    let width_at = |index| {
        if is_from_start {
            widths[widths.len() - 1 - index]
        } else {
            widths[index]
        }
    };
    let mut width = (0..count).map(width_at).fold(0.0, |sum, item| sum + item);
    while count > floor {
        let shown_indicator = indicator.filter(|_| count < widths.len());
        let gaps = (count + usize::from(shown_indicator.is_some())).saturating_sub(1);
        // Fractional layout can leave two nominally equal measurements slightly apart.
        if width + gaps as f64 * gap + shown_indicator.unwrap_or_default() <= available + 0.01 {
            break;
        }
        count -= 1;
        width -= width_at(count);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::fit_list;

    #[test]
    fn cap_reserves_the_indicator_and_collapse_direction_selects_the_retained_edge() {
        let widths = [24.0, 30.0, 50.0];
        assert_eq!(fit_list(&widths, 74.0, 5.0, Some(10.0), 0, 2, false), 2);
        assert_eq!(fit_list(&widths, 74.0, 5.0, Some(10.0), 0, 2, true), 1);
        assert_eq!(fit_list(&widths, 74.0, 5.0, Some(20.0), 0, 2, false), 1);
    }

    #[test]
    fn a_zero_width_indicator_still_needs_its_gap_and_the_floor_can_overhang() {
        let widths = [24.0, 30.0];
        assert_eq!(fit_list(&widths, 24.0, 5.0, None, 0, 1, false), 1);
        assert_eq!(fit_list(&widths, 24.0, 5.0, Some(0.0), 0, 1, false), 0);
        assert_eq!(fit_list(&widths, 0.0, 5.0, Some(0.0), 1, 0, false), 1);
    }

    #[test]
    fn exact_fit_after_rounding_omits_the_indicator() {
        let widths = [19.125, 20.875];
        assert_eq!(fit_list(&widths, 42.495, 2.5, Some(100.0), 0, 2, false), 2);
        assert_eq!(fit_list(&widths, 42.48, 2.5, Some(100.0), 0, 2, false), 0);
    }
}
