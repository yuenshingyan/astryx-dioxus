use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, HStack, Link, SizeValue, SpacingStep, Switch,
    TextInput, Toast, ToastCollisionBehavior, ToastDismissFn, ToastOptions, ToastType,
    ToastViewport, VStack, use_toast,
};

#[path = "use_toast.rs"]
mod use_toast_examples;

use self::use_toast_examples::SharedToastLayout;

#[component]
pub(super) fn ToastExamples() -> Element {
    rsx! {
        ToastViewport {
            VStack { id: "toast-patterns", gap: SpacingStep::Three,
                ToastShowcase {}
                ToastAction {}
                ToastDeduplication {}
                ToastDismiss {}
                ToastStacking {}
                ToastTypes {}
                UseToastHookUsage {}
                SharedToastLayout {}
            }
        }
    }
}

#[component]
fn ToastShowcase() -> Element {
    let show = use_toast();
    let mut is_preview_visible = use_signal(|| true);
    let mut is_timed_error_visible = use_signal(|| false);
    rsx! {
        section { id: "toast-examples",
            h2 { "Toast" }
            if is_preview_visible() {
                Toast {
                    body: rsx! { "Document saved successfully" },
                    is_auto_hide: false,
                    on_dismiss: move |_| is_preview_visible.set(false),
                    end_content: rsx! {
                        Button { label: "Show toast", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                            onclick: move |_| {
                                if let Some(show) = &show {
                                    show(ToastOptions::new(rsx! { "Document saved successfully" }));
                                }
                            },
                        }
                    },
                }
            }
            p { "An explicit duration override can also show the sample error ‘Could not save document’ briefly." }
            Button { id: "toast-timed-trigger", label: "Show timed error toast",
                onclick: move |_| is_timed_error_visible.set(true),
            }
            if is_timed_error_visible() {
                Toast { r#type: ToastType::Error, is_auto_hide: true, auto_hide_duration: 1500,
                    body: rsx! { "Could not save document" }, on_dismiss: move |_| is_timed_error_visible.set(false),
                }
            }
        }
    }
}

#[component]
fn ToastAction() -> Element {
    let show = use_toast();
    let mut is_delete_visible = use_signal(|| true);
    let mut is_report_visible = use_signal(|| true);
    rsx! {
        h3 { "Toast — Action" }
        if is_delete_visible() {
            Toast { body: rsx! { "Item deleted" }, is_auto_hide: false,
                on_dismiss: move |_| is_delete_visible.set(false),
                end_content: rsx! {
                    Button { label: "Undo", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| {
                            is_delete_visible.set(false);
                            if let Some(show) = &show {
                                show(ToastOptions::new(rsx! { "Undo successful" }));
                            }
                        },
                    }
                },
            }
        }
        if is_report_visible() {
            Toast { body: rsx! { "Your report is ready." }, is_auto_hide: false,
                on_dismiss: move |_| is_report_visible.set(false),
                end_content: rsx! { Link { href: "#toast-example-report", has_underline: true, "View report" } },
            }
            p { id: "toast-example-report", "Example report: all changes are up to date." }
        }
    }
}

#[component]
fn ToastDeduplication() -> Element {
    let show_offline = use_toast();
    let show_progress = show_offline.clone();
    let mut progress = use_signal(|| 0);
    let mut is_preview_visible = use_signal(|| true);
    rsx! {
        h3 { "Toast — Deduplication" }
        if is_preview_visible() {
            Toast { body: rsx! { "You are offline" }, is_auto_hide: false,
                on_dismiss: move |_| is_preview_visible.set(false),
            }
        }
        HStack { gap: SpacingStep::Three,
            Button { label: "Offline (ignore)", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                onclick: move |_| {
                    if let Some(show) = &show_offline {
                        show(ToastOptions {
                            unique_id: Some("offline".into()),
                            collision_behavior: ToastCollisionBehavior::Ignore,
                            is_auto_hide: Some(false),
                            ..ToastOptions::new(rsx! { "You are offline" })
                        });
                    }
                },
            }
            Button { label: "Progress (overwrite)", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                onclick: move |_| {
                    if let Some(show) = &show_progress {
                        let next = (progress() + 17) % 100;
                        progress.set(next);
                        show(ToastOptions {
                            unique_id: Some("upload-progress".into()),
                            is_auto_hide: Some(false),
                            ..ToastOptions::new(rsx! { "Uploading… {next}%" })
                        });
                    }
                },
            }
        }
    }
}

