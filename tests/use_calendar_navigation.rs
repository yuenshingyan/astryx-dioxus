use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::consume_context_from_scope;
use dioxus::prelude::*;

use astryx_dioxus::{
    CalendarMonthCount, CalendarNavigation, CalendarSystem, CalendarYearMonth,
    InternationalizationProvider, PlainDate, UseCalendarDaysOptions, UseCalendarNavigationError,
    UseCalendarNavigationOptions, use_calendar_days, use_calendar_navigation,
};

#[derive(Clone, PartialEq)]
struct Config {
    initial: &'static str,
    focus: Option<&'static str>,
    has_callback: bool,
    count: CalendarMonthCount,
    calendar: CalendarSystem<'static>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            initial: "2024-02-29",
            focus: None,
            has_callback: false,
            count: CalendarMonthCount::One,
            calendar: CalendarSystem::default(),
        }
    }
}

type NavigationResult = Result<CalendarNavigation, UseCalendarNavigationError>;

#[derive(Clone)]
struct Fixture {
    initial: Signal<&'static str>,
    focus: Signal<Option<String>>,
    accept: Signal<bool>,
    request: Signal<Option<String>>,
    current: Rc<RefCell<Option<NavigationResult>>>,
}

fn root(config: Config) -> Element {
    let fixture = use_context_provider(|| Fixture {
        initial: Signal::new(config.initial),
        focus: Signal::new(config.focus.map(str::to_owned)),
        accept: Signal::new(false),
        request: Signal::new(None),
        current: Rc::default(),
    });
    rsx! {
        InternationalizationProvider { locale: "en", calendar: CalendarSystem("buddhist"),
            Probe { config, fixture }
        }
    }
}

impl PartialEq for Fixture {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.current, &other.current)
    }
}

#[component]
fn Probe(config: Config, fixture: Fixture) -> Element {
    let Fixture {
        initial,
        mut focus,
        accept,
        mut request,
        current,
    } = fixture;
    let iso = focus();
    let on_change = use_callback(move |iso: String| {
        if accept() {
            focus.set(Some(iso.clone()));
        }
        request.set(Some(iso));
    });
    let nav = use_calendar_navigation(UseCalendarNavigationOptions {
        initial_value: Some(initial()),
        focus_date: iso.as_deref(),
        on_focus_date_change: config.has_callback.then_some(on_change),
        number_of_months: config.count,
        calendar: config.calendar,
    });
    let label = nav
        .as_ref()
        .map_or("Invalid view", |nav| &nav.month_year_label);
    let view = rsx! { output { "{label}" } };
    current.replace(Some(nav));
    view
}

fn mount(config: Config) -> (VirtualDom, Fixture) {
    let mut dom = VirtualDom::new_with_props(root, config);
    dom.rebuild_in_place();
    let fixture = dom
        .in_runtime(|| consume_context_from_scope(ScopeId::APP))
        .unwrap();
    (dom, fixture)
}

impl Fixture {
    fn result(&self) -> NavigationResult {
        self.current.borrow().as_ref().unwrap().clone()
    }

    fn nav(&self) -> CalendarNavigation {
        self.result().unwrap()
    }
}

fn date(year: i32, month: u8, day: u8) -> PlainDate {
    PlainDate { year, month, day }
}

#[test]
fn uncontrolled_uses_initial_iso_once_and_steps_by_signed_months() {
    let (mut dom, mut view) = mount(Config {
        has_callback: true,
        ..Default::default()
    });
    let nav = view.nav();
    assert_eq!(nav.base_month, date(2024, 2, 1));
    assert_eq!(nav.visible_months, [nav.base_month]);
    assert_eq!(nav.pending_focus, None);
    assert_eq!(
        nav.visible_calendar_months,
        [CalendarYearMonth {
            year: 2024,
            month: 2
        }]
    );
    assert!(dioxus_ssr::render(&dom).contains("February 2024"));

    dom.in_runtime(|| view.initial.set("2026-07-06"));
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, nav.base_month);
    dom.in_runtime(|| view.nav().navigate_month(-2, None, None))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, date(2023, 12, 1));
    assert_eq!(view.nav().pending_focus, None);
    assert_eq!(view.request.peek().as_deref(), Some("2023-12-01"));
    dom.in_runtime(|| view.nav().navigate_month(3, None, None))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, date(2024, 3, 1));
}

