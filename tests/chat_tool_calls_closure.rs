use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ChatToolCallItem, ChatToolCallStatus, ChatToolCalls, InternationalizationProvider,
    MessagesByLocale,
};

#[path = "../examples/showcase/chat_tool_calls.rs"]
mod showcase;

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

fn call(key: &str) -> ChatToolCallItem {
    ChatToolCallItem {
        key: key.into(),
        name: key.into(),
        ..Default::default()
    }
}

#[test]
fn arbitrary_names_and_rich_stats_are_content_not_style_variants() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls { calls: vec![ChatToolCallItem {
                name: "customer.review/v2 <custom>".into(),
                stats: Some(rsx! { strong { "7 cache hits / 19 records" } }),
                ..call("opaque-key")
            }] }
        }
    });
    assert!(
        html.contains("customer.review/v2 &#60;custom&#62;"),
        "{html}"
    );
    assert!(!html.contains("<custom>"), "{html}");
    assert!(
        html.contains("class=\"astryx-chat-tool-calls__name\""),
        "{html}"
    );
    assert!(
        html.contains("<strong>7 cache hits / 19 records</strong>"),
        "{html}"
    );
    assert!(html.contains("data-status=\"complete\""), "{html}");
    assert!(!html.contains("astryx-chat-tool-calls--customer"), "{html}");
}

#[test]
fn named_showcase_and_statuses_render_the_existing_examples_together() {
    let html = render_app(showcase::ChatToolCallsExamples);
    let (named, remainder) = html
        .split_once("ChatToolCalls — Expandable")
        .expect("expandable heading");
    assert!(named.contains("<h2>ChatToolCalls</h2>"), "{named}");
    for expected in ["git diff --stat", "340ms", "formatDate.ts", "+12", "-3"] {
        assert!(named.contains(expected), "missing {expected}: {named}");
    }
    let statuses = remainder
        .split_once("ChatToolCalls — Statuses")
        .expect("statuses heading")
        .1
        .split_once("ChatToolCalls — Simple")
        .expect("simple heading")
        .0;
    assert!(statuses.contains("4 tool calls"), "{statuses}");
    assert!(statuses.contains("aria-expanded=\"true\""), "{statuses}");
    for status in ["pending", "running", "complete", "error"] {
        assert_eq!(
            statuses
                .matches(&format!("data-status=\"{status}\""))
                .count(),
            1,
            "{statuses}"
        );
    }
    for target in ["yarn build", "yarn test", "src/App.tsx", "yarn lint"] {
        assert!(statuses.contains(target), "{statuses}");
    }
}

#[test]
fn simple_recipe_renders_single_inline_then_expanded_group_with_diff_stats() {
    let html = render_app(showcase::ChatToolCallsExamples);
    let simple = html
        .split_once("ChatToolCalls — Simple</h3>")
        .expect("simple heading")
        .1
        .split_once("<h3>Collapsed preview and inline result</h3>")
        .expect("next recipe heading")
        .0;
    let (inline, group) = simple.split_once("<button").expect("group disclosure");
    for expected in ["bash", "git status", "1.2s"] {
        assert!(inline.contains(expected), "missing {expected}: {inline}");
    }
    assert_eq!(inline.matches("data-status=\"complete\"").count(), 1);
    assert!(!inline.contains("aria-expanded"), "{inline}");
    assert!(
        !inline.contains("astryx-chat-tool-calls__chevron"),
        "{inline}"
    );
    assert_eq!(group.matches("<button").count(), 0, "{group}");
    let (header, rows) = group.split_once("</button>").expect("group header");
    assert!(header.contains("aria-expanded=\"true\""), "{header}");
    assert!(header.contains("3 tool calls"), "{header}");
    assert!(!rows.contains(" hidden"), "{rows}");
    assert_eq!(rows.matches("data-status=\"complete\"").count(), 3);
    assert_eq!(rows.matches("src/components/DataGrid.tsx").count(), 2);
    assert_eq!(rows.matches("src/components/DataGrid.test.tsx").count(), 1);
    for expected in ["read", "edit", "30ms", "85ms", "60ms", "+24", "-8", "+45"] {
        assert!(rows.contains(expected), "missing {expected}: {rows}");
    }
    assert_eq!(rows.matches("astryx-chat-tool-calls__added").count(), 2);
    assert_eq!(rows.matches("astryx-chat-tool-calls__removed").count(), 1);
}

