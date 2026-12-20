use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    ChatLayout, ChatLayoutScrollAction, ChatLayoutScrollRef, ChatMessage, ChatMessageList,
    ChatMessageListAlign, ChatMessageSender, STYLES,
};

fn main() {
    dioxus::launch(App);
}

type HistoryFuture = Pin<Box<dyn Future<Output = ()>>>;

#[derive(Clone, Copy, PartialEq)]
enum Surface {
    Standalone,
    Layout,
    Ancestor,
    Document,
}

impl Surface {
    fn scroll_ref(self) -> Option<ChatLayoutScrollRef> {
        match self {
            Self::Standalone | Self::Layout => None,
            Self::Ancestor => Some(ChatLayoutScrollRef::ElementId("acceptance-host".into())),
            Self::Document => Some(ChatLayoutScrollRef::Document),
        }
    }
}

// The fixture, not the library, chooses operation lifetime. Each operation lives
// in App's callback scope; the sentinel only awaits its completion notification.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum OperationPhase {
    #[default]
    Waiting,
    Released,
    Finished,
}

#[derive(Default)]
struct Operation {
    phase: OperationPhase,
    release_waker: Option<Waker>,
    completion_waker: Option<Waker>,
}

struct Released(Rc<RefCell<Operation>>);

impl Future for Released {
    type Output = ();

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<()> {
        let mut operation = self.0.borrow_mut();
        if operation.phase != OperationPhase::Waiting {
            Poll::Ready(())
        } else {
            operation.release_waker = Some(ctx.waker().clone());
            Poll::Pending
        }
    }
}

struct Finished(Rc<RefCell<Operation>>);

impl Future for Finished {
    type Output = ();

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<()> {
        let mut operation = self.0.borrow_mut();
        if operation.phase == OperationPhase::Finished {
            Poll::Ready(())
        } else {
            operation.completion_waker = Some(ctx.waker().clone());
            Poll::Pending
        }
    }
}

#[component]
fn Transcript(
    action: Option<Callback<(), HistoryFuture>>,
    is_streaming: bool,
    token: usize,
) -> Element {
    let text = match token {
        0 => "Ready",
        1 => "A",
        2 => "A streamed",
        3 => "A streamed answer",
        _ => "A streamed answer complete.",
    };
    rsx! {
        ChatMessageList {
            id: "acceptance-log",
            "aria-label": "Acceptance transcript",
            align: ChatMessageListAlign::Top,
            scroll_to_top_action: action,
            history_loading_label: "Acceptance history loading",
            is_streaming,
            ChatMessage { id: "acceptance-message", sender: ChatMessageSender::Assistant,
                "{text}"
            }
        }
    }
}

#[component]
fn App() -> Element {
    let mut surface = use_signal(|| Surface::Standalone);
    let mut has_callback = use_signal(|| true);
    let mut is_mounted = use_signal(|| true);
    let mut token = use_signal(|| 0_usize);
    let mut starts = use_signal(|| 0_usize);
    let mut completions = use_signal(|| 0_usize);
    let mut barriers = use_signal(|| 0_usize);
    let operations = use_hook(|| Rc::new(RefCell::new(Vec::<Rc<RefCell<Operation>>>::new())));
    let action_operations = operations.clone();
    let action = use_callback(move |()| -> HistoryFuture {
        starts += 1;
        let operation = Rc::new(RefCell::new(Operation::default()));
        action_operations.borrow_mut().push(operation.clone());
        let parent_operation = operation.clone();
        // Callback runs in its App origin scope, so this work survives removal
        // of Transcript/ChatHistorySentinel. No application cancellation policy
        // is inferred from the sentinel's own scoped waiter being dropped.
        spawn(async move {
            Released(parent_operation.clone()).await;
            completions += 1;
            let waker = {
                let mut operation = parent_operation.borrow_mut();
                operation.phase = OperationPhase::Finished;
                operation.completion_waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        Box::pin(Finished(operation))
    });
    let history_action = has_callback().then_some(action);
    let is_streaming = (1..=3).contains(&token());
    rsx! {
        document::Style { {STYLES} }
        main {
            h1 { "ChatMessageList executable acceptance" }
            p { "Synthetic controls; real Dioxus history observer and streaming log. No network or timers." }
            select { id: "acceptance-surface", "aria-label": "Synthetic scroll surface",
                onchange: move |event| surface.set(match event.value().as_str() {
                    "root" => Surface::Layout,
                    "ancestor" => Surface::Ancestor,
                    "document" => Surface::Document,
                    _ => Surface::Standalone,
                }),
                option { value: "standalone", "Standalone viewport" }
                option { value: "root", "ChatLayout root" }
                option { value: "ancestor", "Ancestor root" }
                option { value: "document", "Document root" }
            }
            button { id: "acceptance-callback", onclick: move |_| has_callback.toggle(),
                "Synthetic toggle history callback"
            }
            button { id: "acceptance-mount", onclick: move |_| is_mounted.toggle(),
                "Synthetic toggle transcript mount"
            }
            button { id: "acceptance-release", onclick: move |_| {
                // Wake outside the RefCell borrow; executor scheduling is not
                // part of the operation's public contract.
                let wakers = operations.borrow().iter().filter_map(|operation| {
                    let mut operation = operation.borrow_mut();
                    if operation.phase == OperationPhase::Waiting {
                        operation.phase = OperationPhase::Released;
                        operation.release_waker.take()
                    } else {
                        None
                    }
                }).collect::<Vec<_>>();
                for waker in wakers {
                    waker.wake();
                }
            }, "Synthetic finish caller operations" }
            button { id: "acceptance-token", onclick: move |_| {
                if token() < 4 {
                    token += 1;
                }
            }, "Synthetic next token" }
            button { id: "acceptance-barrier", onclick: move |_| barriers += 1,
                "Synthetic dispatch acknowledgment"
            }
            button { id: "acceptance-focus", "Unrelated focus control" }
            output { id: "acceptance-starts", "{starts}" }
            output { id: "acceptance-completions", "{completions}" }
            output { id: "acceptance-barriers", "{barriers}" }
            div { id: "acceptance-host", style: "height:360px;overflow:auto;display:flex;flex-direction:column;",
                if surface() == Surface::Standalone {
                    if is_mounted() {
                        Transcript { action: history_action, is_streaming, token: token() }
                    }
                } else {
                    ChatLayout {
                        id: "acceptance-layout",
                        style: "min-height:240px;",
                        scroll_ref: surface().scroll_ref(),
                        scroll_button: ChatLayoutScrollAction::Hidden,
                        composer: rsx! { span { "Caller composer" } },
                        if is_mounted() {
                            Transcript { action: history_action, is_streaming, token: token() }
                        }
                    }
                }
            }
        }
    }
}
