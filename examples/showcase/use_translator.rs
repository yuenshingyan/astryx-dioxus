use dioxus::prelude::*;

use astryx_dioxus::{
    InternationalizationProvider, MessagesByLocale, TranslationValue, TranslationValues,
    Translator, use_translator,
};

const PAGE_ANNOUNCEMENT: &str = "@astryx.pagination.pageAnnounce";
const PREVIEW: &str = "example.translation.preview";

#[component]
pub(super) fn UseTranslatorExamples() -> Element {
    let mut is_french = use_signal(|| false);
    let locale = if is_french() { "fr-FR" } else { "en-US" };
    let messages = MessagesByLocale::from([
        (
            "en".into(),
            [(PREVIEW.into(), "{name} · {total, number} · {date, date, long} · {count, plural, one {# result} other {# results}}".into())].into(),
        ),
        (
            "fr".into(),
            [(PREVIEW.into(), "{name} : {total, number} le {date, date, long} · {count, plural, one {# résultat} other {# résultats}}".into())].into(),
        ),
    ]);
    let overrides = MessagesByLocale::from([(
        "fr".into(),
        [(
            PAGE_ANNOUNCEMENT.into(),
            "Page actuelle : {current, number}".into(),
        )]
        .into(),
    )]);
    rsx! {
        section { id: "use-translator-examples",
            h2 { "useTranslator" }
            button {
                r#type: "button",
                onclick: move |_| is_french.toggle(),
                "Change translation locale"
            }
            InternationalizationProvider { locale, messages, overrides,
                div { lang: locale, TranslationPreview {} }
            }
        }
    }
}

#[component]
fn TranslationPreview() -> Element {
    let translator = use_translator();
    // Capture once rather than replacing the handle when the provider changes.
    let captured = use_hook(|| translator);
    let mut announcement = use_signal(String::new);
    let mut effect_output = use_signal(String::new);
    let is_stable = translator == captured;
    let fallback = captured.translate(
        "@astryx.avatarGroup.overflow",
        Some(&TranslationValues::from([(
            "count",
            TranslationValue::Number(1234.0),
        )])),
    );
    let preview = translator.translate(
        PREVIEW,
        Some(&TranslationValues::from([
            ("name", TranslationValue::String("Avery")),
            ("total", TranslationValue::Number(1234.5)),
            ("date", TranslationValue::Date(1_747_828_800_000)),
            ("count", TranslationValue::Number(0.0)),
        ])),
    );
    use_effect(move || effect_output.set(page_announcement(captured)));
    rsx! {
        p { id: "translator-render-output", "data-translator-stable": "{is_stable}", "{preview}" }
        p { id: "translator-fallback-output", "{fallback}" }
        p { id: "translator-effect-output", "{effect_output}" }
        button {
            id: "translator-announce-page",
            r#type: "button",
            onclick: move |_| announcement.set(page_announcement(captured)),
            "Announce page"
        }
        p { id: "translator-announcement", role: "status", "{announcement}" }
    }
}

fn page_announcement(translator: Translator) -> String {
    let values = TranslationValues::from([("current", TranslationValue::Number(1234.0))]);
    translator.translate(PAGE_ANNOUNCEMENT, Some(&values))
}
