use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatComposerDrawer;

fn render_drawer(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn count_zero_enables_the_default_items_summary_and_disclosure() {
    let html = render_drawer(|| {
        rsx! { ChatComposerDrawer { count: 0, default_is_collapsed: true, p { "Notes" } } }
    });
    let (_, rest) = html
        .split_once("aria-controls=\"")
        .expect("disclosure association");
    let (id, _) = rest.split_once('"').expect("content id");
    for expected in [
        "aria-expanded=\"false\"",
        "aria-label=\"Expand Items\"",
        "class=\"astryx-badge",
        "data-variant=\"neutral\"",
        ">0</",
        ">Items</span>",
        "<p>Notes</p>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(html.contains(&format!("id=\"{id}\" inert")), "{html}");
}

#[test]
fn no_count_ignores_collapse_state_and_custom_summary() {
    let html = render_drawer(|| {
        rsx! {
            ChatComposerDrawer { default_is_collapsed: true, is_collapsed: true,
                collapsed_summary: rsx! { "Not shown" },
                article { "Attachment preview" }
            }
        }
    });
    assert!(
        html.contains("<article>Attachment preview</article>"),
        "{html}"
    );
    for absent in ["aria-controls", "data-collapsed", " inert", "Not shown"] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn controlled_state_overrides_default_and_custom_summary_stays_outside_the_button() {
    let html = render_drawer(|| {
        rsx! {
            ChatComposerDrawer { count: 3, label: "Context", default_is_collapsed: true, is_collapsed: false,
                collapsed_summary: rsx! { button { r#type: "button", "Context ready" } },
                p { "Context preview" }
            }
        }
    });
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("aria-label=\"Collapse Context\""), "{html}");
    let (disclosure, rest) = html.split_once("</button>").expect("native disclosure");
    assert_eq!(disclosure.matches("<button").count(), 1, "{html}");
    assert!(!disclosure.contains("Context ready"), "{html}");
    assert!(rest.contains("aria-hidden=\"true\" inert"), "{html}");
    assert!(
        rest.contains("<button type=\"button\">Context ready</button>"),
        "{html}"
    );
    assert!(
        !rest.contains("astryx-badge") && !rest.contains(">Context</span>"),
        "{html}"
    );
    assert!(!html.contains("data-collapsed"), "{html}");
}
