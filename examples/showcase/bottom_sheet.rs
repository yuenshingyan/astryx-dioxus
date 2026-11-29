use dioxus::prelude::*;

use astryx_dioxus::{
    BottomSheet, BottomSheetHeight, BottomSheetSnapPoint, Button, ButtonVariant,
    CheckboxIndicatorState, CheckboxList, CheckboxListItem, DialogPurpose, Divider, Heading,
    HeadingLevel, TextArea,
};

#[component]
pub(super) fn BottomSheetExamples() -> Element {
    let mut is_open = use_signal(|| false);
    let mut filters = use_signal(|| [false; 3]);
    rsx! {
        section { id: "bottom-sheet-examples",
            h2 { "Bottom Sheet" }
            Button { id: "bottom-sheet-trigger", label: "Open sheet", onclick: move |_| is_open.set(true) }
            BottomSheet { label: "Filters", is_open: is_open(), on_open_change: move |next| is_open.set(next),
                Heading { level: HeadingLevel::Three, "Filters" }
                Divider {}
                CheckboxList { label: "Filters", is_label_hidden: true,
                    for (index, label) in ["In stock", "On sale", "Free shipping"].into_iter().enumerate() {
                        CheckboxListItem { key: "{label}", label,
                            is_checked: if filters.read()[index] { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                            on_check: move |next| filters.write()[index] = next,
                        }
                    }
                }
                Button { label: "Apply", onclick: move |_| is_open.set(false) }
            }
            SheetHeights {}
            ListSheet { label: "Nearby places", trigger: "Open tall list" }
            ListSheet { label: "Half and full height", trigger: "Open half-height demo", stops: vec![0.5.into()] }
            ListSheet { label: "Directions to the Ferry Building", trigger: "Show directions", stops: vec!["96px".into(), "50%".into()] }
            HugExamples {}
            CommentSheet {}
            ProfileSheet {}
            LivePageSheet {}
            ReviewFlow {}
            NotificationFlow {}
            OrderStack {}
            NestedDetail {}
        }
    }
}

#[component]
fn SheetHeights() -> Element {
    let mut selected = use_signal(|| None::<BottomSheetHeight>);
    rsx! {
        div {
            Button { label: "Open hug", onclick: move |_| selected.set(Some(BottomSheetHeight::Hug)) }
            Button { label: "Open capped", onclick: move |_| selected.set(Some(BottomSheetHeight::Capped)) }
            Button { label: "Open tall", onclick: move |_| selected.set(Some(BottomSheetHeight::Tall)) }
        }
        BottomSheet { label: "Height variants", height: selected().unwrap_or_default(), is_open: selected().is_some(),
            on_open_change: move |_| selected.set(None),
            h3 { "Height variants" }
            p { "Hug fits this message. Capped and tall reserve space even for short content." }
            Button { label: "Close", onclick: move |_| selected.set(None) }
        }
    }
}

#[component]
fn ListSheet(
    label: String,
    trigger: String,
    #[props(default)] stops: Vec<BottomSheetSnapPoint>,
) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        Button { label: trigger, onclick: move |_| is_open.set(true) }
        BottomSheet { label: label.clone(), height: BottomSheetHeight::Tall, snap_points: stops,
            is_open: is_open(), on_open_change: move |next| is_open.set(next),
            h3 { "{label}" }
            Button { label: "Done", onclick: move |_| is_open.set(false) }
            ol {
                for index in 1..=32 {
                    li { key: "{index}", p { "Stop {index} · Explore the waterfront" } }
                }
            }
        }
    }
}

#[component]
fn HugExamples() -> Element {
    let mut is_share_open = use_signal(|| false);
    let mut is_notes_open = use_signal(|| false);
    let mut shared_via = use_signal(|| "");
    rsx! {
        Button { label: "Share", onclick: move |_| is_share_open.set(true) }
        Button { label: "Read release notes", onclick: move |_| is_notes_open.set(true) }
        output { "{shared_via}" }
        BottomSheet { label: "Share", height: BottomSheetHeight::Hug, is_open: is_share_open(),
            on_open_change: move |next| is_share_open.set(next),
            h3 { "Share this page" }
            Button { label: "Copy link", onclick: move |_| { shared_via.set("Copy link selected"); is_share_open.set(false); } }
            Button { label: "Share by email", onclick: move |_| { shared_via.set("Email selected"); is_share_open.set(false); } }
            Button { label: "Cancel", onclick: move |_| is_share_open.set(false) }
        }
        BottomSheet { label: "Release notes", height: BottomSheetHeight::Hug, is_open: is_notes_open(),
            on_open_change: move |next| is_notes_open.set(next),
            h3 { "Release notes" }
            for release in (1..=20).rev() {
                h4 { "Release {release}" }
                p { "Smaller improvements to the way you browse, search, and organize your saved places." }
            }
            Button { label: "Done", onclick: move |_| is_notes_open.set(false) }
        }
    }
}

