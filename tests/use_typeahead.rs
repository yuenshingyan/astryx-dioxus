use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseTypeaheadOptions, use_typeahead};

#[path = "../examples/showcase/use_typeahead.rs"]
mod showcase;

use showcase::UseTypeaheadExamples;

#[test]
fn defaults_require_only_labels_and_match_callback() {
    fn app() -> Element {
        let options = UseTypeaheadOptions::new(
            use_callback(|()| vec![None, Some("Canada".into())]),
            use_callback(|_| panic!("SSR must not report a match")),
        );
        assert_eq!(options.reset_ms, 750);
        assert!(options.get_current_index.is_none());
        assert!(options.is_disabled.is_none());
        use_typeahead(options).reset();
        rsx! { div { "No mounted collection" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert!(render(&dom).contains("No mounted collection"));
}

#[test]
fn country_example_keeps_dom_order_and_separates_focus_from_selection() {
    let mut dom = VirtualDom::new(UseTypeaheadExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("useTypeahead — Type to Focus a Country"),
        "{html}"
    );
    let group = html
        .split('<')
        .filter_map(|tag| tag.split_once('>').map(|(opening, _)| opening))
        .find(|tag| tag.contains("id=\"use-typeahead-countries\""))
        .unwrap_or_else(|| panic!("country group missing: {html}"));
    assert!(group.starts_with("div "), "{group}");
    assert!(group.contains("role=\"group\""), "{group}");
    assert!(group.contains("aria-label=\"Country\""), "{group}");
    assert!(group.contains("data-direction=\"vertical\""), "{group}");
    assert!(html.contains("Selected: none"), "{html}");
    assert_eq!(html.matches("<button").count(), 8, "{html}");
    assert_eq!(html.matches("aria-pressed=\"false\"").count(), 8, "{html}");
    let mut start = 0;
    for label in [
        "Belgium", "Brazil", "Bulgaria", "Canada", "Chile", "Denmark", "Éire", "Finland",
    ] {
        start += html[start..]
            .find(label)
            .unwrap_or_else(|| panic!("{label} missing or out of order: {html}"))
            + label.len();
    }
}
