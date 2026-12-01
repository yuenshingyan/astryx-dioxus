use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::ToastContentRenderProps;
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::{Button, ButtonSize, ButtonVariant};

/// Severity of a notification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastType {
    #[default]
    Info,
    Error,
}

/// Why a toast requests dismissal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastDismissReason {
    Manual,
    Auto,
}

/// Inline notification preview. The caller removes it after dismissal.
/// For positioned, stacked notifications use [`super::use_toast`].
/// Keep unique information and required actions persistent (`is_auto_hide: false`)
/// unless the application provides another way to meet WCAG 2.2.1.
#[component]
pub fn Toast(
    body: Element,
    on_dismiss: EventHandler<ToastDismissReason>,
    #[props(default)] r#type: ToastType,
    #[props(default)] end_content: Option<Element>,
    #[props(default = r#type == ToastType::Info)] is_auto_hide: bool,
    #[props(default = 5000)] auto_hide_duration: u32,
    #[props(default = "Dismiss".to_owned())] dismiss_label: String,
    /// Replaces the interior, including the dismiss button.
    render_content: Option<Callback<ToastContentRenderProps, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| format!("astryx-toast-{}", current_scope_id().0));
    let mount_id = id.clone();
    let mut dismissed = use_signal(|| false);
    let dismiss = use_callback(move |reason| {
        if !*dismissed.peek() {
            dismissed.set(true);
            on_dismiss.call(reason);
        }
    });
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let is_error = r#type == ToastType::Error;
    let data_attributes = attributes
        .into_iter()
        .filter(|attribute| {
            attribute.name.starts_with("data-")
                && !matches!(
                    attribute.name,
                    "data-type"
                        | "data-error"
                        | "data-duration"
                        | "data-dismissed"
                        | "data-theme"
                        | "data-astryx-theme"
                )
        })
        .collect::<Vec<_>>();
    let has_custom_content = render_content.is_some();
    let content = if let Some(render) = render_content {
        render.call(ToastContentRenderProps {
            body,
            end_content,
            r#type,
            is_auto_hide,
            auto_hide_duration,
            dismiss: Rc::new(move || dismiss.call(ToastDismissReason::Manual)),
        })
    } else {
        rsx! {
            div { class: "astryx-toast-surface__inner",
                div { class: "astryx-toast-surface__body", role: if is_error { "alert" } else { "status" }, {body} }
                div { class: "astryx-toast-surface__actions", {end_content}
                    Button { label: dismiss_label, variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                        is_icon_only: true, icon: rsx! { span { "aria-hidden": "true", "×" } },
                        onclick: move |_| dismiss.call(ToastDismissReason::Manual),
                    }
                }
            }
        }
    };
    rsx! {
        div { id, class: "astryx-toast astryx-toast-surface", "data-error": is_error.then_some("true"),
            "data-type": if is_error { "error" } else { "info" },
            role: has_custom_content.then_some(if is_error { "alert" } else { "status" }),
            "data-duration": (is_auto_hide && !dismissed()).then(|| auto_hide_duration.to_string()),
            "data-dismissed": dismissed().then_some("true"),
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(concat!(
                    include_str!("toast_gesture.js"), "\n", include_str!("toast_timer.js")
                ));
                let _ = eval.send((&mount_id, INTERACTIVE_SELECTORS));
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(is_auto) = eval.recv::<bool>().await {
                        dismiss.call(if is_auto { ToastDismissReason::Auto } else { ToastDismissReason::Manual });
                    }
                });
            },
            ..data_attributes,
            {content}
        }
    }
}
