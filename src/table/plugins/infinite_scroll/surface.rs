#[cfg(target_arch = "wasm32")]
mod browser;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
pub(super) use self::browser::warn;
use super::{TableInfiniteScroll, Trigger};
use crate::Button;
use crate::i18n::use_message;

#[component]
pub(in crate::table) fn InfiniteScrollSurface(
    plugin: TableInfiniteScroll,
    viewport_id: String,
) -> Element {
    let view = (plugin.state)();
    let label = use_message("@astryx.table.loadMore", "Load more");
    let loading_label = use_message("@astryx.button.loading", "Loading");
    #[cfg(target_arch = "wasm32")]
    let mount_attributes = {
        let mount = browser::use_mount(viewport_id.clone(), plugin);
        vec![dioxus::events::onmounted(move |event| mount.call(event))]
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mount_attributes = Vec::<Attribute>::new();
    let epoch = view.auto_epoch().map(|epoch| epoch.to_string());

    rsx! {
        div {
            class: "astryx-table-infinite-scroll",
            "data-astryx-table-infinite-scroll": viewport_id.clone(),
            "data-ready-epoch": epoch,
            hidden: !view.has_more,
            ..mount_attributes,
            if view.has_more {
                div { class: "astryx-table-infinite-scroll__sentinel", "aria-hidden": "true" }
                Button {
                    class: "astryx-table-infinite-scroll__command",
                    label, loading_label, is_loading: view.is_busy(),
                    onclick: move |_| plugin.invoke(Trigger::Manual),
                }
            }
        }
    }
}
