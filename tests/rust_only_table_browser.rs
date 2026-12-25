use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableColumnWidth, TableData, TableDataRow, TableHeader, TableHeaderCell, TablePlugins,
    TableResizeColumn, TableResizeWidths, TableRow, UseTableColumnResizeConfig,
    UseTableStickyColumnsConfig, use_table_column_resize, use_table_infinite_scroll,
    use_table_sticky_columns,
};

#[component]
fn ResizeAndPin() -> Element {
    let resize = use_table_column_resize(UseTableColumnResizeConfig {
        columns: vec![
            TableResizeColumn {
                key: "name".into(),
                width: Some(TableColumnWidth::Pixel(100.0)),
                is_resizable: true,
                label: Some("Product".into()),
            },
            TableResizeColumn {
                key: "stock".into(),
                width: None,
                is_resizable: true,
                label: None,
            },
        ],
        column_widths: TableResizeWidths::from([("name".into(), 128.0)]),
        ..UseTableColumnResizeConfig::default()
    });
    let pin = use_table_sticky_columns(UseTableStickyColumnsConfig {
        start_keys: vec!["name".into()],
        end_keys: vec!["stock".into()],
    });
    rsx! {
        Table { label: "Inventory", column_resize: resize, sticky_columns: pin,
            TableHeader { TableRow {
                TableHeaderCell { id: "name-column", "data-column-key": "name", "Name" }
                TableHeaderCell { "data-column-key": "stock", "Stock" }
            } }
        }
    }
}

#[test]
fn pinning_waits_for_browser_geometry_without_hiding_the_controlled_splitter() {
    let html = render_element(rsx! { ResizeAndPin {} });
    assert!(html.contains("--_table-resize-declared:128px"), "{html}");
    assert_eq!(html.matches("role=\"separator\"").count(), 1, "{html}");
    for attr in [
        "aria-controls=\"name-column\"",
        "aria-label=\"Resize Product column\"",
        "aria-valuetext=\"128 pixels\"",
    ] {
        assert!(html.contains(attr), "missing {attr}: {html}");
    }
    assert!(!html.contains("data-astryx-table-pin="), "{html}");
    assert!(!html.contains("--_table-resize-column-width"), "{html}");
}

#[component]
fn Infinite(has_more: bool, is_loading: bool) -> Element {
    let infinite_scroll = use_table_infinite_scroll(has_more, is_loading, || async { Ok(()) });
    let row = |id: &str, label: &str| TableDataRow {
        id: id.into(),
        cells: vec![rsx! { "{label}" }],
    };
    rsx! {
        Table {
            plugins: TablePlugins { infinite_scroll: Some(infinite_scroll), ..TablePlugins::default() },
            data: TableData {
                rows: vec![row("second", "Second product"), row("first", "First product")],
                ..TableData::default()
            }
        }
    }
}

#[test]
fn only_ready_rows_expose_an_observable_epoch_without_changing_caller_order() {
    for (has_more, is_loading) in [(true, false), (true, true), (false, false)] {
        let html = render_element(rsx! { Infinite { has_more, is_loading } });
        let (table, surface) = html.split_once("</table>").expect("native table");
        assert!(table.find("Second product").unwrap() < table.find("First product").unwrap());
        assert_eq!(
            surface.contains("data-ready-epoch=\"0\""),
            has_more && !is_loading,
            "{html}"
        );
        assert_eq!(
            surface.contains("astryx-table-infinite-scroll__command"),
            has_more,
            "{html}"
        );
        assert!(
            !table.contains("astryx-table-infinite-scroll__command"),
            "{html}"
        );
    }
}
