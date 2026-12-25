use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Calendar;

#[test]
fn calendar_renders_one_named_tab_stop_within_a_single_day_window() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar {
                default_focused_date: "2024-02-01",
                value: "2024-02-29",
                min: "2024-02-29",
                max: "2024-02-29",
                previous_month_label: "Earlier month",
                next_month_label: "Later month",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html
        .split('<')
        .filter(|tag| tag.starts_with("button "))
        .collect();
    let tab_stops: Vec<_> = buttons
        .iter()
        .filter(|tag| tag.split([' ', '>']).any(|attr| attr == "tabindex=0"))
        .collect();
    assert_eq!(tab_stops.len(), 1);
    assert!(tab_stops[0].contains("data-date=\"2024-02-29\""));
    assert!(tab_stops[0].contains("aria-label=\"Thursday, February 29, 2024, selected\""));
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    for label in ["Earlier month", "Later month"] {
        let button = buttons
            .iter()
            .find(|tag| tag.contains(&format!("aria-label=\"{label}\"")))
            .expect("named month control");
        assert!(button.contains("aria-disabled=\"true\""));
    }
}

#[test]
fn automatic_calendar_focus_does_not_guess_the_clients_date_during_ssr() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { min: "9999-12-31", max: "9999-12-31" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("role=\"grid\""));
    assert!(!html.contains("data-date="));
}
