use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{InternationalizationProvider, TimeInput, use_locale};

#[component]
fn LocaleProbe(id: &'static str) -> Element {
    let locale = use_locale();
    rsx! { output { id, "{locale}" } }
}

#[test]
fn reads_nearest_provider_tag_verbatim_or_english_without_one() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div { lang: "de-DE",
                LocaleProbe { id: "unprovided" }
                InternationalizationProvider { locale: "", LocaleProbe { id: "empty" } }
                InternationalizationProvider { locale: "sr-Latn-RS-x-app",
                    InternationalizationProvider { locale: "zh-Hant-TW-u-nu-hanidec",
                        LocaleProbe { id: "inner" }
                    }
                    LocaleProbe { id: "outer" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, expected) in [
        ("unprovided", "en"),
        ("empty", ""),
        ("inner", "zh-Hant-TW-u-nu-hanidec"),
        ("outer", "sr-Latn-RS-x-app"),
    ] {
        assert!(
            html.contains(&format!("id=\"{id}\">{expected}</output>")),
            "{html}"
        );
    }
    assert_eq!(html.matches(" lang=").count(), 1, "{html}");
}

#[component]
fn ReactiveLocale() -> Element {
    let locale = use_context_provider(|| Signal::new("en-US-u-hc-h23"));
    rsx! {
        div { lang: "en-US",
            InternationalizationProvider { locale: locale(),
                LocaleProbe { id: "live" }
                TimeInput { id: "time", label: "Start time", value: "14:30" }
            }
        }
    }
}

#[test]
fn provider_locale_changes_reach_existing_consumer_and_time_formatter() {
    let mut dom = VirtualDom::new(ReactiveLocale);
    dom.rebuild_in_place();
    let mut locale = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<&str>>(ScopeId::APP).expect("test locale")
    });
    let assert_display = |dom: &VirtualDom, tag: &str, time: &str| {
        let html = render(dom);
        assert!(
            html.contains(&format!("id=\"live\">{tag}</output>")),
            "{html}"
        );
        let input = html
            .split('<')
            .filter_map(|part| part.split_once('>'))
            .map(|(element, _)| element)
            .find(|element| element.starts_with("input ") && element.contains(" id=\"time\""))
            .unwrap_or_else(|| panic!("Missing time input: {html}"));
        assert!(input.contains(&format!(" value=\"{time}\"")), "{input}");
    };
    assert_display(&dom, "en-US-u-hc-h23", "14:30");

    dom.in_runtime(|| locale.set("en-GB-u-hc-h12"));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();
    assert_display(&dom, "en-GB-u-hc-h12", "2:30 PM");
}
