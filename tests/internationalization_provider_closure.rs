use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarSystem, DateInput, DateInputPresentation, InternationalizationProvider,
    InternationalizationProviderProps, MessagesByLocale, Pagination,
};

#[path = "../src/i18n/locales/fr_fr.rs"]
mod fr_fr;

use fr_fr::FR_FR;

#[component]
fn WrapperDirectionProbe() -> Element {
    let direction = InternationalizationProviderProps::use_direction().as_str();
    rsx! { output { "{direction}" } }
}

#[test]
fn ambient_direction_uses_nearest_provider_not_dom_direction() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div { dir: "rtl",
                section { id: "outside-direction", WrapperDirectionProbe {} }
                InternationalizationProvider { locale: "ar",
                    section { id: "outer-direction", WrapperDirectionProbe {} }
                    InternationalizationProvider { locale: "ar", dir: Some(InternationalizationProviderProps::LTR),
                        div { id: "inner-direction", dir: "rtl", WrapperDirectionProbe {} }
                    }
                    section { id: "restored-direction", WrapperDirectionProbe {} }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, expected) in [
        ("outside-direction", "ltr"),
        ("outer-direction", "rtl"),
        ("inner-direction", "ltr"),
        ("restored-direction", "rtl"),
    ] {
        let section = html
            .split(&format!("id=\"{id}\""))
            .nth(1)
            .unwrap_or_else(|| panic!("Missing {id}: {html}"));
        let output = section.split("</output>").next().unwrap_or_default();
        assert!(output.ends_with(&format!("<output>{expected}")), "{html}");
    }
    assert_eq!(html.matches(" dir=\"rtl\"").count(), 2, "{html}");
}

fn mirrored_locale_case(locale: String) -> Element {
    let dir = InternationalizationProviderProps::get_locale_direction(&locale);
    rsx! {
        InternationalizationProvider { locale: locale.clone(), dir: Some(dir),
            div { lang: locale, dir: dir.as_str(), WrapperDirectionProbe {} }
        }
    }
}

#[test]
fn derived_direction_matches_provider_context_and_caller_dom_wrapper() {
    for (locale, expected) in [("en", "ltr"), ("ar-SA", "rtl"), ("fa-IR", "rtl")] {
        let mut dom = VirtualDom::new_with_props(mirrored_locale_case, locale.to_owned());
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(&format!("lang=\"{locale}\"")), "{html}");
        assert!(html.contains(&format!("dir=\"{expected}\"")), "{html}");
        assert!(
            html.contains(&format!("<output>{expected}</output>")),
            "{html}"
        );
        assert_eq!(html.matches(" dir=").count(), 1, "{html}");
    }
}

