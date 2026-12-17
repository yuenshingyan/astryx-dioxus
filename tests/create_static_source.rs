use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::dioxus_core::Runtime;
use dioxus::prelude::*;

use astryx_dioxus::{
    CreateStaticSourceOptions, StaticSourceScopeError, TypeaheadOption, TypeaheadSearchResult,
    TypeaheadSearchSource, create_static_source, create_static_source_with_options,
};

fn entries() -> Vec<TypeaheadOption> {
    [
        ("b", "Banana"),
        ("a", "Apple"),
        ("d", "Disabled"),
        ("a", "Apricot"),
    ]
    .into_iter()
    .map(|(id, label)| TypeaheadOption {
        id: id.into(),
        label: label.into(),
        description: Some(format!("About {label}")),
        group: Some("Fruit".into()),
        is_disabled: id == "d",
        element: Some(rsx! { span { "custom {label}" } }),
    })
    .collect()
}

#[test]
fn bootstrap_and_blank_search_preserve_order_duplicates_disabled_and_metadata() {
    let items = entries();
    let source = create_static_source(items.clone());
    assert!(source.bootstrap() == items);
    for query in ["", " ", "\t\n", "\u{2003}", "\u{feff}"] {
        assert!(source.search(query) == items, "blank query {query:?}");
    }
    assert!(source.clone().bootstrap() == items);
    assert!(
        source.bootstrap() == items,
        "lookups do not consume entries"
    );
}

#[test]
fn substring_search_trims_query_and_ignores_case_without_sorting() {
    let items = entries();
    let source = create_static_source(items.clone());
    assert!(
        source.search("  A  ")
            == vec![
                items[0].clone(),
                items[1].clone(),
                items[2].clone(),
                items[3].clone()
            ]
    );
    assert!(source.search("AP") == vec![items[1].clone(), items[3].clone()]);
    assert!(source.search(" bAn ") == vec![items[0].clone()]);
    assert!(source.search("\u{feff}AP\u{feff}") == vec![items[1].clone(), items[3].clone()]);
    assert!(source.search("\u{0085}AP\u{0085}").is_empty());
    assert!(source.search("missing").is_empty());
    assert!(
        source.search("About").is_empty(),
        "description is not a search term"
    );
    assert!(
        source.search("Fruit").is_empty(),
        "group is not a search term"
    );
}

#[test]
fn keyword_matching_short_circuits_labels_and_never_runs_for_bootstrap_or_blank() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let captured = calls.clone();
    let items = entries();
    let source = create_static_source_with_options(
        items.clone(),
        CreateStaticSourceOptions {
            keywords: Some(Rc::new(move |item| {
                captured.borrow_mut().push(item.label.clone());
                if item.id == "b" {
                    vec!["Yellow".into(), "SNACK".into()]
                } else {
                    Vec::new()
                }
            })),
        },
    );
    assert!(source.bootstrap() == items);
    assert!(source.search(" \n ") == items);
    assert!(calls.borrow().is_empty());
    assert!(source.search(" snack ") == vec![items[0].clone()]);
    assert_eq!(*calls.borrow(), ["Banana", "Apple", "Disabled", "Apricot"]);
    calls.borrow_mut().clear();
    assert!(source.search("BAN") == vec![items[0].clone()]);
    assert_eq!(*calls.borrow(), ["Apple", "Disabled", "Apricot"]);
}

#[test]
fn unicode_case_conversion_and_empty_sources_are_supported() {
    let mut item = entries().remove(0);
    item.label = "ÉCLAIR".into();
    let source = create_static_source(vec![item.clone()]);
    assert!(source.search(" éclair ") == vec![item]);
    let empty = create_static_source(Vec::new());
    assert!(empty.bootstrap().is_empty());
    assert!(empty.search("anything").is_empty());
    assert!(empty.search("").is_empty());
}

#[test]
fn callback_adaptation_without_a_runtime_returns_a_useful_error() {
    assert!(
        create_static_source(entries()).try_into_search_source() == Err(StaticSourceScopeError)
    );
    assert!(
        StaticSourceScopeError
            .to_string()
            .contains("current Dioxus component scope")
    );
}

#[test]
fn runtime_without_a_component_scope_also_returns_an_error() {
    let dom = VirtualDom::new(|| rsx! {});
    dom.in_runtime(|| {
        assert!(Runtime::try_current().is_some());
        assert!(
            Runtime::try_current()
                .and_then(|runtime| runtime.try_current_scope_id())
                .is_none()
        );
        assert!(
            create_static_source(entries()).try_into_search_source() == Err(StaticSourceScopeError)
        );
    });
}

#[test]
fn callback_adaptation_in_a_component_preserves_bootstrap_and_callback_identity() {
    fn app() -> Element {
        let (expected, source) = use_hook(|| {
            let expected = entries();
            let source = create_static_source(expected.clone()).try_into_search_source();
            (expected, source)
        });
        let source = source.unwrap_or_else(|err| panic!("{err}"));
        assert!(source == source.clone());
        let TypeaheadSearchSource::Custom {
            bootstrap: Some(bootstrap),
            ..
        } = source
        else {
            panic!("expected callback adapter with bootstrap");
        };
        let TypeaheadSearchResult::Ready(items) = bootstrap.call(()) else {
            panic!("static bootstrap must be synchronous");
        };
        assert!(items == expected);
        rsx! { p { "adapted" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert!(dioxus_ssr::render(&dom).contains("adapted"));
}
