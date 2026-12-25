use astryx_dioxus::{
    RichTextView, StreamingTextSpeed, UseStreamingTextOptions, use_streaming_text,
};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[test]
fn stored_code_copy_controls_keep_their_accessible_names_and_document_order_on_ssr() {
    fn plugin() -> Element {
        rsx! { button { "Plugin action" } }
    }

    fn app() -> Element {
        let value = r#"{"root":{"type":"root","children":[
            {"type":"code","language":"rust","children":[{"type":"text","text":"fn bound() {}"}]},
            {"type":"code","children":[{"type":"tab"},{"type":"linebreak"}]},
            {"type":"paragraph","children":[{"type":"link","url":"/next","children":[{"type":"text","text":"Next"}]}]}
        ]}}"#;
        rsx! {
            RichTextView {
                value,
                plugins: rsx! { {plugin()} },
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (content, controls) = html.split_once("astryx-rich-text__code-headers").unwrap();
    assert!(content.contains("fn bound() {}"));
    assert!(content.contains("href=\"/next\""));
    assert!(!content.contains("<button"));
    let (copy, _) = controls.split_once("Plugin action").unwrap();
    assert_eq!(copy.matches("aria-label=\"Copy code\"").count(), 2);
    assert!(copy.contains("data-richtext-code-header=\"0\""));
    assert!(copy.contains("data-richtext-code-header=\"1\""));
    assert!(copy.contains(">rust</span>"));
    assert!(!copy.contains("fn bound()"));
    assert!(!copy.contains("data-positioned"));
}

#[test]
fn instant_and_completed_streams_do_not_wait_for_closed_markdown_or_a_word_boundary_on_ssr() {
    fn app() -> Element {
        let target = "👩‍💻 café [nested [label]](open";
        let active = use_streaming_text(target, true, None);
        let complete = use_streaming_text(target, false, None);
        let instant = use_streaming_text(
            target,
            true,
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Instant,
            }),
        );
        rsx! { p { "{active}" } p { "{complete}" } p { "{instant}" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(
        render(&dom),
        "<p></p><p>👩‍💻 café [nested [label]](open</p><p>👩‍💻 café [nested [label]](open</p>"
    );
}