#[test]
fn typed_unshipped_local_catalog_falls_back_per_key_without_leaking_scope() {
    let mut dom = VirtualDom::new(|| {
        let messages: MessagesByLocale = MessagesByLocale::from([(
            "sw".into(),
            [("@astryx.pagination.next".into(), "Ukurasa unaofuata".into())].into(),
        )]);
        rsx! {
            section { id: "local-sw",
                InternationalizationProvider { locale: "sw-KE", messages,
                    Pagination { page: 2, total_pages: 3, on_change: |_| {} }
                }
            }
            section { id: "outside-sw",
                Pagination { page: 2, total_pages: 3, on_change: |_| {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let sections: Vec<_> = html.split("</section>").take(2).collect();
    assert_eq!(sections.len(), 2, "{html}");
    assert!(sections[0].contains("Ukurasa unaofuata"), "{html}");
    assert!(sections[0].contains("Previous page"), "{html}");
    assert!(!sections[0].contains("Next page"), "{html}");
    assert!(sections[1].contains("Next page"), "{html}");
    assert!(sections[1].contains("Previous page"), "{html}");
    assert!(!sections[1].contains("Ukurasa unaofuata"), "{html}");
}

fn locale_case(locale: String) -> Element {
    let messages = MessagesByLocale::from([
        (
            "pt-BR".into(),
            [("@astryx.pagination.next".into(), "Regional next".into())].into(),
        ),
        (
            "pt".into(),
            [
                ("@astryx.pagination.next".into(), "Base next".into()),
                ("@astryx.pagination.previous".into(), "Base previous".into()),
            ]
            .into(),
        ),
        (
            "zh-Hant".into(),
            [("@astryx.pagination.next".into(), "Script next".into())].into(),
        ),
    ]);
    rsx! {
        InternationalizationProvider { locale, messages,
            Pagination { page: 2, total_pages: 3, on_change: |_| {} }
        }
    }
}

#[test]
fn open_ended_locale_resolves_exact_then_parent_then_english_per_key() {
    for (locale, next, previous, absent) in [
        ("pt-BR", "Regional next", "Base previous", "Base next"),
        ("pt-PT", "Base next", "Base previous", "Regional next"),
        (
            "pt-BR-u-ca-gregory",
            "Regional next",
            "Base previous",
            "Base next",
        ),
        ("zh-Hant-TW", "Script next", "Previous page", "Base next"),
        ("sw-KE", "Next page", "Previous page", "Regional next"),
    ] {
        let mut dom = VirtualDom::new_with_props(locale_case, locale.to_owned());
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(next), "{locale}: {html}");
        assert!(html.contains(previous), "{locale}: {html}");
        assert!(!html.contains(absent), "{locale}: {html}");
        assert!(
            !html.contains(" lang=") && !html.contains(" dir="),
            "{html}"
        );
    }
}

#[component]
fn CalendarResolutionProbe(#[props(default)] calendar: Option<CalendarSystem<'static>>) -> Element {
    let shown = InternationalizationProviderProps::use_calendar_system(calendar).0;
    rsx! { output { "{shown}" } }
}

fn calendar_case(calendar: CalendarSystem<'static>) -> Element {
    rsx! {
        InternationalizationProvider { locale: "th-TH-u-ca-buddhist", calendar: Some(calendar),
            CalendarResolutionProbe {}
            CalendarResolutionProbe { calendar: Some(CalendarSystem("japanese")) }
        }
    }
}

#[test]
fn all_calendar_ids_resolve_without_native_temporal_and_component_override_wins() {
    for id in [
        "gregory",
        "iso8601",
        "buddhist",
        "roc",
        "japanese",
        "persian",
        "indian",
        "hebrew",
        "chinese",
        "dangi",
        "coptic",
        "ethiopic",
        "ethioaa",
        "islamic-civil",
        "islamic-tbla",
        "islamic-umalqura",
    ] {
        let mut dom = VirtualDom::new_with_props(calendar_case, CalendarSystem(id));
        dom.rebuild_in_place();
        let html = render(&dom);
        let expected = if matches!(id, "gregory" | "iso8601" | "buddhist" | "roc" | "japanese") {
            id
        } else {
            "gregory"
        };
        assert_eq!(
            html,
            format!("<output>{expected}</output><output>japanese</output>"),
            "provider calendar: {id}"
        );
    }
}

#[test]
fn shipped_french_catalog_matches_every_pinned_default_message() {
    let reference: Vec<_> =
        include_str!("fixtures/internationalization-provider-closure/fr-FR-default-messages.tsv")
            .lines()
            .map(|line| line.split_once('\t').expect("reference key and message"))
            .collect();
    assert_eq!(reference.len(), 365);
    assert_eq!(FR_FR, reference.as_slice());
}

#[test]
fn shipped_french_catalog_reaches_date_input_text_and_accessible_name() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "fr-FR".into(),
            FR_FR
                .iter()
                .map(|&(key, text)| (key.into(), text.into()))
                .collect(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr-FR", messages,
                DateInput { label: "Start date", presentation: DateInputPresentation::Popover }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("placeholder=\"Sélectionner une date\""),
        "{html}"
    );
    assert!(
        html.contains("aria-label=\"Ouvrir le calendrier\""),
        "{html}"
    );
    assert!(
        !html.contains("Select a date") && !html.contains("Open calendar"),
        "{html}"
    );
}

fn sparse_override_case(locale: String) -> Element {
    let messages = MessagesByLocale::from([(
        "fr-FR".into(),
        FR_FR
            .iter()
            .map(|&(key, text)| (key.into(), text.into()))
            .collect(),
    )]);
    let overrides = MessagesByLocale::from([(
        "fr-FR".into(),
        [(
            "@astryx.dateInput.placeholder".into(),
            "Choose just this date".into(),
        )]
        .into(),
    )]);
    assert_eq!(overrides["fr-FR"].len(), 1);
    rsx! {
        InternationalizationProvider { locale, messages, overrides,
            DateInput { label: "Start date", presentation: DateInputPresentation::Popover }
        }
    }
}

#[test]
fn single_key_override_preserves_shipped_catalog_and_other_locale_defaults() {
    for (locale, placeholder, picker, absent) in [
        (
            "fr-FR",
            "Choose just this date",
            "Ouvrir le calendrier",
            "Sélectionner une date",
        ),
        (
            "en",
            "Select a date",
            "Open calendar",
            "Choose just this date",
        ),
    ] {
        let mut dom = VirtualDom::new_with_props(sparse_override_case, locale.to_owned());
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!("placeholder=\"{placeholder}\"")),
            "{html}"
        );
        assert!(html.contains(&format!("aria-label=\"{picker}\"")), "{html}");
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn omitted_catalogs_and_absent_provider_both_use_english() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            section { id: "without-provider",
                Pagination { page: 2, total_pages: 3, on_change: |_| {} }
            }
            section { id: "without-catalogs",
                InternationalizationProvider { locale: "sw-KE",
                    Pagination { page: 2, total_pages: 3, on_change: |_| {} }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let sections: Vec<_> = html.split("</section>").take(2).collect();
    assert_eq!(sections.len(), 2, "{html}");
    for section in sections {
        assert!(section.contains("Next page"), "{html}");
        assert!(section.contains("Previous page"), "{html}");
    }
}
