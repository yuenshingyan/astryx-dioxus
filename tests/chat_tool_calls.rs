use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ChatToolCallItem, ChatToolCallStatus, ChatToolCalls, InternationalizationProvider,
    MessagesByLocale,
};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

fn call(name: &str) -> ChatToolCallItem {
    ChatToolCallItem {
        key: name.into(),
        name: name.into(),
        ..Default::default()
    }
}

#[test]
fn empty_calls_omit_the_root_and_a_single_call_has_no_group_disclosure() {
    let empty = render_app(|| rsx! { ChatToolCalls { calls: vec![] } });
    assert!(!empty.contains("astryx-chat-tool-calls"), "{empty}");

    let single = render_app(|| rsx! { ChatToolCalls { calls: vec![call("inspect_records")] } });
    assert!(single.contains("inspect_records"), "{single}");
    assert!(single.contains("data-status=\"complete\""), "{single}");
    assert!(!single.contains("aria-expanded"), "{single}");
}

#[test]
fn expanded_rows_keep_order_and_show_status_and_caller_metadata() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls { default_is_expanded: true, calls: vec![
                ChatToolCallItem { status: ChatToolCallStatus::Pending, ..call("fetch_draft") },
                ChatToolCallItem { status: ChatToolCallStatus::Running, ..call("check_draft") },
                ChatToolCallItem {
                    target: Some("draft.txt".into()), node: Some("workspace".into()),
                    duration: Some("120ms".into()), additions: Some(7), deletions: Some(0),
                    stats: Some(rsx! { em { "2 files reviewed" } }), ..call("revise_draft")
                },
                ChatToolCallItem {
                    status: ChatToolCallStatus::Error, error_message: Some("Draft is locked".into()),
                    duration: Some("800ms".into()), ..call("publish_draft")
                },
            ] }
        }
    });
    for expected in [
        "aria-expanded=\"true\"",
        "4 tool calls",
        "data-status=\"pending\"",
        "data-status=\"running\"",
        "data-status=\"complete\"",
        "data-status=\"error\"",
        "draft.txt",
        "workspace",
        "120ms",
        "+7",
        "-0",
        "2 files reviewed",
        "title=\"Draft is locked\"",
        "Error: Draft is locked",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("800ms"), "{html}");
    let mut rows = html.as_str();
    for name in [
        "fetch_draft",
        "check_draft",
        "revise_draft",
        "publish_draft",
    ] {
        rows = rows
            .split_once(name)
            .unwrap_or_else(|| panic!("missing ordered row {name}: {html}"))
            .1;
    }
}

#[test]
fn expanded_count_uses_the_locale_catalog() {
    let html = render_app(|| {
        let messages = MessagesByLocale::from([(
            "fr".into(),
            [(
                "@astryx.chatToolCalls.groupLabel".into(),
                "{count} appels".into(),
            )]
            .into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                ChatToolCalls { calls: vec![call("read"), call("verify")], is_expanded: true }
            }
        }
    });
    assert!(html.contains("2 appels"), "{html}");
    assert!(!html.contains("2 tool calls"), "{html}");
}

#[test]
fn controlled_collapse_overrides_the_initial_default_and_keeps_the_custom_label_off_the_preview() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls {
                calls: vec![call("older_call"), call("latest_call")],
                is_expanded: false, default_is_expanded: true, label: "Review steps",
            }
        }
    });
    let (header, _) = html.split_once("</button>").expect("group disclosure");
    assert!(header.contains("aria-expanded=\"false\""), "{header}");
    assert!(header.contains("latest_call"), "{header}");
    assert!(!header.contains("older_call"), "{header}");
    assert!(!html.contains("Review steps"), "{html}");
}
