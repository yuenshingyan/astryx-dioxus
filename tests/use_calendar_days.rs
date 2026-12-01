use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarSystem, InternationalizationProvider, PlainDate, UseCalendarDaysError,
    UseCalendarDaysOptions, use_calendar_days,
};

fn check_grid(check: fn()) {
    let mut dom = VirtualDom::new_with_props(
        |check: fn()| {
            check();
            rsx! { "checked grid" }
        },
        check,
    );
    dom.rebuild_in_place();
    assert!(render(&dom).contains("checked grid"));
}

#[test]
fn defaults_to_sunday_first_and_six_rows_with_real_filler_dates() {
    check_grid(|| {
        let grid = use_calendar_days(UseCalendarDaysOptions::new(2026, 1)).unwrap();
        assert_eq!(
            grid.day_names,
            ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        );
        assert_eq!(grid.total_cells(), 42);
        assert_eq!(grid.weeks().len(), 6);
        assert!(grid.weeks().flatten().eq(grid.days()));
        for (index, iso, date, is_outside) in [
            (
                0,
                "2025-12-28",
                PlainDate {
                    year: 2025,
                    month: 12,
                    day: 28,
                },
                true,
            ),
            (
                4,
                "2026-01-01",
                PlainDate {
                    year: 2026,
                    month: 1,
                    day: 1,
                },
                false,
            ),
            (
                35,
                "2026-02-01",
                PlainDate {
                    year: 2026,
                    month: 2,
                    day: 1,
                },
                true,
            ),
        ] {
            let cell = &grid.days()[index];
            assert_eq!(
                (&*cell.iso, cell.date, cell.day_number, cell.is_outside),
                (iso, date, date.day, is_outside)
            );
        }
    });
}

#[test]
fn every_week_start_rotates_the_names_and_columns_together() {
    check_grid(|| {
        for (week_starts_on, name, first_iso, leading) in [
            (0, "Sun", "2026-02-01", 0),
            (1, "Mon", "2026-01-26", 6),
            (2, "Tue", "2026-01-27", 5),
            (3, "Wed", "2026-01-28", 4),
            (4, "Thu", "2026-01-29", 3),
            (5, "Fri", "2026-01-30", 2),
            (6, "Sat", "2026-01-31", 1),
        ] {
            let grid = use_calendar_days(UseCalendarDaysOptions {
                week_starts_on,
                has_variable_row_count: true,
                ..UseCalendarDaysOptions::new(2026, 2)
            })
            .unwrap();
            assert_eq!(grid.day_names[0], name);
            assert_eq!(grid.days()[0].iso, first_iso);
            assert_eq!(
                grid.days().iter().take_while(|day| day.is_outside).count(),
                leading
            );
            assert_eq!(grid.days()[leading].iso, "2026-02-01");
            assert_eq!(grid.total_cells(), if leading == 0 { 28 } else { 35 });
        }
    });
}

#[test]
fn compact_rows_handle_leap_days_and_a_month_that_needs_six_weeks() {
    check_grid(|| {
        let compact = |year, month| {
            use_calendar_days(UseCalendarDaysOptions {
                has_variable_row_count: true,
                ..UseCalendarDaysOptions::new(year, month)
            })
            .unwrap()
        };
        let leap = compact(2024, 2);
        assert_eq!(leap.weeks().len(), 5);
        assert_eq!(leap.days()[32].iso, "2024-02-29");
        assert!(!leap.days()[32].is_outside);
        let six = compact(2026, 8); // Saturday the 1st followed by 30 more days.
        assert_eq!(six.weeks().len(), 6);
        assert_eq!(six.days()[36].iso, "2026-08-31");
        assert_eq!(six.days()[37].iso, "2026-09-01");
        assert!(six.days()[37].is_outside);
    });
}

#[test]
fn aligned_calendar_years_resolve_without_temporal_and_other_calendars_fall_back() {
    check_grid(|| {
        let gregorian = use_calendar_days(UseCalendarDaysOptions::new(2026, 2)).unwrap();
        for (calendar, year) in [
            ("iso8601", 2026),
            ("buddhist", 2569),
            ("roc", 115),
            ("japanese", 2026),
            ("hebrew", 2026),
            ("coptic", 2026),
            ("ethiopic", 2026),
        ] {
            let grid = use_calendar_days(UseCalendarDaysOptions {
                calendar: CalendarSystem(calendar),
                ..UseCalendarDaysOptions::new(year, 2)
            })
            .unwrap();
            assert_eq!(grid, gregorian, "{calendar}");
        }
        let constrained = use_calendar_days(UseCalendarDaysOptions::new(2026, 13)).unwrap();
        assert!(
            constrained
                .days()
                .iter()
                .any(|day| !day.is_outside && day.iso == "2026-12-01")
        );
    });
}

#[test]
fn invalid_boundary_options_are_reported() {
    check_grid(|| {
        assert_eq!(
            use_calendar_days(UseCalendarDaysOptions {
                week_starts_on: 7,
                ..UseCalendarDaysOptions::new(2026, 1)
            }),
            Err(UseCalendarDaysError::InvalidWeekStart)
        );
        for (year, month) in [(2026, 0), (i32::MAX, 1)] {
            assert_eq!(
                use_calendar_days(UseCalendarDaysOptions::new(year, month)),
                Err(UseCalendarDaysError::InvalidMonth)
            );
        }
    });
}

#[test]
fn provider_locale_controls_headers_but_not_numbering() {
    #[component]
    fn Headers() -> Element {
        let grid = use_calendar_days(UseCalendarDaysOptions {
            week_starts_on: 1,
            ..UseCalendarDaysOptions::new(2026, 12)
        })
        .unwrap();
        let names = grid.day_names.join("|");
        let first = &grid.days()[1];
        rsx! { output { "{names}:{first.iso}:{first.day_number}" } }
    }
    let mut dom = VirtualDom::new(|| {
        rsx! {
            InternationalizationProvider { locale: "fr-CA-u-ca-hebrew", Headers {} }
        }
    });
    dom.rebuild_in_place();
    assert!(render(&dom).contains("lun.|mar.|mer.|jeu.|ven.|sam.|dim.:2026-12-01:1"));
}
