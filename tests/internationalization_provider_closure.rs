use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{InternationalizationProvider, MessagesByLocale, Pagination};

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
