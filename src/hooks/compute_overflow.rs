/// Fit the pinned helper's single-row subset without allocating a reordered row.
/// `from_start` collapses the leading items, so the trailing widths fit first.
pub(crate) fn fit_single_row(
    widths: &[f64],
    available: f64,
    gap: f64,
    indicator_width: f64,
    minimum: usize,
    from_start: bool,
) -> usize {
    let floor = minimum.min(widths.len());
    let mut used = 0.0;
    let mut count = 0;
    while count < widths.len() {
        let index = if from_start {
            widths.len() - count - 1
        } else {
            count
        };
        let candidate = used + widths[index] + if count > 0 { gap } else { 0.0 };
        let reserve = if count + 1 == widths.len() {
            0.0
        } else {
            indicator_width
                + if count > 0 || indicator_width > 0.0 {
                    gap
                } else {
                    0.0
                }
        };
        if candidate + reserve > available && count >= floor {
            break;
        }
        used = candidate;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::fit_single_row;

    #[test]
    fn complete_row_does_not_reserve_a_redundant_indicator() {
        assert_eq!(fit_single_row(&[30.0, 30.0], 65.0, 5.0, 20.0, 0, false), 2);
        assert_eq!(fit_single_row(&[30.0, 30.0], 64.0, 5.0, 20.0, 0, false), 1);
    }

    #[test]
    fn collapse_side_changes_which_widths_survive() {
        assert_eq!(
            fit_single_row(&[60.0, 20.0, 20.0], 50.0, 0.0, 5.0, 0, false),
            0
        );
        assert_eq!(
            fit_single_row(&[60.0, 20.0, 20.0], 50.0, 0.0, 5.0, 0, true),
            2
        );
    }

    #[test]
    fn mandatory_items_survive_even_without_space() {
        assert_eq!(
            fit_single_row(&[40.0, 40.0, 40.0], 0.0, 4.0, 12.0, 2, false),
            2
        );
        assert_eq!(fit_single_row(&[40.0], 0.0, 4.0, 12.0, 5, false), 1);
        assert_eq!(fit_single_row(&[], 0.0, 4.0, 12.0, 5, false), 0);
    }

    #[test]
    fn zero_and_fractional_widths_keep_the_source_gap_rules() {
        assert_eq!(
            fit_single_row(&[0.0, 1.25, 1.25], 3.0, 0.25, 0.0, 0, false),
            3
        );
        assert_eq!(
            fit_single_row(&[0.0, 1.25, 1.25], 2.99, 0.25, 0.0, 0, false),
            2
        );
    }
}
