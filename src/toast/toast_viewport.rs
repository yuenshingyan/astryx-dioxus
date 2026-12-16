// Adapted from Astryx Toast/ToastViewport.tsx. See THIRD_PARTY_NOTICES.md.
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::{
    ToastContentRenderProps, ToastDismissReason, ToastEntry, ToastInset, ToastPosition, ToastType,
};
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::layer::{ToastQueue, layer_inset_style};
use crate::{Button, ButtonSize, ButtonVariant, LayerContentBoundary};

/// Owns a notification queue for descendants that call [`use_toast`](super::use_toast).
/// Use this explicitly to configure placement, visible count (zero is unlimited),
/// or toast-only offsets. By default the viewport uses the CSS top layer.
#[component]
pub fn ToastViewport(
    children: Element,
    #[props(default)] position: ToastPosition,
    #[props(default = 5)] max_visible: usize,
    #[props(default)] inset: ToastInset,
    #[props(default = true)] is_top_layer: bool,
    #[props(default = "Notifications".to_owned())] label: String,
    #[props(default = "Dismiss".to_owned())] dismiss_label: String,
) -> Element {
    let queue = ToastQueue::provide();
    let mut style = layer_inset_style().unwrap_or_default();
    for (edge, value) in [
        ("block-start", inset.top),
        ("block-end", inset.bottom),
        ("inline-start", inset.start),
        ("inline-end", inset.end),
    ] {
        // Omission inherits; zero is an explicit replacement, not omission.
        if let Some(value) = value {
            style.push_str(&format!("--_astryx-layer-inset-{edge}:{value}px;"));
        }
    }
    rsx! {
        {children}
        ToastStack { queue, position, max_visible, is_top_layer, label, dismiss_label, style }
    }
}

#[component]
fn ToastStack(
    queue: ToastQueue,
    position: ToastPosition,
    max_visible: usize,
    is_top_layer: bool,
    label: String,
    dismiss_label: String,
    style: String,
) -> Element {
    let entries = queue.visible(max_visible);
    let has_toasts = !entries.is_empty();
    let mut has_mounted = use_hook(|| CopyValue::new(false));
    let id = use_hook(|| format!("astryx-toast-viewport-{}", current_scope_id().0));
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    if !has_toasts && !*has_mounted.peek() {
        return rsx! {};
    }
    has_mounted.set(true);
    rsx! {
        div {
            id, class: "astryx-toast-viewport", "data-position": position.as_str(),
            popover: is_top_layer.then_some("manual"), hidden: !has_toasts,
            role: has_toasts.then_some("region"), "aria-label": has_toasts.then_some(label),
            tabindex: has_toasts.then_some("-1"), style: (!style.is_empty()).then_some(style),
            onclick: move |event| event.stop_propagation(),
            onmounted: move |_| {
                let mut eval = document::eval(concat!(
                    include_str!("../hooks/use_announce/use_announce.js"), "\n",
                    include_str!("toast_gesture.js"), "\n",
                    include_str!("toast_viewport.js")
                ));
                let _ = eval.send((&mount_id, INTERACTIVE_SELECTORS));
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok((id, message)) = eval.recv::<(u64, String)>().await {
                        match message.as_str() {
                            "auto" => queue.dismiss(id, ToastDismissReason::Auto),
                            "manual" => queue.dismiss(id, ToastDismissReason::Manual),
                            "exited" => queue.finish(id),
                            _ => {}
                        }
                    }
                });
            },
            LayerContentBoundary {
                for entry in entries {
                    HostedToast { key: "{entry.row_key}", entry, queue, dismiss_label: dismiss_label.clone() }
                }
            }
        }
    }
}

#[component]
fn HostedToast(entry: ToastEntry, queue: ToastQueue, dismiss_label: String) -> Element {
    let ToastEntry {
        id,
        row_key,
        is_exiting,
        options,
    } = entry;
    use_drop(move || queue.unmounted(row_key));
    let is_error = options.r#type == ToastType::Error;
    let is_auto_hide = options.is_auto_hide.unwrap_or(!is_error);
    let duration = options.auto_hide_duration.unwrap_or(5000);
    let content = if let Some(render) = options.render_content.as_ref() {
        render(ToastContentRenderProps {
            body: options.body,
            end_content: options.end_content,
            r#type: options.r#type,
            is_auto_hide,
            auto_hide_duration: duration,
            dismiss: Rc::new(move || queue.dismiss(id, ToastDismissReason::Manual)),
        })
    } else {
        rsx! {
            div { class: "astryx-hosted-toast__inner",
                div { class: "astryx-hosted-toast__body", "data-toast-announcement": "", {options.body} }
                div { class: "astryx-hosted-toast__actions", {options.end_content}
                    Button {
                        label: dismiss_label, variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                        is_icon_only: true, icon: rsx! {
                            svg { width: "1em", height: "1em", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round",
                                "aria-hidden": "true", path { d: "M18 6 6 18M6 6l12 12" } }
                        },
                        onclick: move |_| queue.dismiss(id, ToastDismissReason::Manual),
                    }
                }
            }
        }
    };
    rsx! {
        div { class: "astryx-toast-viewport__row", "data-toast-id": "{id}",
            "data-exiting": is_exiting.then_some("true"),
            "data-duration": is_auto_hide.then(|| duration.to_string()),
            onmounted: move |_| queue.mounted(row_key),
            div { class: "astryx-toast-viewport__clip",
                div { class: "astryx-toast astryx-hosted-toast", "data-type": if is_error { "error" } else { "info" },
                    "data-toast-announcement": options.render_content.is_some().then_some(""),
                    {content}
                }
            }
        }
    }
}
