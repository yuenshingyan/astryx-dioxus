use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Button, ButtonSize, ButtonVariant, HStack, ShowToastFn, SpacingStep, StackWrap, Text,
    ToastContentRenderProps, ToastDismissReason, ToastOptions, ToastPosition, ToastType,
    ToastViewport, use_toast,
};

#[component]
pub(super) fn SharedToastLayout() -> Element {
    rsx! {
        ToastViewport { position: ToastPosition::TopEnd, label: "Sync notifications",
            SharedToastLayoutTriggers {}
        }
    }
}

fn use_sync_toast() -> Option<ShowToastFn> {
    let show = use_toast();
    use_hook(move || {
        show.map(|show| {
            let render = Rc::new(render_sync_toast);
            Rc::new(move |mut options: ToastOptions| {
                options.render_content = Some(render.clone());
                show(options)
            }) as ShowToastFn
        })
    })
}

fn render_sync_toast(toast: ToastContentRenderProps) -> Element {
    let ToastContentRenderProps {
        body,
        end_content,
        dismiss,
        ..
    } = toast;
    rsx! {
        div { class: "astryx-toast-demo__sync-layout",
            {body}
            HStack { gap: SpacingStep::Two,
                {end_content}
                Button { label: "Dismiss sync notice", variant: ButtonVariant::Ghost,
                    size: ButtonSize::Small, onclick: move |_| dismiss(),
                }
            }
        }
    }
}

#[component]
fn SharedToastLayoutTriggers() -> Element {
    let show_success = use_sync_toast();
    let show_failure = show_success.clone();
    let mut sync_status = use_signal(|| "Not synced");
    let last_dismissal = use_signal(|| "None");
    let record_dismissal = move |reason| {
        let mut last_dismissal = last_dismissal;
        last_dismissal.set(match reason {
            ToastDismissReason::Auto => "Automatic",
            ToastDismissReason::Manual => "Manual",
        });
    };
    rsx! {
        section { id: "use-toast-shared-layout",
            h3 { "useToast — Shared Custom Layout" }
            p { "App notifications share a custom layout. Other notifications in the same viewport keep the standard layout." }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                Button { id: "use-toast-sync", label: "Sync files",
                    onclick: move |_| {
                        if let Some(show) = &show_success {
                            sync_status.set("Files synced");
                            show(ToastOptions {
                                auto_hide_duration: Some(1500),
                                on_hide: Some(Rc::new(record_dismissal)),
                                ..ToastOptions::new(rsx! { Text { "Files synced" } })
                            });
                        }
                    },
                }
                Button { id: "use-toast-sync-error", label: "Simulate sync failure",
                    onclick: move |_| {
                        if let Some(show) = &show_failure {
                            sync_status.set("Could not sync files");
                            show(ToastOptions {
                                r#type: ToastType::Error,
                                end_content: Some(rsx! { Badge { label: "Offline" } }),
                                on_hide: Some(Rc::new(record_dismissal)),
                                ..ToastOptions::new(rsx! { Text { "Could not sync files" } })
                            });
                        }
                    },
                }
                StandardToastTrigger {}
            }
            p { id: "use-toast-sync-status", "Sync status: {sync_status()}" }
            p { id: "use-toast-dismissal", "Last custom dismissal: {last_dismissal()}" }
        }
    }
}

#[component]
fn StandardToastTrigger() -> Element {
    let show = use_toast();
    rsx! {
        Button { id: "use-toast-standard", label: "Show standard notice",
            onclick: move |_| {
                if let Some(show) = &show {
                    show(ToastOptions {
                        is_auto_hide: Some(false),
                        ..ToastOptions::new(rsx! { "Report ready" })
                    });
                }
            },
        }
    }
}
