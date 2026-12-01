use dioxus::prelude::*;

use astryx_dioxus::{
    BottomSheet, BottomSheetHeight, Button, ButtonVariant, CheckboxIndicatorState, CheckboxInput,
    Divider, ItemLabel, List, ListItem, Popover, PopoverTriggerRenderProps, SpacingStep, Switch,
};

#[component]
pub(super) fn PopoverExamples() -> Element {
    rsx! {
        section { id: "popover-examples",
            h2 { "Popover" }
            PopoverShowcase {}
            div { id: "popover-auto-width-example",
                Popover { label: "More settings",
                    trigger: |props: PopoverTriggerRenderProps| rsx! {
                        Button { id: props.anchor_id, label: "More settings", onclick: props.onclick,
                            style: "inline-size:240px;max-inline-size:100%", "aria-haspopup": "dialog",
                            "aria-controls": props.controls, "aria-expanded": props.is_expanded.to_string(),
                        }
                    },
                    content: rsx! { p { "Preferences" } },
                }
            }
            button { id: "popover-preview-outside", r#type: "button", "Outside popover" }
            FlushSurface {}
            RoomierSurface {}
            PopoverBottomSheetAlternative {}
            PopoverConfirmAction {}
            PopoverFilterPanel {}
            PopoverKeyboardShortcuts {}
            PopoverSettingsPanel {}
        }
    }
}

#[component]
fn PopoverShowcase() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        Popover { label: "Settings", width: Some(280.into()), is_open: open(), has_auto_focus: false,
            on_open_change: move |next| open.set(next),
            trigger: |props: PopoverTriggerRenderProps| rsx! {
                Button { id: props.anchor_id, label: "Settings", onclick: props.onclick,
                    "aria-haspopup": "dialog", "aria-controls": props.controls,
                    "aria-expanded": props.is_expanded.to_string(),
                }
            },
            content: rsx! {
                h3 { tabindex: 0, "Settings" }
                Divider {}
                p { "Notifications, dark mode, and sound preferences." }
                Button { label: "Done", onclick: move |_| open.set(false) }
            },
        }
    }
}

#[component]
fn FlushSurface() -> Element {
    rsx! {
        h3 { "Flush surface for a list of rows" }
        Popover { label: "Recent files", padding: SpacingStep::Zero,
            content: rsx! {
                List {
                    ListItem { label: rsx! { a { href: "#popover-examples", "Quarterly report.pdf" } } }
                    ListItem { label: rsx! { a { href: "#popover-examples", "Roadmap.key" } } }
                }
            },
            Button { label: "Recent", variant: ButtonVariant::Secondary }
        }
    }
}

#[component]
fn RoomierSurface() -> Element {
    let mut open = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut saved = use_signal(String::new);
    rsx! {
        h3 { "Roomier surface for a form" }
        Popover { label: "Save search", padding: SpacingStep::Four, is_open: open(),
            on_open_change: move |next| open.set(next),
            content: rsx! {
                form { onsubmit: move |event| {
                        event.prevent_default();
                        saved.set(name());
                        open.set(false);
                    },
                    label { "Search name "
                        input { required: true, value: name(), oninput: move |event| name.set(event.value()) }
                    }
                    button { r#type: "submit", "Save" }
                }
            },
            Button { label: "Save search", variant: ButtonVariant::Secondary }
        }
        p { role: "status", if !saved.read().is_empty() { "Saved search: {saved}" } }
    }
}

#[component]
fn PopoverBottomSheetAlternative() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        h3 { "Popover — Bottom Sheet Alternative" }
        Button { label: "Open project actions", onclick: move |_| open.set(true) }
        BottomSheet { label: "Project actions", is_open: open(), height: BottomSheetHeight::Hug,
            on_open_change: move |next| open.set(next),
            h4 { "Project actions" }
            p { "Use this modal touch surface when the task should move away from its trigger and stay close to the bottom edge." }
            List {
                for (label, description) in [
                    ("Assign owner", "Route follow-up to a teammate."),
                    ("Add label", "Group this item with related work."),
                    ("Set due date", "Pick a reminder for review."),
                ] {
                    ListItem { key: "{label}", description: ItemLabel::from(description),
                        label: rsx! { Button { label, onclick: move |_| open.set(false) } },
                    }
                }
            }
        }
    }
}

