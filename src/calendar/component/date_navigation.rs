use super::{DateParts, LAST_MONTH, month_index, month_length, year_month};

pub(in crate::calendar) fn offset_days(date: DateParts, offset: isize) -> Option<DateParts> {
    // Grid keys move at most one week, so only a single month boundary can be crossed.
    let (year, month, day) = date;
    let day = day as isize + offset;
    let length = month_length(year, month) as isize;
    if day < 1 {
        let (year, month) = year_month(month_index(date).checked_sub(1)?);
        Some((
            year,
            month,
            month_length(year, month).checked_add_signed(day)?,
        ))
    } else if day > length {
        let index = month_index(date) + 1;
        let (year, month) = year_month(index);
        (index <= LAST_MONTH).then_some((year, month, (day - length) as usize))
    } else {
        Some((year, month, day as usize))
    }
}

pub(super) fn offset_months(date: DateParts, step: isize) -> Option<DateParts> {
    let target = month_index(date).checked_add_signed(step)?;
    if target > LAST_MONTH {
        return None;
    }
    let (year, month) = year_month(target);
    Some((year, month, date.2.min(month_length(year, month))))
}

#[cfg(test)]
mod tests {
    use super::{offset_days, offset_months};

    #[test]
    fn grid_keys_cross_months_and_years_without_leaving_the_iso_domain() {
        assert_eq!(offset_days((2024, 3, 1), -1), Some((2024, 2, 29)));
        assert_eq!(offset_days((1900, 3, 1), -1), Some((1900, 2, 28)));
        assert_eq!(offset_days((2024, 1, 2), -7), Some((2023, 12, 26)));
        assert_eq!(offset_days((2024, 12, 28), 7), Some((2025, 1, 4)));
        assert_eq!(offset_days((1, 1, 1), -1), None);
        assert_eq!(offset_days((9999, 12, 31), 1), None);
    }

    #[test]
    fn paging_clips_the_day_to_the_target_month_and_rejects_year_overflow() {
        assert_eq!(offset_months((2024, 1, 31), 1), Some((2024, 2, 29)));
        assert_eq!(offset_months((2024, 2, 29), 12), Some((2025, 2, 28)));
        assert_eq!(offset_months((2025, 3, 31), -1), Some((2025, 2, 28)));
        assert_eq!(offset_months((1, 1, 1), -12), None);
        assert_eq!(offset_months((9999, 12, 31), 1), None);
    }
}
