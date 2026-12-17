use std::future::poll_fn;
use std::task::{Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableLoadFailed,
    TablePlugins, TableRow, use_table_infinite_scroll,
};

const PRODUCT_COUNT: usize = 20;
const BATCH_SIZE: usize = 4;

fn products(count: usize) -> TableData {
    TableData {
        header: Some(rsx! {
            TableHeader { TableRow { TableHeaderCell { scope: TableCellScope::Column, "Product" } } }
        }),
        rows: (0..count)
            .map(|index| {
                let number = index + 1;
                TableDataRow {
                    id: format!("product-{index}"),
                    cells: vec![rsx! { "Product {number}" }],
                }
            })
            .collect(),
        body_modifier: None,
    }
}

#[component]
pub(super) fn InfiniteScrollHookUsage() -> Element {
    let mut loaded = use_signal(|| BATCH_SIZE);
    let mut is_loading = use_signal(|| false);
    let count = loaded();
    let plugin =
        use_table_infinite_scroll(count < PRODUCT_COUNT, is_loading(), move || async move {
            is_loading.set(true);
            loaded.set((count + BATCH_SIZE).min(PRODUCT_COUNT));
            is_loading.set(false);
            Ok(())
        });
    rsx! {
        h3 { "useTableInfiniteScroll - Load More Products" }
        Table {
            id: "infinite-scroll-products", label: "Products",
            data: products(count), plugins: TablePlugins { infinite_scroll: Some(plugin), ..TablePlugins::default() },
        }
    }
}

#[derive(Default)]
enum Batch {
    #[default]
    Idle,
    Waiting(Waker),
    Released,
}

#[component]
pub(super) fn InfiniteScrollRecovery() -> Element {
    let mut requests = use_signal(|| 0u32);
    let mut settled = use_signal(|| 0u32);
    let mut hold_loading = use_signal(|| false);
    let mut batch = use_signal(Batch::default);
    // Each render creates a callback that captures the new request count.
    let attempt = requests() + 1;
    let plugin = use_table_infinite_scroll(settled() < 2, hold_loading(), move || async move {
        requests.set(attempt);
        poll_fn(|cx| {
            let mut batch = batch.write();
            if matches!(*batch, Batch::Released) {
                *batch = Batch::Idle;
                Poll::Ready(())
            } else {
                *batch = Batch::Waiting(cx.waker().clone());
                Poll::Pending
            }
        })
        .await;
        settled.set(attempt);
        if attempt == 1 {
            Err(TableLoadFailed)
        } else {
            Ok(())
        }
    });
    rsx! {
        h3 { "Request recovery" }
        p { "The first batch fails. Retry with Load more, then settle the second batch to exhaust the source." }
        p { id: "infinite-scroll-request-count", "Requests: {requests}" }
        p { id: "infinite-scroll-settled-count", "Settled: {settled}" }
        button {
            id: "infinite-scroll-hold-loading", r#type: "button", "aria-pressed": hold_loading().to_string(),
            onclick: move |_| hold_loading.toggle(), "Hold controlled loading"
        }
        button {
            id: "infinite-scroll-settle-request", r#type: "button", disabled: requests() == settled(),
            onclick: move |_| {
                let previous = std::mem::replace(&mut *batch.write(), Batch::Released);
                if let Batch::Waiting(waker) = previous { waker.wake(); }
            },
            "Settle current batch"
        }
        Table {
            id: "infinite-scroll-recovery", label: "Request recovery",
            data: products(1), plugins: TablePlugins { infinite_scroll: Some(plugin), ..TablePlugins::default() },
        }
    }
}