#[component]
fn ToastDismiss() -> Element {
    let show = use_toast();
    let mut dismiss_upload = use_signal(|| None::<ToastDismissFn>);
    let mut is_preview_visible = use_signal(|| true);
    rsx! {
        h3 { "Toast — Dismiss" }
        if is_preview_visible() {
            Toast { body: rsx! { "Uploading file…" }, is_auto_hide: false,
                on_dismiss: move |_| is_preview_visible.set(false),
            }
        }
        HStack { gap: SpacingStep::Three,
            Button { id: "toast-show-upload", label: "Show toast", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                onclick: move |_| {
                    if let Some(show) = &show {
                        dismiss_upload.set(Some(show(ToastOptions {
                            unique_id: Some("upload-operation".into()),
                            is_auto_hide: Some(false),
                            on_hide: Some(Rc::new(move |_| {
                                let mut dismiss_upload = dismiss_upload;
                                dismiss_upload.set(None);
                            })),
                            ..ToastOptions::new(rsx! { "Uploading file…" })
                        })));
                    }
                },
            }
            Button { label: "Dismiss via code", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                onclick: move |_| {
                    let dismiss = dismiss_upload.write().take();
                    if let Some(dismiss) = dismiss { dismiss(); }
                },
            }
        }
    }
}

const STACK_MESSAGES: [(&str, ToastType); 3] = [
    ("Changes saved.", ToastType::Info),
    ("Failed to upload file.", ToastType::Error),
    ("Message sent to Sarah Chen.", ToastType::Info),
];

#[component]
fn ToastStacking() -> Element {
    let show = use_toast();
    let mut next = use_signal(|| 0);
    rsx! {
        h3 { "Toast — Stacking" }
        for (message, kind) in STACK_MESSAGES {
            TypePreview { key: "{message}", message, kind }
        }
        Button { id: "toast-show-next", label: "Show toast", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
            onclick: move |_| {
                if let Some(show) = &show {
                    let index = next();
                    let (message, kind) = STACK_MESSAGES[index];
                    next.set((index + 1) % STACK_MESSAGES.len());
                    show(ToastOptions { r#type: kind, ..ToastOptions::new(rsx! { "{message}" }) });
                }
            },
        }
    }
}

#[component]
fn ToastTypes() -> Element {
    rsx! {
        h3 { "Toast — Types" }
        TypePreview { message: "Changes saved successfully.", kind: ToastType::Info, has_trigger: true }
        TypePreview { message: "Failed to save changes.", kind: ToastType::Error, has_trigger: true }
    }
}

#[component]
fn TypePreview(
    message: &'static str,
    kind: ToastType,
    #[props(default)] has_trigger: bool,
) -> Element {
    let show = use_toast();
    let mut is_visible = use_signal(|| true);
    let end_content = has_trigger.then(|| rsx! {
        Button { label: "Show toast", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
            onclick: move |_| {
                if let Some(show) = &show {
                    show(ToastOptions { r#type: kind, ..ToastOptions::new(rsx! { "{message}" }) });
                }
            },
        }
    });
    rsx! {
        if is_visible() {
            Toast { body: rsx! { "{message}" }, r#type: kind, is_auto_hide: false, end_content,
                on_dismiss: move |_| is_visible.set(false),
            }
        }
    }
}

#[component]
fn UseToastHookUsage() -> Element {
    let show = use_toast();
    let mut name = use_signal(|| "Ada Lovelace".to_owned());
    let mut saved_name = use_signal(|| name());
    let mut undo_name = use_signal(|| name());
    let mut is_save_failing = use_signal(|| false);
    let mut dismiss_save = use_signal(|| None::<ToastDismissFn>);
    rsx! {
        h3 { "useToast — Settings Saved" }
        Card { width: SizeValue::from(360), padding: SpacingStep::Four,
            VStack { gap: SpacingStep::Three,
                TextInput { id: "toast-settings-name", label: "Display name", value: name(), on_change: move |value| name.set(value) }
                Switch { id: "toast-settings-fail", label: "Simulate a failed save", value: is_save_failing(),
                    on_change: move |value| is_save_failing.set(value),
                }
                Button { id: "toast-settings-save", label: "Save", variant: ButtonVariant::Primary,
                    onclick: move |_| {
                        let Some(show) = &show else { return; };
                        let unique_id = Some("settings-save".into());
                        if is_save_failing() {
                            dismiss_save.set(None);
                            show(ToastOptions {
                                r#type: ToastType::Error, unique_id,
                                ..ToastOptions::new(rsx! { "Could not save settings" })
                            });
                            return;
                        }
                        let edited = name();
                        let saved = saved_name();
                        let previous = if edited == saved { undo_name() } else { saved };
                        undo_name.set(previous.clone());
                        saved_name.set(edited);
                        dismiss_save.set(Some(show(ToastOptions {
                            unique_id,
                            is_auto_hide: Some(false),
                            on_hide: Some(Rc::new(move |_| {
                                let mut dismiss_save = dismiss_save;
                                dismiss_save.set(None);
                            })),
                            end_content: Some(rsx! {
                                Button { label: "Undo", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                                    onclick: move |_| {
                                        name.set(previous.clone());
                                        saved_name.set(previous.clone());
                                        let dismiss = dismiss_save.write().take();
                                        if let Some(dismiss) = dismiss { dismiss(); }
                                    },
                                }
                            }),
                            ..ToastOptions::new(rsx! { "Settings saved" })
                        })));
                    },
                }
            }
        }
    }
}
