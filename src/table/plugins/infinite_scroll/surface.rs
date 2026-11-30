use dioxus::prelude::*;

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
    let receive_intersection = use_callback(move |epoch| plugin.invoke(Trigger::Automatic(epoch)));
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    let epoch = view.auto_epoch().map(|epoch| epoch.to_string());

    rsx! {
        div {
            class: "astryx-table-infinite-scroll",
            "data-astryx-table-infinite-scroll": viewport_id.clone(),
            "data-ready-epoch": epoch,
            hidden: !view.has_more,
            onmounted: move |_| {
                if let Some(old) = *controller.peek() {
                    let _ = old.send(false);
                }
                let mut eval = document::eval(include_str!("surface.js"));
                if eval.send(&viewport_id).is_ok() {
                    controller.set(Some(eval));
                    spawn(async move {
                        while let Ok(epoch) = eval.recv::<u32>().await {
                            receive_intersection.call(epoch);
                        }
                    });
                }
            },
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