#[component]
fn CommentSheet() -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(String::new);
    rsx! {
        Button { label: "Write a comment", onclick: move |_| is_open.set(true) }
        BottomSheet { label: "Write a comment", height: BottomSheetHeight::Tall, purpose: DialogPurpose::Form,
            is_open: is_open(), on_open_change: move |next| is_open.set(next),
            form { onsubmit: move |event| {
                    event.prevent_default();
                    draft.set(String::new());
                    is_open.set(false);
                },
                h3 { "Join the conversation" }
                p { "This form stays open when you tap outside it. Close it explicitly or press Escape." }
                ol {
                    for index in 1..=20 {
                        li { key: "{index}", p { "Comment {index}: Thanks for sharing your neighborhood recommendations!" } }
                    }
                }
                TextArea { label: "Comment", value: draft(), on_change: move |value| draft.set(value) }
                Button { label: "Cancel", onclick: move |_| is_open.set(false) }
                button { r#type: "submit", "Post" }
            }
        }
    }
}

#[component]
fn ProfileField(label: String) -> Element {
    let mut value = use_signal(String::new);
    rsx! { TextArea { label, value: value(), rows: 2, on_change: move |next| value.set(next) } }
}

#[component]
fn ProfileSheet() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        Button { label: "Edit profile", onclick: move |_| is_open.set(true) }
        BottomSheet { label: "Edit profile", height: BottomSheetHeight::Tall, purpose: DialogPurpose::Form,
            is_open: is_open(), on_open_change: move |next| is_open.set(next),
            h3 { "Edit profile" }
            p { "On a phone, focus the last field to see it stay above the keyboard." }
            for label in ["Name", "Email", "Company", "Role", "Bio", "Notes"] {
                ProfileField { key: "{label}", label }
            }
            Button { label: "Save profile", onclick: move |_| is_open.set(false) }
        }
    }
}

