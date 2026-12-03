use dioxus::prelude::*;

use astryx_dioxus::{
    ChatToolCallItem, ChatToolCallStatus, ChatToolCalls, CodeBlockProps, CodeBlockWithLanguage,
    SizeValue, SpacingStep, VStack,
};

const DATE_FORMATTER: &str = "src/utils/formatDate.ts";
const EDIT_DIFF: &str = "--- a/src/utils/formatDate.ts
+++ b/src/utils/formatDate.ts
@@ -8,7 +8,11 @@
-export function formatDate(date: Date): string {
-  return date.toLocaleDateString();
-}
+export function formatDate(
+  date: Date,
+  locale = 'en-US',
+  options?: Intl.DateTimeFormatOptions,
+): string {
+  return new Intl.DateTimeFormat(locale, options).format(date);
+}";
const TEST_OUTPUT: &str = "$ yarn test
 PASS  src/utils/formatDate.test.ts
 PASS  src/components/DatePicker.test.tsx

Test Suites: 2 passed, 2 total
Tests:       14 passed, 14 total
Time:        1.8s";

fn call(key: &str, name: &str, target: &str, duration: Option<&str>) -> ChatToolCallItem {
    ChatToolCallItem {
        key: key.into(),
        name: name.into(),
        target: Some(target.into()),
        duration: duration.map(str::to_owned),
        ..Default::default()
    }
}

#[component]
fn Expandable() -> Element {
    rsx! {
        ChatToolCalls { default_is_expanded: true, calls: vec![
            ChatToolCallItem {
                node: Some("cli:remote-server".into()), additions: Some(6), deletions: Some(3),
                result_detail: Some(rsx! {
                    CodeBlockWithLanguage { language: "typescript",
                        block: CodeBlockProps::builder().code(EDIT_DIFF).is_diff(true)
                            .max_height(SizeValue::from("50vh")).build(),
                    }
                }),
                ..call("edit", "edit", DATE_FORMATTER, Some("85ms"))
            },
            ChatToolCallItem {
                node: Some("cli:remote-server".into()),
                result_detail: Some(rsx! {
                    CodeBlockWithLanguage { language: "bash",
                        block: CodeBlockProps::builder().code(TEST_OUTPUT)
                            .max_height(SizeValue::from("50vh")).build(),
                    }
                }),
                ..call("test", "bash", "yarn test", Some("1.8s"))
            },
            call("search", "web_search", "Intl.DateTimeFormat locale options", Some("1.2s")),
        ] }
    }
}

#[component]
fn Showcase() -> Element {
    rsx! {
        ChatToolCalls { default_is_expanded: true, calls: vec![
            call("diff", "bash", "git diff --stat", Some("340ms")),
            call("read", "read", DATE_FORMATTER, Some("45ms")),
            ChatToolCallItem { additions: Some(12), deletions: Some(3),
                ..call("edit", "edit", DATE_FORMATTER, Some("120ms")) },
        ] }
    }
}

#[component]
fn Statuses() -> Element {
    rsx! {
        ChatToolCalls { default_is_expanded: true, calls: vec![
            ChatToolCallItem { status: ChatToolCallStatus::Pending,
                ..call("pending", "bash", "yarn build", None) },
            ChatToolCallItem { status: ChatToolCallStatus::Running,
                ..call("running", "bash", "yarn test", None) },
            ChatToolCallItem { status: ChatToolCallStatus::Complete, additions: Some(8), deletions: Some(2),
                ..call("complete", "edit", "src/App.tsx", Some("120ms")) },
            ChatToolCallItem { status: ChatToolCallStatus::Error, error_message: Some("3 lint errors found".into()),
                ..call("error", "bash", "yarn lint", Some("0.8s")) },
        ] }
    }
}

#[component]
fn Simple() -> Element {
    rsx! {
        VStack { gap: SpacingStep::Four,
            ChatToolCalls { calls: vec![call("status", "bash", "git status", Some("1.2s"))] }
            ChatToolCalls { default_is_expanded: true, calls: vec![
                call("read", "read", "src/components/DataGrid.tsx", Some("30ms")),
                ChatToolCallItem { additions: Some(24), deletions: Some(8),
                    ..call("edit-grid", "edit", "src/components/DataGrid.tsx", Some("85ms")) },
                ChatToolCallItem { additions: Some(45),
                    ..call("edit-tests", "edit", "src/components/DataGrid.test.tsx", Some("60ms")) },
            ] }
        }
    }
}

#[component]
pub(super) fn ChatToolCallsExamples() -> Element {
    let read = ChatToolCallItem {
        key: "read".into(),
        name: "read".into(),
        target: Some("src/utils/formatDate.ts".into()),
        duration: Some("0.2s".into()),
        result_detail: Some(rsx! { pre { "Date formatter source" } }),
        ..Default::default()
    };
    let edit = ChatToolCallItem {
        key: "edit".into(),
        name: "edit".into(),
        target: Some("src/utils/formatDate.ts".into()),
        status: ChatToolCallStatus::Running,
        additions: Some(0),
        ..Default::default()
    };
    let mut has_streamed = use_signal(|| false);
    let mut is_stream_expanded = use_signal(|| false);
    let mut controlled_request = use_signal(|| None::<bool>);
    let mut uncontrolled_request = use_signal(|| None::<bool>);
    let mut stream_calls = vec![read.clone()];
    if has_streamed() {
        stream_calls.push(edit.clone());
    }
    rsx! {
        section { id: "chat-tool-calls-examples",
            h2 { "ChatToolCalls" }
            Showcase {}
            h3 { "ChatToolCalls — Expandable" }
            div { id: "expandable-tool-calls", Expandable {} }
            h3 { "ChatToolCalls — Statuses" }
            Statuses {}
            h3 { "ChatToolCalls — Simple" }
            Simple {}
            h3 { "Collapsed preview and inline result" }
            div { id: "single-tool-call",
                ChatToolCalls {
                    calls: stream_calls,
                    label: "Streamed calls",
                    default_is_expanded: true,
                    is_expanded: is_stream_expanded(),
                    on_expanded_change: move |is_expanded| is_stream_expanded.set(is_expanded),
                }
            }
            button {
                id: "append-tool-call", r#type: "button", disabled: has_streamed(),
                onclick: move |_| has_streamed.set(true),
                "Append tool call"
            }
            div { id: "controlled-tool-calls",
                ChatToolCalls {
                    calls: vec![read.clone(), edit.clone()],
                    is_expanded: false,
                    default_is_expanded: true,
                    on_expanded_change: move |next| controlled_request.set(Some(next)),
                }
                output { id: "controlled-tool-calls-request", "{controlled_request():?}" }
            }
            div { id: "grouped-tool-calls",
                ChatToolCalls {
                    calls: vec![read, edit],
                    on_expanded_change: move |next| uncontrolled_request.set(Some(next)),
                }
                output { id: "uncontrolled-tool-calls-request", "{uncontrolled_request():?}" }
            }
        }
    }
}
