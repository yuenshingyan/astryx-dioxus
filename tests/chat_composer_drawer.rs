use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatComposerDrawer;

fn render_drawer(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn arbitrary_attachment_context_and_preview_children_need_no_variant_or_size() {
    let html = render_drawer(|| {
        rsx! {
            ChatComposerDrawer {
                a { href: "/attachment.pdf", "Attachment" }
                section { "aria-label": "Context", p { "Project notes" } }
                figure { img { src: "/preview.png", alt: "Preview" } figcaption { "Preview caption" } }
            }
        }
    });
    for expected in [
        "<a href=\"/attachment.pdf\">Attachment</a>",
        "<section aria-label=\"Context\"><p>Project notes</p></section>",
        "src=\"/preview.png\"",
        "alt=\"Preview\"",
        "<figcaption>Preview caption</figcaption>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("aria-expanded"), "{html}");
}

#[test]
fn count_without_initial_state_is_expanded_and_custom_label_names_disclosure() {
    let html = render_drawer(|| {
        rsx! { ChatComposerDrawer { count: 2, label: "Attachments", p { "Two files" } } }
    });
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(
        html.contains("aria-label=\"Collapse Attachments\""),
        "{html}"
    );
    assert!(!html.contains("data-collapsed"), "{html}");
    let (_, region) = html
        .split_once("astryx-chat-composer-drawer__region")
        .expect("region");
    assert!(!region.contains(" inert"), "{html}");
    assert!(region.contains("<p>Two files</p>"), "{html}");
}

#[test]
fn controlled_collapsed_wins_over_expanded_default_with_custom_summary() {
    let html = render_drawer(|| {
        rsx! {
            ChatComposerDrawer { count: 7, label: "Sources", is_collapsed: true,
                default_is_collapsed: false,
                collapsed_summary: rsx! { strong { "Ready to reference" } },
                p { "Source preview" }
            }
        }
    });
    assert!(html.contains("data-collapsed=\"true\""), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(html.contains("aria-label=\"Expand Sources\""), "{html}");
    assert_eq!(
        html.matches("<strong>Ready to reference</strong>").count(),
        1
    );
    assert!(!html.contains("astryx-badge"), "{html}");
    assert!(!html.contains(">Sources</span>"), "{html}");
    assert!(!html.contains("aria-label=\"Expand Ready"), "{html}");
    let (_, region) = html
        .split_once("astryx-chat-composer-drawer__region")
        .expect("region");
    assert!(region.contains(" inert"), "{html}");
    assert!(region.contains("<p>Source preview</p>"), "{html}");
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
