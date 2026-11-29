use dioxus::prelude::*;

use astryx_dioxus::{AlertDialog, AlertDialogOptions, Button, use_imperative_alert_dialog};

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
        }
    }
}

#[component]
fn LoadingAlert() -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_loading = use_signal(|| false);
    rsx! {
        h3 { "AlertDialog — Loading" }
        Button { label: "Review access revocation", onclick: move |_| is_open.set(true) }
        AlertDialog {
            is_open: is_open(),
            on_open_change: move |next| { if !is_loading() { is_open.set(next); } },
            title: "Revoke access?",
            description: "This user will immediately lose access to all shared resources.",
            action_label: "Revoke",
            is_action_loading: is_loading(),
            on_action: move |_| async move {
                if is_loading() { return; }
                is_loading.set(true);
                let result = document::eval(
                    "let timer; try { await Promise.race([new Promise(resolve => timer = setTimeout(resolve, 2000)), dioxus.recv()]); } finally { clearTimeout(timer); } return true;"
                ).await;
                is_loading.set(false);
                if result.is_ok() { is_open.set(false); }
            },
        }
    }
}

#[component]
fn DeleteAlert() -> Element {
    let alert = use_imperative_alert_dialog();
    let show = alert.show;
    let hide = alert.hide;
    let mut is_deleted = use_signal(|| false);
    let confirm = use_callback(move |()| {
        is_deleted.set(true);
        hide.call(());
    });
    rsx! {
        h3 { "AlertDialog — Delete" }
        Button { label: "Delete item", onclick: move |_| {
            is_deleted.set(false);
            show.call(AlertDialogOptions::new(
                "Delete item?",
                "This action cannot be undone. The item and all its data will be permanently removed.",
                "Delete",
                confirm,
            ));
        } }
        {alert.element}
        output { if is_deleted() { "Item deleted" } }
    }
}
