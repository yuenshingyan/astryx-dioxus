use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::use_outline_from_dom;

#[test]
fn non_browser_mount_does_not_collect_or_change_rendered_headings() {
    let mut dom = VirtualDom::new(|| {
        let container_ref =
            use_signal(|| Some(MountedEvent::new(Rc::new(MountedData::new(())), false)));
        let count = use_outline_from_dom(container_ref.into()).len();
        rsx! {
            article {
                h2 { id: "keep:This-ID", "Heading with an ID" }
                section { h3 { "Heading without an ID" } }
            }
            output { "Outline items: {count}" }
        }
    });
    dom.rebuild_in_place();

    let html = render(&dom);
    assert!(
        html.contains("<h2 id=\"keep:This-ID\">Heading with an ID</h2>"),
        "{html}"
    );
    assert!(
        html.contains("<section><h3>Heading without an ID</h3></section>"),
        "{html}"
    );
    assert!(html.contains("<output>Outline items: 0</output>"), "{html}");
}