#[test]
fn controlled_requests_wait_for_the_caller_and_follow_external_focus() {
    let (mut dom, mut view) = mount(Config {
        focus: Some("2026-06-18"),
        has_callback: true,
        count: CalendarMonthCount::Two,
        ..Default::default()
    });
    let nav = view.nav();
    assert_eq!(nav.visible_months, [date(2026, 6, 1), date(2026, 7, 1)]);
    assert_eq!(nav.month_year_label, "June 2026 – July 2026");
    dom.in_runtime(|| nav.navigate_month(1, Some("2026-06-30"), Some(1)))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.request.peek().as_deref(), Some("2026-07-01"));
    assert_eq!(view.nav().base_month, nav.base_month);
    assert_eq!(view.nav().pending_focus.as_deref(), Some("2026-07-01"));

    dom.in_runtime(|| view.focus.set(Some("2026-12-31".to_owned())));
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().month_year_label, "December 2026 – January 2027");
    assert_eq!(
        view.nav().visible_calendar_months,
        [
            CalendarYearMonth {
                year: 2026,
                month: 12
            },
            CalendarYearMonth {
                year: 2027,
                month: 1
            },
        ]
    );
    dom.in_runtime(|| {
        view.accept.set(true);
        view.nav().navigate_month(1, None, None)
    })
    .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(
        view.nav().visible_months,
        [date(2027, 1, 1), date(2027, 2, 1)]
    );
}

#[test]
fn focus_date_without_callback_only_seeds_uncontrolled_state() {
    let (mut dom, mut view) = mount(Config {
        focus: Some("2026-06-18"),
        ..Default::default()
    });
    assert_eq!(view.nav().base_month, date(2026, 6, 1));
    dom.in_runtime(|| view.focus.set(Some("2027-12-31".to_owned())));
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, date(2026, 6, 1));
}

#[test]
fn pending_focus_uses_iso_day_offsets_and_survives_until_cleared() {
    let (mut dom, view) = mount(Config::default());
    dom.in_runtime(|| view.nav().navigate_month(1, Some("2024-02-29"), Some(1)))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().pending_focus.as_deref(), Some("2024-03-01"));
    dom.in_runtime(|| view.nav().navigate_month(-1, Some("2024-03-02"), None))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().pending_focus.as_deref(), Some("2024-02-24"));
    dom.in_runtime(|| view.nav().navigate_month(1, None, None))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().pending_focus.as_deref(), Some("2024-02-24"));
    dom.in_runtime(|| view.nav().clear_pending_focus());
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().pending_focus, None);
    dom.in_runtime(|| view.nav().navigate_month(2, Some("2024-03-28"), Some(7)))
        .unwrap();
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, date(2024, 5, 1));
    assert_eq!(view.nav().pending_focus.as_deref(), Some("2024-04-11"));
}

#[test]
fn calendar_relative_years_without_temporal_and_non_aligned_fallback() {
    for (calendar, year) in [
        ("gregory", 2024),
        ("iso8601", 2024),
        ("buddhist", 2567),
        ("roc", 113),
        ("japanese", 2024),
        ("persian", 2024),
        ("hebrew", 2024),
        ("unknown", 2024),
    ] {
        let (_dom, view) = mount(Config {
            calendar: CalendarSystem(calendar),
            ..Default::default()
        });
        let nav = view.nav();
        assert_eq!(nav.base_month, date(2024, 2, 1), "{calendar}");
        assert_eq!(
            nav.visible_calendar_months,
            [CalendarYearMonth { year, month: 2 }],
            "{calendar}"
        );
    }
}

