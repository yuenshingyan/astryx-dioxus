use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/chat_layout.rs"]
mod chat_layout;

// Render the actual registered showcase, not a second copy of its examples.
fn showcase_html() -> String {
    let mut dom = VirtualDom::new(chat_layout::ChatLayoutExamples);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn full_page_showcase_uses_dynamic_viewport_height_on_host() {
    let html = showcase_html();
    let host = html
        .split("height:100dvh")
        .nth(1)
        .expect("full-page host must use dynamic viewport height");
    let layout = host.split("id=\"chat-layout-showcase\"").next().unwrap();
    assert!(layout.contains("astryx-chat-layout"), "{layout}");
    assert!(!html.contains("height:100vh"), "{html}");
}

#[test]
fn panel_view_preserves_named_compact_review_conversation() {
    let html = showcase_html();
    let panel = html
        .split("ChatLayout — Panel View</h3>")
        .nth(1)
        .expect("named panel example");
    let panel = panel.split("<h3").next().unwrap();
    for expected in [
        "width:450px;max-width:100%;height:600px",
        "id=\"chat-layout-panel\"",
        "data-density=\"compact\"",
        "Today",
        "Can you review the Button component and fix the focus ring?",
        "Nice, can you also check the Card component?",
        "Ask something...",
    ] {
        assert!(panel.contains(expected), "missing {expected}: {panel}");
    }
    assert_eq!(panel.matches("<article").count(), 4, "{panel}");
    for article in panel.split("<article").skip(1) {
        let attributes = article.split('>').next().unwrap();
        assert!(
            attributes.contains("data-density=\"compact\""),
            "{attributes}"
        );
    }
}

#[test]
fn named_chat_layout_showcase_preserves_token_and_ghost_reply() {
    let html = showcase_html();
    // The pinned metadata name is ChatLayout; its displayName is Chat Layout.
    assert!(html.contains("<h2>ChatLayout</h2>"), "{html}");
    let showcase = html.split("Chat Layout</h3>").nth(1).expect("display name");
    for expected in [
        "id=\"chat-layout-showcase\"",
        "/review",
        "the changes in this file",
        "data-variant=\"ghost\"",
        "Reading the file now...",
        "Ask something...",
    ] {
        assert!(
            showcase.contains(expected),
            "missing {expected}: {showcase}"
        );
    }
    assert_eq!(showcase.matches("<article").count(), 2, "{showcase}");
}
