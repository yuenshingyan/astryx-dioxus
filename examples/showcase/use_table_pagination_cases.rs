use dioxus::prelude::*;

use astryx_dioxus::{
    InternationalizationProvider, PaginationSize, Table, TableBody, TableCell,
    TablePaginationAlign, TablePaginationPosition, TablePaginationTotal, TablePaginationVariant,
    TablePlugins, TableRow, UseTablePaginationConfig, use_table_pagination,
};

#[component]
pub(super) fn RetainedRowsExample(
    id: &'static str,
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
    config.total = TablePaginationTotal::Items(35);
    config.position = position;
    config.label = label;
    config.page_size = f64::from(size());
    if has_size_options {
        config.page_size_options = vec![7, 10, 11];
        config.on_page_size_change = Some(on_size_change);
    }
    let plugin = use_table_pagination(config);
    rsx! {
        section { id,
            output { "data-pagination-state": "", "{page()}:{size()}" }
            output { "data-pagination-requests": "", "{requests().join(\",\")}" }
            Table { label: "Caller-owned retained rows", plugins: TablePlugins { pagination: Some(plugin), ..TablePlugins::default() },
                TableBody {
                    for row in 1..=13 { TableRow { key: "{row}", TableCell { "Retained row {row}" } } }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum CallerCommit {
    Immediate,
    Deferred {
        page: Option<u32>,
        size: Option<u32>,
    },
}

#[component]
pub(super) fn LivePagination() -> Element {
    let mut page = use_signal(|| 2_u32);
    let mut size = use_signal(|| 10.0_f64);
    let mut total = use_signal(|| TablePaginationTotal::Pages(6));
    let mut position = use_signal(|| TablePaginationPosition::Both);
    let mut align = use_signal(|| TablePaginationAlign::Center);
    let mut variant = use_signal(|| TablePaginationVariant::Pages);
    let mut density = use_signal(PaginationSize::default);
    let mut label = use_signal(|| None::<String>);
    let mut is_enabled = use_signal(|| true);
    let mut is_french = use_signal(|| false);
    let mut generation = use_signal(|| 0_u32);
    let mut requests = use_signal(Vec::<String>::new);
    let mut commit_mode = use_signal(|| CallerCommit::Immediate);
    let mut has_replacement_callbacks = use_signal(|| false);
    let epoch = generation();
    let mut request_page = move |next, is_replacement| {
        let prefix = if is_replacement { "replacement:" } else { "" };
        requests
            .write()
            .push(format!("{prefix}{epoch}:page:{next}"));
        match &mut *commit_mode.write() {
            CallerCommit::Immediate => page.set(next),
            CallerCommit::Deferred { page, .. } => *page = Some(next),
        }
    };
    let mut request_size = move |next: u32, is_replacement| {
        let prefix = if is_replacement { "replacement:" } else { "" };
        requests
            .write()
            .push(format!("{prefix}{epoch}:size:{next}"));
        match &mut *commit_mode.write() {
            CallerCommit::Immediate => size.set(f64::from(next)),
            CallerCommit::Deferred { size, .. } => *size = Some(next),
        }
    };
    let page_a = use_callback(move |next| request_page(next, false));
    let page_b = use_callback(move |next| request_page(next, true));
    let size_a = use_callback(move |next| request_size(next, false));
    let size_b = use_callback(move |next| request_size(next, true));
    let (on_page_change, on_size_change) = if has_replacement_callbacks() {
        (page_b, size_b)
    } else {
        (page_a, size_a)
    };
    let mut config = UseTablePaginationConfig::new(page(), on_page_change);
    config.total = total();
    config.page_size = size();
    config.page_size_options = vec![0, 7, 10, 11];
    config.on_page_size_change = Some(on_size_change);
    config.position = position();
    config.align = align();
    config.variant = variant();
    config.size = density();
    config.label = label();
    let plugin = use_table_pagination(config);
    let first_plugin = use_hook(|| plugin);
    let messages = [(
        "fr".into(),
        [
            (
                "@astryx.table.pagination.label".into(),
                "Pages du tableau".into(),
            ),
            (
                "@astryx.table.pagination.labelAbove".into(),
                "{label} — haut".into(),
            ),
            (
                "@astryx.table.pagination.labelBelow".into(),
                "{label} — bas".into(),
            ),
        ]
        .into(),
    )]
    .into();
    rsx! {
        section { id: "table-pagination-live", style: "max-width:700px",
            h4 { "Controlled plugin lifecycle" }
            div { id: "pagination-live-knobs",
                button { id: "pagination-live-toggle", onclick: move |_| is_enabled.toggle(), "Toggle plugin" }
                button { id: "pagination-live-above", onclick: move |_| position.set(TablePaginationPosition::Above), "Above" }
                button { id: "pagination-live-below", onclick: move |_| position.set(TablePaginationPosition::Below), "Below" }
                button { id: "pagination-live-both", onclick: move |_| position.set(TablePaginationPosition::Both), "Both" }
                button { id: "pagination-live-none", onclick: move |_| position.set(TablePaginationPosition::None), "No automatic controls" }
                button { id: "pagination-live-start", onclick: move |_| align.set(TablePaginationAlign::Start), "Start" }
                button { id: "pagination-live-center", onclick: move |_| align.set(TablePaginationAlign::Center), "Center" }
                button { id: "pagination-live-end", onclick: move |_| align.set(TablePaginationAlign::End), "End" }
                button { id: "pagination-live-pages", onclick: move |_| variant.set(TablePaginationVariant::Pages), "Pages" }
                button { id: "pagination-live-count", onclick: move |_| variant.set(TablePaginationVariant::Count), "Count" }
                button { id: "pagination-live-compact", onclick: move |_| variant.set(TablePaginationVariant::Compact), "Compact" }
                button { id: "pagination-live-dots", onclick: move |_| variant.set(TablePaginationVariant::Dots), "Dots" }
                button { id: "pagination-live-arrows", onclick: move |_| variant.set(TablePaginationVariant::None), "Arrows only" }
                button { id: "pagination-live-sm", onclick: move |_| density.set(PaginationSize::Small), "Small" }
                button { id: "pagination-live-md", onclick: move |_| density.set(PaginationSize::Medium), "Medium" }
                button { id: "pagination-live-items", onclick: move |_| total.set(TablePaginationTotal::Items(45)), "45 items" }
                button { id: "pagination-live-six", onclick: move |_| total.set(TablePaginationTotal::Pages(6)), "6 pages" }
                button { id: "pagination-live-zero", onclick: move |_| total.set(TablePaginationTotal::Items(0)), "Empty total" }
                button { id: "pagination-live-one", onclick: move |_| total.set(TablePaginationTotal::Pages(1)), "Single page" }
                button { id: "pagination-live-cursor-more", onclick: move |_| total.set(TablePaginationTotal::Unknown { has_more: true }), "Unknown, more" }
                button { id: "pagination-live-cursor-end", onclick: move |_| total.set(TablePaginationTotal::Unknown { has_more: false }), "Unknown, exhausted" }
                button { id: "pagination-live-page-zero", onclick: move |_| page.set(0), "Invalid page zero" }
                button { id: "pagination-live-size-nan", onclick: move |_| size.set(f64::NAN), "Invalid NaN size" }
                button { id: "pagination-live-size-zero", onclick: move |_| size.set(0.0), "Invalid zero size" }
                button { id: "pagination-live-size-fraction", onclick: move |_| size.set(7.9), "Fractional size" }
                button { id: "pagination-live-size-ten", onclick: move |_| size.set(10.0), "Ten items" }
                button { id: "pagination-live-label", onclick: move |_| label.set(Some("Inventory pages".into())), "Custom label" }
                button { id: "pagination-live-label-default", onclick: move |_| label.set(None), "Default label" }
                button { id: "pagination-live-language", onclick: move |_| is_french.toggle(), "Toggle language" }
                button { id: "pagination-live-callback", onclick: move |_| generation += 1, "New callback capture" }
                button { id: "pagination-live-replace-callback", onclick: move |_| has_replacement_callbacks.toggle(), "Replace callback handles" }
                button { id: "pagination-live-defer", onclick: move |_| commit_mode.set(CallerCommit::Deferred { page: None, size: None }), "Defer caller commit" }
                button { id: "pagination-live-commit", onclick: move |_| {
                    if let CallerCommit::Deferred { page: next_page, size: next_size } = commit_mode() {
                        if let Some(next) = next_size { size.set(f64::from(next)); }
                        if let Some(next) = next_page { page.set(next); }
                        commit_mode.set(CallerCommit::Immediate);
                    }
                }, "Commit requested values" }
            }
            output { "data-pagination-state": "", "data-plugin-stable": (first_plugin == plugin).to_string(), "data-generation": generation(), "{page()}:{size()}" }
            output { "data-pagination-requests": "", "{requests().join(\",\")}" }
            InternationalizationProvider { locale: if is_french() { "fr" } else { "en-US" }, messages,
                Table { label: "Live caller rows", plugins: TablePlugins { pagination: is_enabled().then_some(plugin), ..TablePlugins::default() },
                    TableBody { for row in 1..=13 { TableRow { key: "{row}", TableCell { "Live row {row}" } } } }
                }
            }
        }
    }
}
