use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarSystem, InternationalizationProvider, InternationalizationProviderProps,
    MessagesByLocale, Pagination,
};

#[test]
fn overrides_win_across_locale_levels_and_nested_providers_replace_context() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "pt-BR".into(),
            [
                ("@astryx.pagination.next".into(), "Avançar".into()),
                ("@astryx.pagination.previous".into(), "Voltar".into()),
            ]
            .into(),
        )]);
        let overrides = MessagesByLocale::from([(
            "pt".into(),
            [("@astryx.pagination.next".into(), "Próxima".into())].into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "pt-br-u-ca-gregory", messages, overrides,
                Pagination { page: 2, total_pages: 3, on_change: |_| {} }
                InternationalizationProvider { locale: "pt-BR",
                    Pagination { page: 2, total_pages: 3, on_change: |_| {} }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for text in ["Próxima", "Voltar", "Next page", "Previous page"] {
        assert!(html.contains(text), "{html}");
    }
    assert!(
        !html.contains("Avançar") && !html.contains(" lang=") && !html.contains(" dir="),
        "{html}"
    );
}

#[component]
fn AmbientDirection(id: &'static str) -> Element {
    let direction = InternationalizationProviderProps::use_direction().as_str();
    rsx! { output { id, "{direction}" } }
}

#[test]
fn direction_is_derived_or_explicit_without_setting_dom_direction() {
    let mut dom = VirtualDom::new(|| {
        let ltr = InternationalizationProviderProps::LTR;
        let rtl = InternationalizationProviderProps::RTL;
        rsx! {
            AmbientDirection { id: "no-provider" }
            InternationalizationProvider { locale: "ar-SA",
                AmbientDirection { id: "derived" }
                InternationalizationProvider { locale: "fa-IR", dir: Some(ltr),
                    AmbientDirection { id: "explicit" }
                }
                InternationalizationProvider { locale: "ar-Latn",
                    AmbientDirection { id: "script" }
                }
            }
            InternationalizationProvider { locale: "en", dir: Some(rtl),
                AmbientDirection { id: "forced" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, direction) in [
        ("no-provider", "ltr"),
        ("derived", "rtl"),
        ("explicit", "ltr"),
        ("script", "ltr"),
        ("forced", "rtl"),
    ] {
        assert!(
            html.contains(&format!("id=\"{id}\">{direction}</output>")),
            "{html}"
        );
    }
    assert!(
        !html.contains(" dir=") && !html.contains(" lang="),
        "{html}"
    );
}

#[component]
fn DisplayCalendar(
    id: &'static str,
    #[props(default)] calendar: Option<CalendarSystem<'static>>,
) -> Element {
    let shown = InternationalizationProviderProps::use_calendar_system(calendar).0;
    rsx! { output { id, "{shown}" } }
}

#[test]
fn native_calendar_resolution_never_uses_locale_default_or_keyword() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DisplayCalendar { id: "no-provider" }
            InternationalizationProvider { locale: "fa-IR",
                DisplayCalendar { id: "persian-locale" }
            }
            InternationalizationProvider { locale: "th-TH-u-ca-buddhist",
                DisplayCalendar { id: "keyword" }
            }
            InternationalizationProvider { locale: "en", calendar: Some(CalendarSystem("japanese")),
                DisplayCalendar { id: "requested" }
                DisplayCalendar { id: "component", calendar: Some(CalendarSystem("roc")) }
                InternationalizationProvider { locale: "ja",
                    DisplayCalendar { id: "nested-default" }
                }
            }
            InternationalizationProvider { locale: "fa", calendar: Some(CalendarSystem("persian")),
                DisplayCalendar { id: "missing-temporal" }
                DisplayCalendar { id: "without-temporal", calendar: Some(CalendarSystem("buddhist")) }
            }
            InternationalizationProvider { locale: "en", calendar: Some(CalendarSystem("islamic")),
                DisplayCalendar { id: "unsupported-id" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, calendar) in [
        ("no-provider", "gregory"),
        ("persian-locale", "gregory"),
        ("keyword", "gregory"),
        ("requested", "japanese"),
        ("component", "roc"),
        ("nested-default", "gregory"),
        ("missing-temporal", "gregory"),
        ("without-temporal", "buddhist"),
        ("unsupported-id", "gregory"),
    ] {
        assert!(
            html.contains(&format!("id=\"{id}\">{calendar}</output>")),
            "{html}"
        );
    }
}
