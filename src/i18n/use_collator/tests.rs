use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::render;

use super::{CollatorOptions, use_collator_with};
use crate::{InternationalizationProvider, TextDirection};

#[component]
fn Probe() -> Element {
    let options = use_context::<Signal<Option<Rc<CollatorOptions>>>>();
    let calls = use_hook(|| Rc::new(Cell::new(0)));
    // Replace only the Intl boundary so a native VDOM can exercise the hook.
    let result = use_collator_with(options(), |locale, options| {
        calls.set(calls.get() + 1);
        let numeric = options.and_then(|options| options.numeric);
        Rc::new(format!("{locale}:{numeric:?}:{}", calls.get()))
    });
    rsx! { output { "{result}" } }
}

#[component]
fn ProviderProbe() -> Element {
    let locale = use_context_provider(|| Signal::new("sv-SE"));
    let direction = use_context_provider(|| Signal::new(TextDirection::Ltr));
    use_context_provider(|| Signal::new(None::<Rc<CollatorOptions>>));
    rsx! {
        InternationalizationProvider { locale: locale(), dir: Some(direction()), Probe {} }
    }
}

fn context<T: Clone + 'static>(dom: &VirtualDom) -> T {
    dom.in_runtime(|| consume_context_from_scope(ScopeId::APP).expect("test context"))
}

fn update<T: 'static>(dom: &mut VirtualDom, mut signal: Signal<T>, value: T) {
    dom.in_runtime(|| signal.set(value));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();
}

#[test]
fn memo_is_invalidated_only_by_locale_or_options_identity() {
    let mut dom = VirtualDom::new(ProviderProbe);
    dom.rebuild_in_place();
    let direction = context::<Signal<TextDirection>>(&dom);
    let locale = context::<Signal<&str>>(&dom);
    let options = context::<Signal<Option<Rc<CollatorOptions>>>>(&dom);
    assert!(render(&dom).contains("sv-SE:None:1"));

    let numeric = Rc::new(CollatorOptions {
        numeric: Some(true),
        ..Default::default()
    });
    update(&mut dom, options, Some(Rc::clone(&numeric)));
    assert!(render(&dom).contains("sv-SE:Some(true):2"));
    update(&mut dom, options, Some(Rc::clone(&numeric)));
    update(&mut dom, direction, TextDirection::Rtl);
    assert!(render(&dom).contains("sv-SE:Some(true):2"));

    update(&mut dom, locale, "de-DE-u-co-phonebk");
    assert!(render(&dom).contains("de-DE-u-co-phonebk:Some(true):3"));
    update(&mut dom, options, Some(Rc::new((*numeric).clone())));
    assert!(render(&dom).contains("de-DE-u-co-phonebk:Some(true):4"));
    update(&mut dom, options, None);
    assert!(render(&dom).contains("de-DE-u-co-phonebk:None:5"));
}

#[test]
fn uses_the_nearest_provider_or_english_without_one() {
    let mut dom = VirtualDom::new(|| {
        use_context_provider(|| Signal::new(None::<Rc<CollatorOptions>>));
        rsx! {
            div { id: "unprovided", Probe {} }
            InternationalizationProvider { locale: "sv-SE",
                InternationalizationProvider { locale: "de-DE",
                    div { id: "nested", Probe {} }
                }
                div { id: "outer", Probe {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains(r#"id="unprovided"><output>en:None:1"#),
        "{html}"
    );
    assert!(
        html.contains(r#"id="nested"><output>de-DE:None:1"#),
        "{html}"
    );
    assert!(
        html.contains(r#"id="outer"><output>sv-SE:None:1"#),
        "{html}"
    );
}
