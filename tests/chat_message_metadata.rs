use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup, ChatMessageMetadata, ChatMessageSender,
    ChatMessageStatus, IconFactory, IconRequest, InternationalizationProvider, MessagesByLocale,
    Theme, ThemeName,
};

#[test]
fn empty_metadata_has_no_row() {
    let html =
        render_element(rsx! { ChatMessageMetadata { timestamp: rsx! {}, footer: rsx! { "" } } });
    assert!(!html.contains("astryx-chat-message-metadata"), "{html}");
}

#[test]
fn non_rendering_scalar_does_not_leave_a_separator_or_default_status() {
    let html = render_element(rsx! {
        ChatMessageMetadata { timestamp: rsx! { "12:00" }, footer: rsx! { if false { "Hidden" } } }
        ChatMessageMetadata { timestamp: rsx! { "" }, footer: rsx! { "Model info" } }
    });
    assert!(html.contains(">12:00</span>") && html.contains("Model info"));
    assert!(!html.contains('·') && !html.contains("data-status") && !html.contains("Hidden"));
}

#[test]
fn empty_scalar_slots_do_not_leave_dots_before_status() {
    let html = render_element(rsx! {
        ChatMessageMetadata { timestamp: rsx! { "" }, footer: rsx! { if false { "Hidden" } },
            status: ChatMessageStatus::Read,
        }
    });
    assert!(
        html.contains("data-status=\"read\"") && html.contains(">Read</span>"),
        "{html}"
    );
    assert!(!html.contains('·') && !html.contains("Hidden"), "{html}");
}

#[test]
fn plain_timestamp_can_follow_raw_message_content_or_the_last_bubble() {
    let raw_message = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { "Just now" } } },
            p { "Raw reply" }
        }
    });
    assert!(
        raw_message.contains(">Raw reply</p></div><div class=\"astryx-chat-message__metadata\">")
            && !raw_message.contains("astryx-chat-message-bubble__metadata"),
        "{raw_message}"
    );
    let bubble_message = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            ChatMessageBubble { group: ChatMessageBubbleGroup::First, "First bubble" }
            ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { "Just now" } } },
                "Last bubble"
            }
        }
    });
    assert!(
        bubble_message
            .contains(">Last bubble</div><div class=\"astryx-chat-message-bubble__metadata\"")
            && !bubble_message.contains("astryx-chat-message__metadata"),
        "{bubble_message}"
    );
    for html in [raw_message, bubble_message] {
        assert_eq!(html.matches("<span>Just now</span>").count(), 1, "{html}");
        assert!(
            !html.contains("data-status") && !html.contains('·'),
            "{html}"
        );
    }
}

#[test]
fn zero_is_present_in_both_slots() {
    let zero = 0;
    let html = render_element(rsx! {
        ChatMessageMetadata { timestamp: rsx! { "{zero}" }, footer: rsx! { "{zero}" } }
    });
    assert!(html.contains("<span>0</span><span>·</span>0"), "{html}");
}

#[component]
fn CallerFooter() -> Element {
    rsx! { button { r#type: "button", "aria-label": "Retry this message", "↻" } }
}

#[test]
fn composite_footer_keeps_its_caller_supplied_action_name() {
    let html = render_element(rsx! {
        ChatMessageMetadata { timestamp: rsx! { "12:00" }, footer: rsx! { CallerFooter {} } }
    });
    assert_eq!(html.matches('·').count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Retry this message\""), "{html}");
}

#[component]
fn EmptyCallerFooter() -> Element {
    rsx! {}
}

#[test]
fn caller_components_are_not_inspected_for_emptiness() {
    let html = render_element(rsx! {
        ChatMessageMetadata { timestamp: rsx! { "12:00" }, footer: rsx! { EmptyCallerFooter {} } }
    });
    assert_eq!(html.matches('·').count(), 1, "{html}");
}

#[test]
fn status_caption_uses_catalog_unless_explicitly_overridden() {
    let messages = MessagesByLocale::from([(
        "fr".into(),
        [("@astryx.chat.status.read".into(), "Lu".into())].into(),
    )]);
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr-CA", messages,
            ChatMessageMetadata { status: ChatMessageStatus::Read }
            ChatMessageMetadata { status: ChatMessageStatus::Read, status_label: "Vu" }
            ChatMessageMetadata { status: ChatMessageStatus::Sent }
        }
    });
    for caption in ["Lu", "Vu", "Sent"] {
        assert!(html.contains(&format!("title=\"{caption}\"")), "{html}");
        assert!(html.contains(&format!(">{caption}</span>")), "{html}");
    }
}

