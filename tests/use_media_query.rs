use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::use_media_query;

#[path = "../examples/showcase/use_media_query.rs"]
mod showcase;
use showcase::UseMediaQueryExamples;

#[test]
fn first_render_is_false_for_arbitrary_css_queries() {
    let _: fn(&str) -> bool = use_media_query;
    fn app() -> Element {
        let is_matching = use_media_query("all, print and (width >= 48rem)");
        rsx! { p { "Matches: {is_matching}" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<p>Matches: false</p>");
}

#[test]
fn showcase_renders_all_three_categories_with_nonmatching_defaults() {
    let mut dom = VirtualDom::new(UseMediaQueryExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Viewport-width layout switching"));
    assert!(html.contains("Color-scheme preference"));
    assert!(html.contains("Motion preference"));
    assert!(html.contains("data-direction=\"vertical\""));
    assert!(html.contains("aria-pressed=\"false\""));
    assert!(html.contains("id=\"use-media-query-color\">No dark match</p>"));
    assert!(html.contains("id=\"use-media-query-motion\">No reduce match</p>"));
    for attribute in [
        "data-first-width=\"false\"",
        "data-first-color=\"false\"",
        "data-first-motion=\"false\"",
        "data-renders=\"1\"",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    assert!(html.contains("Prefer Astryx responsive tokens and component props"));
    assert!(html.contains("Use CSS if the layout must match on first paint"));
    assert!(html.contains("id=\"use-media-query-mount\""));
    assert!(html.contains("id=\"use-media-query-reader-toggle\""));
}