#[component]
fn LivePageSheet() -> Element {
    let mut is_open = use_signal(|| false);
    let mut count = use_signal(|| 0);
    rsx! {
        Button { label: "Interact with page", onclick: move |_| count += 1 }
        output { "Page interactions: {count}" }
        Button { label: "Show place details", onclick: move |_| is_open.set(true) }
        BottomSheet { label: "Place details", height: BottomSheetHeight::Hug, has_scrim: false,
            is_open: is_open(), on_open_change: move |next| is_open.set(next),
            h3 { "Ferry Building" }
            p { "The page remains interactive while this sheet is open." }
            Button { label: "Close details", onclick: move |_| is_open.set(false) }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewStep {
    Review,
    Confirm,
}

#[component]
fn ReviewFlow() -> Element {
    let mut step = use_signal(|| None);
    let mut is_saved = use_signal(|| false);
    rsx! {
        Button { label: "Review notification settings", onclick: move |_| { is_saved.set(false); step.set(Some(ReviewStep::Review)); } }
        output { if is_saved() { "Settings saved" } }
        BottomSheet { label: "Review notification settings", height: BottomSheetHeight::Hug, purpose: DialogPurpose::Form,
            is_open: step() == Some(ReviewStep::Review), on_open_change: move |_| {
                if step() == Some(ReviewStep::Review) { step.set(None); }
            },
            h3 { "Review settings" }
            p { "Daily summaries will be sent by email." }
            Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| step.set(None) }
            Button { label: "Continue", onclick: move |_| step.set(Some(ReviewStep::Confirm)) }
        }
        BottomSheet { label: "Confirm settings", height: BottomSheetHeight::Hug,
            is_open: step() == Some(ReviewStep::Confirm), on_open_change: move |_| {
                if step() == Some(ReviewStep::Confirm) { step.set(None); }
            },
            h3 { tabindex: -1, "data-autofocus": "true", "Confirm settings" }
            p { "Your notification settings are ready to save." }
            Button { label: "Back", variant: ButtonVariant::Secondary, onclick: move |_| step.set(Some(ReviewStep::Review)) }
            Button { label: "Save", onclick: move |_| { is_saved.set(true); step.set(None); } }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NotificationStep {
    Setup,
    Frequency,
    Channels,
}

#[component]
fn NotificationFlow() -> Element {
    let mut step = use_signal(|| None);
    let mut frequency = use_signal(|| "Daily".to_owned());
    let mut email = use_signal(|| true);
    let mut push = use_signal(|| false);
    let mut is_saved = use_signal(|| false);
    rsx! {
        Button { label: "Set up notifications", onclick: move |_| { is_saved.set(false); step.set(Some(NotificationStep::Setup)); } }
        output { if is_saved() { "{frequency} notifications saved" } }
        BottomSheet { label: "Set up notifications", height: BottomSheetHeight::Hug,
            is_open: step() == Some(NotificationStep::Setup), on_open_change: move |_| {
                if step() == Some(NotificationStep::Setup) { step.set(None); }
            },
            h3 { "Set up notifications" }
            p { "Choose when and where you'd like to hear from us." }
            Button { label: "Cancel", onclick: move |_| step.set(None) }
            Button { label: "Continue", onclick: move |_| step.set(Some(NotificationStep::Frequency)) }
        }
        BottomSheet { label: "Notification frequency", height: BottomSheetHeight::Capped,
            is_open: step() == Some(NotificationStep::Frequency), on_open_change: move |_| {
                if step() == Some(NotificationStep::Frequency) { step.set(None); }
            },
            h3 { "Notification frequency" }
            label { "How often? " select { value: frequency(), onchange: move |event| frequency.set(event.value()),
                option { "Immediately" }
                option { "Daily" }
                option { "Weekly" }
            } }
            Button { label: "Back", onclick: move |_| step.set(Some(NotificationStep::Setup)) }
            Button { label: "Continue", onclick: move |_| step.set(Some(NotificationStep::Channels)) }
        }
        BottomSheet { label: "Notification channels", height: BottomSheetHeight::Tall,
            is_open: step() == Some(NotificationStep::Channels), on_open_change: move |_| {
                if step() == Some(NotificationStep::Channels) { step.set(None); }
            },
            h3 { "Notification channels" }
            label { input { r#type: "checkbox", checked: email(), onchange: move |event| email.set(event.checked()) } "Email" }
            label { input { r#type: "checkbox", checked: push(), onchange: move |event| push.set(event.checked()) } "Push notifications" }
            Button { label: "Back", onclick: move |_| step.set(Some(NotificationStep::Frequency)) }
            Button { label: "Finish", onclick: move |_| { is_saved.set(true); step.set(None); } }
        }
    }
}

#[component]
fn OrderStack() -> Element {
    let mut is_list_open = use_signal(|| false);
    let mut is_order_open = use_signal(|| false);
    let mut is_edit_open = use_signal(|| false);
    let mut notes = use_signal(String::new);
    rsx! {
        Button { label: "Open orders", onclick: move |_| is_list_open.set(true) }
        Button { label: "Deep link to order edit", onclick: move |_| {
            is_list_open.set(true); is_order_open.set(true); is_edit_open.set(true);
        } }
        BottomSheet { label: "Orders", height: BottomSheetHeight::Tall, is_open: is_list_open(),
            on_open_change: move |next| is_list_open.set(next),
            h3 { "Orders" }
            Button { label: "Order 1042", onclick: move |_| is_order_open.set(true) }
        }
        BottomSheet { label: "Order 1042", is_open: is_order_open(), on_open_change: move |next| is_order_open.set(next),
            h3 { "Order 1042" }
            p { "Ready for pickup" }
            Button { label: "Edit order", onclick: move |_| is_edit_open.set(true) }
            Button { label: "Back to orders", onclick: move |_| is_order_open.set(false) }
        }
        BottomSheet { label: "Edit order", height: BottomSheetHeight::Hug, purpose: DialogPurpose::Form,
            is_open: is_edit_open(), on_open_change: move |next| is_edit_open.set(next),
            TextArea { label: "Pickup instructions", value: notes(), on_change: move |value| notes.set(value) }
            Button { label: "Back to order", onclick: move |_| is_edit_open.set(false) }
            Button { label: "Save and close all", onclick: move |_| {
                is_edit_open.set(false); is_order_open.set(false); is_list_open.set(false);
            } }
        }
    }
}

#[component]
fn NestedDetail() -> Element {
    let mut is_list_open = use_signal(|| false);
    let mut is_detail_open = use_signal(|| false);
    rsx! {
        Button { label: "Open saved places", onclick: move |_| is_list_open.set(true) }
        BottomSheet { label: "Saved places", is_open: is_list_open(), on_open_change: move |next| is_list_open.set(next),
            h3 { "Saved places" }
            Button { label: "Ferry Building details", onclick: move |_| is_detail_open.set(true) }
            BottomSheet { label: "Ferry Building details", height: BottomSheetHeight::Hug,
                is_open: is_detail_open(), on_open_change: move |next| is_detail_open.set(next),
                p { "This detail sheet is part of the list. Close the host to hide both without clearing the detail's state." }
                Button { label: "Close list", onclick: move |_| is_list_open.set(false) }
                Button { label: "Back to list", onclick: move |_| is_detail_open.set(false) }
            }
        }
    }
}
