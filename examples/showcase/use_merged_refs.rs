use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement};

use astryx_dioxus::{MergedRef, MountedRef, MountedRefCallback, use_merged_refs};

const TEXT_AREA_STYLE: &str = "box-sizing:border-box;width:100%;resize:none;overflow:hidden;\
    padding:8px;border:1px solid;border-radius:8px;\
    font-family:inherit;font-size:14px;line-height:20px;color:inherit;background:transparent";

#[component]
pub(super) fn UseMergedRefsExamples() -> Element {
    let first = use_hook(MountedRef::default);
    let second = use_hook(MountedRef::default);
    let notifications = use_signal(String::new);
    let first_callback = use_hook(|| notification_ref(notifications, "A"));
    let second_callback = use_hook(|| notification_ref(notifications, "B"));
    let mut uses_second_ref = use_signal(|| false);
    let mut has_target = use_signal(|| true);
    let mut count = use_signal(|| 0_u32);
    let (consumer, observer) = if uses_second_ref() {
        (second, second_callback)
    } else {
        (first, first_callback)
    };
    let forwarded_ref = MergedRef::Object(consumer.clone());
    let observer = MergedRef::Callback(observer);

    rsx! {
        section { id: "use-merged-refs-examples",
            h2 { "useMergedRefs" }
            h3 { "useMergedRefs — AutoGrowTextArea" }
            p { "The textarea keeps an internal ref to measure its height. The caller focuses it through a forwarded ref." }
            if has_target() {
                AutoGrowTextArea { forwarded_ref, observer, count: count() }
            }
            button {
                id: "merged-refs-consumer-focus", r#type: "button",
                onclick: move |_| focus(&consumer),
                "Focus via forwarded ref"
            }
            button {
                id: "merged-refs-rerender", r#type: "button",
                onclick: move |_| count += 1,
                "Update count"
            }
            button {
                id: "merged-refs-swap", r#type: "button",
                onclick: move |_| uses_second_ref.toggle(),
                "Swap consumer refs"
            }
            button {
                id: "merged-refs-toggle", r#type: "button",
                onclick: move |_| has_target.toggle(),
                "Toggle target"
            }
            p { "Ref notifications: "
                span { id: "merged-refs-notifications", "{notifications}" }
            }
        }
    }
}

fn notification_ref(notifications: Signal<String>, name: &'static str) -> MountedRefCallback {
    Rc::new(move |element| {
        let mut notifications = notifications;
        let mut log = notifications.write();
        if !log.is_empty() {
            log.push(' ');
        }
        log.push_str(name);
        log.push(if element.is_some() { '+' } else { '-' });
    })
}

#[component]
fn AutoGrowTextArea(forwarded_ref: MergedRef, observer: MergedRef, count: u32) -> Element {
    let internal = use_hook(MountedRef::default);
    let on_mount = internal.clone();
    let merged = use_merged_refs([
        Some(forwarded_ref),
        Some(MergedRef::Object(internal.clone())),
        None,
        Some(observer),
        None,
        None,
    ]);

    rsx! {
        div { style: "width:360px;max-width:100%",
            textarea {
                id: "merged-refs-target", rows: 1,
                aria_label: "Auto-growing message",
                placeholder: "Type — the box grows itself",
                style: TEXT_AREA_STYLE,
                onmounted: move |event| {
                    merged(event);
                    resize(&on_mount);
                },
                oninput: move |_| resize(&internal),
                "This box keeps its own ref to measure and grow. The button focuses it through the forwarded ref."
            }
        }
        p { id: "merged-refs-count", "Example count: {count}" }
    }
}

fn resize(target: &MountedRef) {
    #[cfg(target_arch = "wasm32")]
    if let Some(data) = target.get()
        && let Some(element) = data.downcast::<DomElement>()
        && let Some(textarea) = element.dyn_ref::<HtmlElement>()
    {
        // Reset to the one-row intrinsic height before measuring so deletions can shrink it.
        let _ = textarea.set_attribute("style", TEXT_AREA_STYLE);
        let border = textarea.offset_height() - textarea.client_height();
        let height = textarea.scroll_height() + border;
        let _ = textarea.set_attribute("style", &format!("{TEXT_AREA_STYLE};height:{height}px"));
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = target;
}

fn focus(target: &MountedRef) {
    if let Some(element) = target.get() {
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    }
}
