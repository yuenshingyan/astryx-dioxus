use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    InternationalizationProvider, MessagesByLocale, TranslationValue, TranslationValues,
    use_translator,
};

const NEXT: &str = "@astryx.pagination.next";
const PREVIOUS: &str = "@astryx.pagination.previous";
const LABEL: &str = "@astryx.pagination.label";

#[component]
fn ScopeProbe() -> Element {
    let translate = use_translator();
    assert!(translate == use_translator());
    let next = translate.translate(NEXT, None);
    let previous = translate.translate(PREVIOUS, None);
    let label = translate.translate(LABEL, None);
    let missing = translate.translate("unknown.app.key", None);
    rsx! { p { "{next}|{previous}|{label}|{missing}" } }
}

#[test]
fn resolves_overrides_catalogs_and_english_in_the_nearest_scope() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "PT-BR".into(),
            [
                (NEXT.into(), "Avançar".into()),
                (PREVIOUS.into(), "Voltar".into()),
            ]
            .into(),
        )]);
        let overrides = MessagesByLocale::from([
            (
                "pt".into(),
                [
                    (NEXT.into(), "Próxima".into()),
                    (LABEL.into(), "Outra".into()),
                ]
                .into(),
            ),
            ("pt-BR".into(), [(LABEL.into(), "Paginação".into())].into()),
        ]);
        rsx! {
            InternationalizationProvider { locale: "pt-BR-u-nu-latn", messages, overrides,
                ScopeProbe {}
                InternationalizationProvider { locale: "pt-BR", ScopeProbe {} }
            }
            ScopeProbe {}
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("Próxima|Voltar|Paginação|unknown.app.key"),
        "{html}"
    );
    let english = "Go to next page|Go to previous page|Pagination|unknown.app.key";
    assert_eq!(html.matches(english).count(), 2, "{html}");
}

#[test]
fn formats_shipped_numbers_nested_plurals_and_caller_values() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            InternationalizationProvider { locale: "en",
                messages: MessagesByLocale::from([("en".into(), [
                    ("app.summary".into(), "'{label}': {label}, {count, plural, offset:1 =0 {none} one {# other item} other {# other items}}".into()),
                    ("app.mode".into(), "{mode, select, custom {Custom {label}} other {Standard}}".into()),
                    ("app.rank".into(), "{rank, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}".into()),
                    ("app.broken".into(), "Bad {label".into()),
                ].into())]),
                FormatProbe {}
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Page 1,234"), "{html}");
    assert!(html.contains("32 chars"), "{html}");
    assert!(
        html.contains("{label}: &#60;literal&#62;, 1 other item"),
        "{html}"
    );
    assert!(html.contains("Custom &#60;literal&#62;|22nd"), "{html}");
    assert!(html.contains("{label}: &#60;literal&#62;, none"), "{html}");
    assert!(html.contains("Page {current, number}"), "{html}");
    assert!(html.contains("Bad {label"), "{html}");
}

#[component]
fn FormatProbe() -> Element {
    let translate = use_translator();
    let page_key = "@astryx.pagination.pageAnnounce";
    let page = translate.translate(
        page_key,
        Some(&TranslationValues::from([(
            "current",
            TranslationValue::Number(1234.0),
        )])),
    );
    let paste = translate.translate(
        "@astryx.chat.pastedText.label",
        Some(&TranslationValues::from([
            ("lines", TranslationValue::Number(1.0)),
            ("chars", TranslationValue::Number(32.0)),
        ])),
    );
    let mut values = TranslationValues::from([
        ("label", TranslationValue::String("<literal>")),
        ("count", TranslationValue::Number(2.0)),
        ("mode", TranslationValue::String("custom")),
        ("rank", TranslationValue::Number(22.0)),
    ]);
    let summary = translate.translate("app.summary", Some(&values));
    let mode = translate.translate("app.mode", Some(&values));
    let rank = translate.translate("app.rank", Some(&values));
    values.insert("count", TranslationValue::Number(0.0));
    let empty = translate.translate("app.summary", Some(&values));
    let raw = translate.translate(page_key, None);
    let invalid = translate.translate("app.broken", Some(&values));
    rsx! { p { "{page}|{paste}|{summary}|{mode}|{rank}|{empty}|{raw}|{invalid}" } }
}