#[test]
fn calendar_navigation_adds_no_markup_to_its_caller() {
    for number_of_months in [CalendarMonthCount::One, CalendarMonthCount::Two] {
        let mut dom = VirtualDom::new_with_props(
            |number_of_months| {
                use_calendar_navigation(UseCalendarNavigationOptions {
                    initial_value: Some("2026-06-01"),
                    number_of_months,
                    ..Default::default()
                })
                .unwrap();
                rsx! { p { "Caller content" } }
            },
            number_of_months,
        );
        dom.rebuild_in_place();
        assert_eq!(dioxus_ssr::render(&dom), "<p>Caller content</p>");
    }
}

#[test]
fn dual_month_availability_composes_active_calendar_grids_and_pages_together() {
    let current = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(dual_month_availability, Rc::clone(&current));
    drop(dom.rebuild_to_vec());

    let expect_months = |dom: &VirtualDom, label: &str, dates: [&str; 2]| {
        let html = dioxus_ssr::render(dom);
        assert!(html.contains(label), "{html}");
        let ranges = html
            .split("<output>")
            .skip(1)
            .map(|output| output.split_once("</output>").unwrap().0)
            .collect::<Vec<_>>();
        assert_eq!(ranges, dates);
        assert_eq!(current.borrow().as_ref().unwrap().pending_focus, None);
    };
    let december = "2026-12-01/2026-12-31";
    let january = "2027-01-01/2027-01-31";
    expect_months(&dom, "December 2569 – January 2570", [december, january]);

    for (delta, label, dates) in [
        (
            1,
            "January 2570 – February 2570",
            [january, "2027-02-01/2027-02-28"],
        ),
        (-1, "December 2569 – January 2570", [december, january]),
    ] {
        let nav = current.borrow().as_ref().unwrap().clone();
        dom.in_runtime(|| nav.navigate_month(delta, None, None))
            .unwrap();
        drop(dom.render_immediate_to_vec());
        expect_months(&dom, label, dates);
    }
}

fn dual_month_availability(current: Rc<RefCell<Option<CalendarNavigation>>>) -> Element {
    let calendar = CalendarSystem("buddhist");
    let nav = use_calendar_navigation(UseCalendarNavigationOptions {
        initial_value: Some("2026-12-15"),
        number_of_months: CalendarMonthCount::Two,
        calendar,
        ..Default::default()
    })
    .unwrap();
    let view = rsx! {
        header { "{nav.month_year_label}" }
        for month in nav.visible_calendar_months.iter() {
            AvailabilityMonth { month: *month, calendar }
        }
    };
    current.replace(Some(nav));
    view
}

#[component]
fn AvailabilityMonth(month: CalendarYearMonth, calendar: CalendarSystem<'static>) -> Element {
    let grid = use_calendar_days(UseCalendarDaysOptions {
        calendar,
        ..UseCalendarDaysOptions::new(month.year, month.month)
    })
    .unwrap();
    let mut in_month = grid.days().iter().filter(|day| !day.is_outside);
    let first = &in_month.next().unwrap().iso;
    let last = &in_month.next_back().unwrap().iso;
    rsx! { output { "{first}/{last}" } }
}

#[test]
fn invalid_inputs_return_errors_without_committing_navigation() {
    let (_dom, view) = mount(Config {
        initial: "2026-02-29",
        ..Default::default()
    });
    assert_eq!(
        view.result().err(),
        Some(UseCalendarNavigationError::InvalidDate)
    );
    let (mut dom, view) = mount(Config {
        initial: "9999-11-30",
        count: CalendarMonthCount::Two,
        ..Default::default()
    });
    let nav = view.nav();
    assert_eq!(
        dom.in_runtime(|| nav.navigate_month(1, Some("9999-11-30"), Some(1))),
        Err(UseCalendarNavigationError::DateOutOfRange)
    );
    assert_eq!(
        dom.in_runtime(|| nav.navigate_month(-1, Some("not-a-date"), None)),
        Err(UseCalendarNavigationError::InvalidDate)
    );
    assert_eq!(
        dom.in_runtime(|| nav.navigate_month(-1, Some("0001-01-01"), None)),
        Err(UseCalendarNavigationError::DateOutOfRange)
    );
    dom.render_immediate_to_vec();
    assert_eq!(view.nav().base_month, nav.base_month);
    assert_eq!(view.nav().pending_focus, None);
}
