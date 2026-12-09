use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableBody, TableCell, TablePaginationLayout, TablePaginationPosition, TablePlugins,
    TableRow, UseTablePaginationConfig, use_table_pagination,
};

#[component]
pub(super) fn TablePaginationExamples() -> Element {
    rsx! {
        section { id: "use-table-pagination-examples",
            h3 { "useTablePagination" }
            PaginationExample { id: "table-pagination-default" }
            PaginationExample { id: "table-pagination-both", position: TablePaginationPosition::Both }
            PaginationExample { id: "table-pagination-custom", position: TablePaginationPosition::Both,
                label: "Inventory pages", has_size_options: true }
        }
    }
}

#[component]
fn PaginationExample(
    id: String,
    #[props(default)] position: TablePaginationPosition,
    #[props(default)] label: Option<String>,
    #[props(default)] has_size_options: bool,
) -> Element {
    let mut page = use_signal(|| 2u32);
    let mut size = use_signal(|| 10u32);
    let mut requests = use_signal(Vec::<String>::new);
    let on_page_change = use_callback(move |next| {
        requests.write().push(format!("page:{next}"));
        page.set(next);
    });
    let on_size_change = use_callback(move |next| {
        requests.write().push(format!("size:{next}"));
        size.set(next);
    });
    let mut config = UseTablePaginationConfig::new(page(), on_page_change);
    config.total_items = Some(35);
    config.position = position;
    config.label = label;
    config.page_size = size();
    if has_size_options {
        config.page_size_options = vec![7, 10, 11];
        config.on_page_size_change = Some(on_size_change);
    }
    let plugin = use_table_pagination(config);
    rsx! {
        section { id,
            output { "data-pagination-state": "", "{page()}:{size()}" }
            output { "data-pagination-requests": "", "{requests().join(\",\")}" }
            TablePaginationLayout { plugin,
                Table { label: "Caller-owned rows", plugins: TablePlugins { infinite_scroll: None },
                    TableBody {
                        for row in 1..=13 {
                            TableRow { key: "{row}", TableCell { "Retained row {row}" } }
                        }
                    }
                }
            }
        }
    }
}
