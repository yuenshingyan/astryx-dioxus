use dioxus::prelude::*;

use astryx_dioxus::{AlertDialogOptions, Button, use_imperative_alert_dialog};

use crate::demo_async::{Settlement, wait_for};

/// The hook's unnamed upstream example, with a local asynchronous deletion stand-in.
#[component]
pub(super) fn UseImperativeAlertDialogExample() -> Element {
    let alert = use_imperative_alert_dialog();
    let show = alert.show;
    let hide = alert.hide;
    let mut is_deleted = use_signal(|| false);
    let mut pending = use_signal(|| None::<Settlement<bool>>);
    use_drop(move || {
        if let Some(settle) = pending.peek().as_ref() {
            settle(false);
        }
    });
    let delete_item = use_callback(move |()| {
        if pending.peek().is_some() {
            return;
        }
        spawn(async move {
            // The application owns deletion. This offline example waits for a
            // local stand-in, and cancels its timer when the owner unmounts.
            let (settle, result) = wait_for(Some((500, true)));
            pending.set(Some(settle));
            if result.await == Some(true) {
                is_deleted.set(true);
                hide.call(());
            }
            pending.set(None);
        });
    });
    rsx! {
        section { id: "use-imperative-alert-dialog-example",
            h3 { "useImperativeAlertDialog — Delete" }
            p { "Deletion is simulated locally; the dialog closes only after it completes." }
            Button {
                id: "imperative-alert-delete", label: "Delete",
                onclick: move |_| {
                    is_deleted.set(false);
                    show.call(AlertDialogOptions::new(
                        "Delete item?", "This action cannot be undone.", "Delete", delete_item,
                    ));
                },
            }
            {alert.element}
            output { id: "imperative-alert-status",
                if pending().is_some() { "Deleting" }
                else if is_deleted() { "Deleted" }
                else { "Ready" }
            }
        }
    }
}
