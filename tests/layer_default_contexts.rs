use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/layer_scoped_context.rs"]
mod source_showcase;

#[test]
fn actual_layer_default_fixture_keeps_owner_and_inner_rendering_distinct() {
    let html = render_element(rsx! { source_showcase::LayerDefaultContextExamples {} });
    for id in [
        "outer-header",
        "sibling-footer",
        "inner-header",
        "inner-footer",
        "grandchild-header",
    ] {
        let needle = format!("id=\"default-context-{id}\"");
        let at = html.find(&needle).expect("band ID");
        let start = html[..at].rfind('<').expect("tag start");
        let end = at + html[at..].find('>').expect("tag end");
        assert!(
            html[start..=end].contains("data-divider=\"true\""),
            "{html}"
        );
    }
    for id in ["clear-header", "clear-footer", "deep-header"] {
        let needle = format!("id=\"default-context-{id}\"");
        let at = html.find(&needle).expect("band ID");
        let start = html[..at].rfind('<').expect("tag start");
        let end = at + html[at..].find('>').expect("tag end");
        assert!(!html[start..=end].contains("data-divider="), "{html}");
    }
    for item in ["outer", "inner"] {
        assert!(
            html.contains(&format!("data-testid=\"default-context-{item}-item\"")),
            "{html}"
        );
    }
    for item in ["clear", "deep"] {
        assert!(
            html.contains(&format!(
                "data-testid=\"default-context-{item}-item-label\""
            )),
            "{html}"
        );
        assert!(
            html.contains(&format!(
                "data-testid=\"default-context-{item}-item-value\""
            )),
            "{html}"
        );
    }
}