#[test]
fn separates_present_slots_and_preserves_dom_order() {
    let html = render_element(rsx! {
        ChatMessageMetadata { id: "detail", is_user: true, timestamp: rsx! { "0" },
            footer: rsx! { button { "Retry" } }, status: ChatMessageStatus::Error, status_label: "Not sent",
        }
    });
    assert_eq!(html.matches('·').count(), 2, "{html}");
    assert!(
        html.contains("<span>0</span>")
            && html.contains("id=\"detail\"")
            && html.contains("data-user=\"true\""),
        "{html}"
    );
    assert!(html.find("Retry").unwrap() < html.find("Not sent").unwrap());
    assert!(
        !html.contains("aria-live") && !html.contains("aria-label"),
        "{html}"
    );
}

fn status_glyph(name: &'static str, request: IconRequest) -> Element {
    rsx! {
        svg { "data-semantic-icon": name, "data-semantic-size": request.size.as_str(),
            path { d: "M1 1L2 2" }
        }
    }
}

fn clock(request: IconRequest) -> Element {
    status_glyph("clock", request)
}

fn check(request: IconRequest) -> Element {
    status_glyph("check", request)
}

fn check_double(request: IconRequest) -> Element {
    status_glyph("checkDouble", request)
}

fn status_error(request: IconRequest) -> Element {
    status_glyph("error", request)
}

fn nearest(request: IconRequest) -> Element {
    status_glyph("nearest", request)
}

fn empty_status_icon(_: IconRequest) -> Element {
    VNode::empty()
}

#[test]
fn every_status_uses_the_source_semantic_name_and_extra_small_theme_artwork() {
    let theme = ThemeName::CORE
        .with_icon_factories([
            ("clock".into(), clock as IconFactory),
            ("check".into(), check as IconFactory),
            ("checkDouble".into(), check_double as IconFactory),
            ("error".into(), status_error as IconFactory),
        ])
        .unwrap();
    let html = render_element(rsx! {
        Theme { theme,
            for status in [ChatMessageStatus::Sending, ChatMessageStatus::Sent,
                ChatMessageStatus::Delivered, ChatMessageStatus::Read, ChatMessageStatus::Error] {
                ChatMessageMetadata { status }
            }
        }
    });
    for (name, count) in [("clock", 1), ("check", 1), ("checkDouble", 2), ("error", 1)] {
        assert_eq!(
            html.matches(&format!("data-semantic-icon=\"{name}\""))
                .count(),
            count,
            "{html}"
        );
    }
    assert_eq!(
        html.matches("data-semantic-size=\"xsm\"").count(),
        5,
        "{html}"
    );
    for caption in ["Sending", "Sent", "Delivered", "Read", "Failed"] {
        assert!(html.contains(&format!("title=\"{caption}\"")), "{html}");
        assert!(html.contains(&format!(">{caption}</span>")), "{html}");
    }
    assert!(
        !html.contains("aria-label") && !html.contains("aria-live"),
        "{html}"
    );
}

#[test]
fn nearest_theme_owns_delivery_glyphs_without_changing_status_captions() {
    let outer = ThemeName::CORE
        .with_icon_factories([("checkDouble".into(), check_double as IconFactory)])
        .unwrap();
    let inner = ThemeName::CORE
        .with_icon_factories([("checkDouble".into(), nearest as IconFactory)])
        .unwrap();
    let html = render_element(rsx! {
        Theme { theme: outer,
            ChatMessageMetadata { status: ChatMessageStatus::Read }
            Theme { theme: inner,
                ChatMessageMetadata { status: ChatMessageStatus::Delivered }
            }
            ChatMessageMetadata { status: ChatMessageStatus::Read }
        }
    });
    assert_eq!(
        html.matches("data-semantic-icon=\"checkDouble\"").count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches("data-semantic-icon=\"nearest\"").count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("title=\"Read\"").count(), 2, "{html}");
    assert!(html.contains("title=\"Delivered\""), "{html}");
}

#[test]
fn explicit_empty_theme_glyph_does_not_fall_back_or_remove_the_caption() {
    let theme = ThemeName::CORE
        .with_icon_factories([("checkDouble".into(), empty_status_icon as IconFactory)])
        .unwrap();
    let html = render_element(rsx! {
        Theme { theme, ChatMessageMetadata { status: ChatMessageStatus::Read } }
    });
    assert!(!html.contains("<svg"), "{html}");
    assert!(
        html.contains("data-status=\"read\"") && html.contains(">Read</span>"),
        "{html}"
    );
}
