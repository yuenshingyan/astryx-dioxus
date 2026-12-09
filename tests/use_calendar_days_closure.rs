use std::process::Command;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarSystem, InternationalizationProvider, UseCalendarDaysOptions, use_calendar_days,
};

#[test]
fn provider_calendar_is_ignored_and_all_cells_keep_gregorian_fields() {
    #[component]
    fn Probe() -> Element {
        let options = UseCalendarDaysOptions::new(2026, 12);
        assert_eq!(options.calendar, CalendarSystem("gregory"));
        assert_eq!(options.week_starts_on, 0);
        assert!(!options.has_variable_row_count);
        let grid = use_calendar_days(options).unwrap();
        assert_eq!(grid.total_cells(), 42);
        assert_eq!(grid.weeks().len(), 6);
        assert!(grid.weeks().flatten().eq(grid.days()));
        assert_eq!(
            grid.day_names,
            ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."]
        );
        assert_eq!(grid.days()[0].iso, "2026-11-29");
        // Fixed rows include next-year filler dates, not just the requested year.
        for (index, cell) in grid.days().iter().enumerate() {
            let expected_date = match index {
                0..=1 => (2026, 11, 29 + index as u8),
                2..=32 => (2026, 12, index as u8 - 1),
                _ => (2027, 1, index as u8 - 32),
            };
            assert_eq!(
                (cell.date.year, cell.date.month, cell.date.day),
                expected_date
            );
            assert_eq!(cell.day_number, cell.date.day);
            assert_eq!(cell.is_outside, !(2..=32).contains(&index));
            assert_eq!(
                cell.iso,
                format!(
                    "{:04}-{:02}-{:02}",
                    cell.date.year, cell.date.month, cell.date.day
                )
            );
        }
        rsx! { "verified provider independence" }
    }
    let mut dom = VirtualDom::new(|| {
        rsx! {
            InternationalizationProvider {
                locale: "fr-u-ca-hebrew",
                calendar: CalendarSystem("buddhist"),
                Probe {}
            }
        }
    });
    dom.rebuild_in_place();
    assert!(render(&dom).contains("verified provider independence"));
}

#[test]
fn data_only_hook_leaves_rendering_and_picker_semantics_to_the_caller() {
    let mut dom = VirtualDom::new(|| {
        let grid = use_calendar_days(UseCalendarDaysOptions::new(2026, 12)).unwrap();
        assert_eq!(grid.days().iter().filter(|day| !day.is_outside).count(), 31);
        // Obtaining the grid does not insert any rendering or picker behavior.
        rsx! { output { "caller-only" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("<output>caller-only</output>"));
    for unwanted in [
        "<table",
        "<button",
        "role=",
        "tabindex=",
        "aria-selected=",
        "2026-12-01",
    ] {
        assert!(!html.contains(unwanted), "unexpected hook markup: {html}");
    }
}

#[test]
fn unavailable_calendar_warns_once_per_identifier_in_development() {
    const CHILD: &str = "ASTRYX_CALENDAR_DAYS_WARNING_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut dom = VirtualDom::new(|| {
            for id in [
                "closure-calendar-a",
                "closure-calendar-a",
                "closure-calendar-b",
            ] {
                let actual = use_calendar_days(UseCalendarDaysOptions {
                    calendar: CalendarSystem(id),
                    ..UseCalendarDaysOptions::new(2026, 2)
                })
                .unwrap();
                let expected = use_calendar_days(UseCalendarDaysOptions::new(2026, 2)).unwrap();
                assert_eq!(
                    actual, expected,
                    "unknown identifiers use Gregorian numbering"
                );
            }
            rsx! { "verified fallback" }
        });
        dom.rebuild_in_place();
        assert!(render(&dom).contains("verified fallback"));
        return;
    }
    // A fresh process isolates the runtime's once-only warning registry from
    // other tests, and captures the actual diagnostic rather than its source.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "unavailable_calendar_warns_once_per_identifier_in_development",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    for id in ["closure-calendar-a", "closure-calendar-b"] {
        let message = format!(
            "use_calendar_days: Temporal support for {id:?} is unavailable; using Gregorian numbering."
        );
        assert_eq!(
            stderr.matches(&message).count(),
            usize::from(cfg!(debug_assertions))
        );
    }
}
