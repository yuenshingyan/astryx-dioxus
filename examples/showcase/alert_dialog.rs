use dioxus::prelude::*;

use astryx_dioxus::{AlertDialog, AlertDialogOptions, Button, use_imperative_alert_dialog};

#[path = "use_imperative_alert_dialog.rs"]
mod use_imperative_alert_dialog_example;

use self::use_imperative_alert_dialog_example::UseImperativeAlertDialogExample;

#[component]
pub(super) fn AlertDialogExamples() -> Element {
    let mut open = use_signal(|| false);
    let mut count = use_signal(|| 0);
    rsx! {
        section { id: "alert-dialog-examples",
            h2 { "AlertDialog" }
            Button { id: "alert-preview-trigger", label: "Review deletion", onclick: move |_| open.set(true) }
            AlertDialog { is_open: open(), on_open_change: move |next| open.set(next),
                title: "Delete item?",
                description: "This action cannot be undone. The item and all its data will be permanently removed.",
                action_label: "Delete", on_action: move |_| count += 1,
            }
            output { id: "alert-preview-action", "Requests: {count}" }
            LoadingAlert {}
            DeleteAlert {}
            UseImperativeAlertDialogExample {}
        }
    }
}

#[component]
fn LoadingAlert() -> Element {
    let mut pending = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *pending.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id: "alert-loading-example",
            h3 { "AlertDialog — Loading" }
            AlertDialog {
                is_open: true, is_inline: true, on_open_change: |_| {},
                title: "Revoke access?",
                description: "This user will immediately lose access to all shared resources.",
                action_label: "Revoke",
                is_action_loading: pending().is_some(),
                on_action: move |_| async move {
                    if pending.peek().is_some() { return; }
                    let eval = document::eval(
                        "let timer; try { await Promise.race([new Promise(resolve => timer = setTimeout(resolve, 2000)), dioxus.recv()]); } finally { clearTimeout(timer); } return true;"
                    );
                    pending.set(Some(eval));
                    let _ = eval.await;
                    pending.set(None);
                },
            }
        }
    }
}

#[component]
fn DeleteAlert() -> Element {
    let alert = use_imperative_alert_dialog();
    let show = alert.show;
    let hide = alert.hide;
    let confirm = use_callback(move |()| hide.call(()));
    let title = "Delete item?";
    let description =
        "This action cannot be undone. The item and all its data will be permanently removed.";
    let action_label = "Delete";
    rsx! {
        div { id: "alert-delete-example",
            h3 { "AlertDialog — Delete" }
            AlertDialog {
                is_open: true, is_inline: true, on_open_change: |_| {},
                title, description, action_label,
                on_action: move |_| show.call(AlertDialogOptions::new(title, description, action_label, confirm)),
            }
            {alert.element}
        }
    }
}