#[component]
fn PopoverConfirmAction() -> Element {
    let mut open = use_signal(|| false);
    let mut deleted = use_signal(|| false);
    rsx! {
        h3 { "Popover — Confirm Action" }
        Popover { label: "Confirm deletion", width: Some(300.into()), is_open: open(),
            on_open_change: move |next| open.set(next),
            content: rsx! {
                h4 { "Delete project?" }
                p { "This action cannot be undone." }
                Button { label: "Delete", variant: ButtonVariant::Destructive,
                    onclick: move |_| { deleted.set(true); open.set(false); } }
                Button { label: "Cancel", variant: ButtonVariant::Secondary, "data-autofocus": "true",
                    onclick: move |_| open.set(false) }
            },
            Button { label: "Delete project", variant: ButtonVariant::Destructive }
        }
        p { role: "status", if deleted() { "Demo project deleted." } }
    }
}

const FILTERS: [&str; 4] = ["Active", "Archived", "Drafts", "Shared with me"];
const DEFAULT_FILTERS: [bool; FILTERS.len()] = [true, false, true, false];

#[component]
fn PopoverFilterPanel() -> Element {
    let mut open = use_signal(|| false);
    let mut filters = use_signal(|| DEFAULT_FILTERS);
    let mut applied = use_signal(|| DEFAULT_FILTERS);
    let summary = FILTERS
        .into_iter()
        .zip(applied())
        .filter_map(|(label, is_selected)| is_selected.then_some(label))
        .collect::<Vec<_>>()
        .join(", ");
    rsx! {
        h3 { "Popover — Filter Panel" }
        Popover { label: "Filter", width: Some(240.into()), is_open: open(),
            on_open_change: move |next| open.set(next),
            content: rsx! {
                h4 { "Filter by status" }
                for (index, label) in FILTERS.into_iter().enumerate() {
                    CheckboxInput { key: "{label}", label,
                        value: if filters()[index] { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                        on_change: move |next| filters.write()[index] = next,
                    }
                }
                Button { label: "Apply", onclick: move |_| { applied.set(filters()); open.set(false); } }
                Button { label: "Reset", variant: ButtonVariant::Secondary,
                    onclick: move |_| filters.set(DEFAULT_FILTERS) }
            },
            Button { label: "Filter" }
        }
        p { role: "status", "Applied filters: {summary}" }
    }
}

#[component]
fn PopoverKeyboardShortcuts() -> Element {
    rsx! {
        h3 { "Popover — Keyboard Shortcuts" }
        Popover { label: "Keyboard shortcuts", width: Some(260.into()),
            content: rsx! {
                h4 { "Keyboard shortcuts" }
                Divider {}
                dl {
                    for (keys, action) in [("⌘K", "Command palette"), ("⌘/", "Toggle sidebar"), ("⌘.", "Quick actions")] {
                        div { key: "{keys}",
                            dt { kbd { "{keys}" } }
                            dd { "{action}" }
                        }
                    }
                }
            },
            Button { label: "Shortcuts" }
        }
    }
}

#[component]
fn PopoverSettingsPanel() -> Element {
    let mut notifications = use_signal(|| true);
    let mut dark_mode = use_signal(|| false);
    let mut sounds = use_signal(|| true);
    rsx! {
        h3 { "Popover — Settings Panel" }
        Popover { label: "Settings", width: Some(280.into()),
            content: rsx! {
                h4 { "Settings" }
                Switch { label: "Notifications", description: "Receive push notifications", value: notifications(),
                    on_change: move |next| notifications.set(next) }
                Switch { label: "Dark mode", description: "Use dark color theme", value: dark_mode(),
                    on_change: move |next| dark_mode.set(next) }
                Switch { label: "Sounds", description: "Play sounds for actions", value: sounds(),
                    on_change: move |next| sounds.set(next) }
            },
            Button { label: "Settings" }
        }
    }
}
