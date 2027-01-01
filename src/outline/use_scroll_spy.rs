use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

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
    let active = use_signal(|| config.ids.first().cloned());

    #[cfg(target_arch = "wasm32")]
    browser::use_controller(
        &config,
        root,
        active,
        on_active_id_change,
        on_navigate_start,
        on_navigate_end,
    );

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        config.is_controlled,
        config.offset,
        config.scroll_container_ref,
        config.has_scroll_on_click,
        on_active_id_change,
        on_navigate_start,
        on_navigate_end,
    );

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
