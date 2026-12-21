use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{ChatLayout, ChatLayoutScrollAction, ChatMessageList};

// Source pin476a3153417dbf75c565f7df05b0784e94ddd59e distinguishes
// top-level absent/false/empty-array children from scalar content. These SSR
// cases supplement, rather than replace, the existing list rendering tests.
#[test]
fn scalar_children_take_precedence_even_when_they_have_no_visible_glyphs() {
    for text in ["", " ", "0"] {
        let html = render_element(rsx! {
            ChatMessageList {
                empty_state: rsx! { span { "Fallback must not replace scalar content" } },
                "{text}"
            }
        });
        assert!(
            !html.contains("Fallback must not replace scalar content"),
            "{html}"
        );
        assert!(!html.contains("astryx-chat-message-list__empty"), "{html}");
        assert!(html.contains("role=\"log\""), "{html}");
    }
    // Rust RSX formats numeric scalars as text instead of accepting React's number node.
    let zero = 0;
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "Fallback must not replace numeric zero" }, "{zero}" }
    });
    assert!(html.contains(">0</div>"), "{html}");
    assert!(
        !html.contains("Fallback must not replace numeric zero"),
        "{html}"
    );
    assert!(!html.contains("astryx-chat-message-list__empty"), "{html}");
}

#[test]
fn absent_children_do_not_create_an_empty_wrapper_for_an_unrenderable_empty_slot() {
    let html = render_element(rsx! {
        ChatMessageList {
            empty_state: rsx! { if false { "Unavailable empty state" } }
        }
    });
    assert!(!html.contains("Unavailable empty state"), "{html}");
    assert!(!html.contains("astryx-chat-message-list__empty"), "{html}");
    assert!(html.contains("role=\"log\""), "{html}");
}

#[component]
fn EmptyLayoutFixture() -> Element {
    rsx! {
        ChatLayout {
            composer: rsx! { button { "Caller composer" } },
            scroll_button: ChatLayoutScrollAction::Hidden,
            empty_state: rsx! { "Layout fallback must not replace a transcript" },
            ChatMessageList {
                empty_state: rsx! { "Transcript empty state" }
            }
        }
    }
}

#[test]
fn layout_and_transcript_empty_slots_keep_their_public_ownership() {
    let mut app = VirtualDom::new(EmptyLayoutFixture);
    app.rebuild_in_place();
    let html = render(&app);
    assert!(html.contains("Transcript empty state"), "{html}");
    assert!(html.contains("Caller composer"), "{html}");
    assert!(html.contains("astryx-chat-message-list__empty"), "{html}");
    assert!(
        !html.contains("Layout fallback must not replace a transcript"),
        "{html}"
    );
    assert!(!html.contains("astryx-chat-layout__empty"), "{html}");
}