#[test]
fn only_complete_calls_render_duration_and_only_errors_render_error_message() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls { default_is_expanded: true, calls: vec![
                ChatToolCallItem {
                    status: ChatToolCallStatus::Pending, duration: Some("pending-duration".into()),
                    error_message: Some("pending-stale-error".into()), ..call("pending")
                },
                ChatToolCallItem {
                    status: ChatToolCallStatus::Running, duration: Some("running-duration".into()),
                    error_message: Some("running-stale-error".into()), ..call("running")
                },
                ChatToolCallItem {
                    duration: Some("complete-duration".into()),
                    error_message: Some("complete-stale-error".into()), ..call("complete")
                },
                ChatToolCallItem {
                    status: ChatToolCallStatus::Error, duration: Some("error-duration".into()),
                    error_message: Some("Command refused".into()), ..call("error")
                },
            ] }
        }
    });
    for status in ["pending", "running", "complete", "error"] {
        assert!(
            html.contains(&format!("data-status=\"{status}\"")),
            "{html}"
        );
    }
    assert!(html.contains("complete-duration"), "{html}");
    assert!(html.contains("title=\"Command refused\""), "{html}");
    assert!(html.contains("Error: Command refused"), "{html}");
    for absent in [
        "pending-duration",
        "running-duration",
        "error-duration",
        "pending-stale-error",
        "running-stale-error",
        "complete-stale-error",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn collapsed_default_uses_translated_count_and_latest_target_not_custom_summary() {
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
                ChatToolCalls { label: "Custom summary", calls: vec![
                    call("older"),
                    ChatToolCallItem {
                        status: ChatToolCallStatus::Error,
                        target: Some("latest.txt".into()),
                        error_message: Some("Access denied".into()), ..call("latest")
                    },
                ] }
            }
        }
    });
    let (header, rows) = html.split_once("</button>").expect("group button");
    for expected in [
        "aria-expanded=\"false\"",
        "latest",
        "latest.txt",
        "2 appels",
        "Error: Access denied",
    ] {
        assert!(header.contains(expected), "missing {expected}: {header}");
    }
    assert!(!header.contains("older"), "{header}");
    assert!(!html.contains("Custom summary"), "{html}");
    assert!(rows.contains("hidden"), "{rows}");
}

#[test]
fn controlled_open_overrides_default_false_and_uses_custom_summary() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls {
                calls: vec![call("first"), call("last")],
                is_expanded: true, default_is_expanded: false, label: "Execution history",
            }
        }
    });
    let (header, _) = html.split_once("</button>").expect("group button");
    assert!(header.contains("aria-expanded=\"true\""), "{header}");
    assert!(header.contains("Execution history"), "{header}");
    assert!(!header.contains("2 tool calls"), "{header}");
    assert!(!header.contains("last"), "{header}");
}

#[test]
fn result_detail_is_lazy_and_zero_stats_remain_renderable_caller_content() {
    let html = render_app(|| {
        rsx! {
            ChatToolCalls { calls: vec![ChatToolCallItem {
                additions: Some(0), deletions: Some(0),
                stats: Some(rsx! { em { "0 cache hits" } }),
                result_detail: Some(rsx! { pre { "private-result-body" } }),
                ..call("custom_tool_name")
            }] }
        }
    });
    for expected in [
        "custom_tool_name",
        "+0",
        "-0",
        "0 cache hits",
        "aria-expanded=\"false\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("private-result-body"), "{html}");
    assert!(!html.contains("aria-controls"), "{html}");
    assert!(!html.contains("tool calls"), "{html}");
}
