use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{InternationalizationProvider, TextDirection, use_direction};

#[component]
fn DirectionProbe(id: &'static str) -> Element {
    let direction = use_direction().as_str();
    rsx! { output { id, "{direction}" } }
}

#[test]
fn reads_the_nearest_provider_instead_of_dom_direction() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div { dir: "rtl", DirectionProbe { id: "unprovided" } }
            InternationalizationProvider { locale: "en",
                DirectionProbe { id: "english" }
                InternationalizationProvider { locale: "en", dir: Some(TextDirection::Rtl),
                    DirectionProbe { id: "forced-rtl" }
                }
            }
            InternationalizationProvider { locale: "ar",
                div { dir: "ltr", DirectionProbe { id: "derived" } }
                InternationalizationProvider { locale: "ar", dir: Some(TextDirection::Ltr),
                    DirectionProbe { id: "nested" }
                }
                DirectionProbe { id: "outer" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, direction) in [
        ("unprovided", "ltr"),
        ("english", "ltr"),
        ("forced-rtl", "rtl"),
        ("derived", "rtl"),
        ("nested", "ltr"),
        ("outer", "rtl"),
    ] {
        assert!(
            html.contains(&format!("id=\"{id}\">{direction}</output>")),
            "{html}"
        );
    }
    assert_eq!(html.matches(" dir=").count(), 2, "{html}");
}

#[component]
fn ReactiveDirection() -> Element {
    let direction = use_context_provider(|| Signal::new(TextDirection::Ltr));
    rsx! {
        InternationalizationProvider { locale: "en", dir: Some(direction()),
            DirectionProbe { id: "live" }
        }
    }
}

#[test]
fn existing_consumer_observes_provider_direction_changes() {
    let mut dom = VirtualDom::new(ReactiveDirection);
    dom.rebuild_in_place();
    assert!(render(&dom).contains("id=\"live\">ltr</output>"));

    let mut direction = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<TextDirection>>(ScopeId::APP).expect("test direction")
    });
    dom.in_runtime(|| direction.set(TextDirection::Rtl));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();

    let html = render(&dom);
    assert!(html.contains("id=\"live\">rtl</output>"), "{html}");
}
