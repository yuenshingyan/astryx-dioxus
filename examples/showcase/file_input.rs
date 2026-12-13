use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Poll, Waker};

use dioxus::html::FileData;
use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, FieldStatusPlacement, FileInput, FileInputProps, InputStatusType,
};

#[component]
pub(super) fn FileInputExamples() -> Element {
    let mut count = use_signal(|| 0);
    let mut is_loading = use_signal(|| false);
    rsx! {
        section { id: "file-input-examples",
            h2 { "File Input" }
            FileInputBasic {}
            FileInputShowcase {}
            FileInputClosure {}
            form { enctype: "multipart/form-data",
                FileInput { label: "Upload file", width: Some(350.into()), html_name: "attachment",
                    description: "Choose a local file. This demo does not upload it.",
                    accept: ".txt", is_required: true, is_loading: is_loading(),
                    on_change: move |files: Vec<FileData>| count.set(files.len()),
                }
                output { id: "file-input-count", "{count()} selected" }
                button { id: "file-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
                FileInput { label: "Attachments", html_name: "attachments", is_multiple: true,
                    description: "Use the project’s current documents.", status_variant: FieldStatusPlacement::Detached,
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("The previous attachments are out of date.".into()), message_id: Some("attachment-status".into()) },
                }
                FileInput { label: "Unavailable upload", html_name: "unavailable", is_disabled: true,
                    disabled_message: "Uploads are unavailable in this example." }
            }
        }
    }
}

// The application controls completion, so the browser suite can inspect a real
// pending future without a timer or an upload service.
#[component]
fn FileInputClosure() -> Element {
    let mut value = use_signal(Vec::<FileData>::new);
    let mut actions = use_signal(|| 0);
    let mut completed = use_signal(|| 0);
    let mut action_files = use_signal(String::new);
    let gate = use_hook(|| Rc::new(RefCell::new((false, None::<Waker>))));
    let action_gate = gate.clone();
    let action = Callback::new(
        move |files: Vec<FileData>| -> Pin<Box<dyn Future<Output = ()>>> {
            actions += 1;
            action_files.set(
                files
                    .iter()
                    .map(FileData::name)
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            action_gate.borrow_mut().0 = false;
            let gate = action_gate.clone();
            Box::pin(async move {
                poll_fn(move |ctx| {
                    let mut state = gate.borrow_mut();
                    if state.0 {
                        Poll::Ready(())
                    } else {
                        state.1 = Some(ctx.waker().clone());
                        Poll::Pending
                    }
                })
                .await;
                completed += 1;
            })
        },
    );
    rsx! {
        section { id: "file-input-closure",
            h3 { "Caller-owned asynchronous selection" }
            FileInput { label: "Upload evidence", is_label_hidden: true,
                description: "At most two files, four bytes each.",
                label_tooltip: "Select local evidence; no network upload is performed.",
                placeholder: "Choose evidence",
                selection: FileInputProps::multiple_selection(value(), Callback::new(move |next| value.set(next))),
                accept: "application/x-astryx-evidence,image/*,.proof", max_size: Some(4), max_files: Some(2),
                change_action: action,
            }
            output { id: "file-input-closure-value", {value().iter().map(FileData::name).collect::<Vec<_>>().join(", ")} }
            output { id: "file-input-closure-actions", "{actions}" }
            output { id: "file-input-closure-completed", "{completed}" }
            output { id: "file-input-closure-action-files", "{action_files}" }
            button { id: "file-input-closure-complete", r#type: "button", onclick: move |_| {
                let waker = {
                    let mut state = gate.borrow_mut();
                    state.0 = true;
                    state.1.take()
                };
                if let Some(waker) = waker { waker.wake(); }
            }, "Complete caller operation" }
        }
    }
}

#[component]
fn FileInputBasic() -> Element {
    let mut value = use_signal(|| None::<FileData>);
    rsx! {
        section { id: "file-input-basic",
            h3 { "FileInput — Basic" }
            FileInput { label: "Resume", width: Some(350.into()),
                selection: FileInputProps::single_selection(value(), Callback::new(move |next| value.set(next))),
                accept: ".pdf,.docx", description: "PDF or Word document, up to 5 MB", max_size: Some(5 * 1024 * 1024),
            }
        }
    }
}

#[component]
fn FileInputShowcase() -> Element {
    let mut value = use_signal(|| None::<FileData>);
    rsx! {
        section { id: "file-input-showcase",
            h3 { "FileInput" }
            FileInput { label: "Upload file", width: Some(350.into()),
                selection: FileInputProps::single_selection(value(), Callback::new(move |next| value.set(next))),
                placeholder: "Drag files here or click to browse",
            }
        }
    }
}
