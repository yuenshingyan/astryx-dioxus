use dioxus::core::current_scope_id;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

type ScrollContainerRef = ReadSignal<Option<MountedEvent>>;

#[derive(Clone, PartialEq)]
pub(super) struct SpyConfig {
    pub ids: Vec<String>,
    pub is_controlled: bool,
    pub offset: f64,
    pub scroll_container_ref: Option<ScrollContainerRef>,
    pub has_scroll_on_click: bool,
}

pub(super) fn use_scroll_spy(
    config: SpyConfig,
    on_active_id_change: Option<EventHandler<String>>,
    on_navigate_start: Option<EventHandler<String>>,
    on_navigate_end: Option<EventHandler<String>>,
) -> ScrollSpy {
    let scope = current_scope_id().0;
    let root = use_signal(|| None::<MountedEvent>);
    let mut active = use_signal(|| config.ids.first().cloned());
    let mut controller = use_signal(|| None::<document::Eval>);
    let is_controlled = config.is_controlled;

    let start = use_callback(move |id: String| {
        if let Some(handler) = on_navigate_start {
            handler.call(id.clone());
        }
        if is_controlled && let Some(handler) = on_active_id_change {
            handler.call(id);
        }
        on_navigate_end
    });
    let report_active = use_callback(move |(id, is_selection): (String, bool)| {
        if is_controlled {
            return;
        }
        let has_changed = active.peek().as_ref() != Some(&id);
        if has_changed {
            active.set(Some(id.clone()));
        }
        if (has_changed || is_selection)
            && let Some(handler) = on_active_id_change
        {
            handler.call(id);
        }
    });

    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });

    use_effect(use_reactive(&config, move |config: SpyConfig| {
        let mounted = root.read();
        let Some(mounted) = mounted.as_ref() else {
            return;
        };
        let container = config
            .scroll_container_ref
            .and_then(|reference| reference.read().clone());
        bind_scroll_container(mounted, container.as_ref());

        let existing = *controller.peek();
        let eval = if let Some(eval) = existing {
            eval
        } else {
            let eval = document::eval(concat!(
                include_str!("../utils/scrolling_ancestor.js"),
                "\n",
                include_str!("scroll_spy.js"),
            ));
            if eval.send(scope).is_err() {
                return;
            }
            controller.set(Some(eval));
            let mut receiver = eval;
            spawn(async move {
                let mut pending_end = None;
                while let Ok((kind, id, ticket)) = receiver.recv::<(String, String, u32)>().await {
                    match kind.as_str() {
                        "start" => {
                            // Acknowledge only after the caller's start effect has run.
                            pending_end = Some((ticket, start.call(id)));
                            let _ = receiver.send(("commit", ticket));
                        }
                        "active" | "selected" => report_active.call((id, kind == "selected")),
                        "end"
                            if pending_end
                                .as_ref()
                                .is_some_and(|(current, _)| *current == ticket) =>
                        {
                            if let Some((_, Some(handler))) = pending_end.take() {
                                handler.call(id);
                            }
                        }
                        _ => {}
                    }
                }
            });
            eval
        };
        let _ = eval.send((
            "configure",
            config.ids,
            config.is_controlled,
            config.offset,
            config.has_scroll_on_click,
        ));
    }));

    let resolved = active
        .read()
        .as_ref()
        .filter(|id| config.ids.contains(id))
        .or_else(|| config.ids.first())
        .cloned();
    ScrollSpy {
        active_id: resolved,
        scope,
        root,
    }
}

pub(super) struct ScrollSpy {
    pub active_id: Option<String>,
    pub scope: usize,
    pub root: Signal<Option<MountedEvent>>,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(
    inline_js = "export function bindOutlineScrollContainer(outline, container) { outline.astryxOutlineScrollContainer = container; }"
)]
extern "C" {
    #[wasm_bindgen(js_name = bindOutlineScrollContainer)]
    fn set_scroll_container(outline: &DomElement, container: &JsValue);
}

#[cfg(target_arch = "wasm32")]
fn bind_scroll_container(outline: &MountedEvent, container: Option<&MountedEvent>) {
    let data = outline.data();
    if let Some(outline) = data.downcast::<DomElement>() {
        let container = container.and_then(|node| node.data().downcast::<DomElement>().cloned());
        set_scroll_container(
            outline,
            container.as_ref().map_or(&JsValue::NULL, AsRef::as_ref),
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn bind_scroll_container(_outline: &MountedEvent, _container: Option<&MountedEvent>) {}
