use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::use_outline_from_dom;

#[test]
fn null_article_ref_returns_no_items_even_with_headings_in_ssr() {
    let mut dom = VirtualDom::new(|| {
        let container_ref = use_signal(|| None::<MountedEvent>);
        let items = use_outline_from_dom(container_ref.into());
        let count = items.len();
        rsx! {
            article {
                h2 { id: "intro", "Introduction" }
            }
            output { "Outline items: {count}" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<h2 id=\"intro\">Introduction</h2>"),
        "{html}"
    );
    assert!(html.contains("<output>Outline items: 0</output>"), "{html}");
}
