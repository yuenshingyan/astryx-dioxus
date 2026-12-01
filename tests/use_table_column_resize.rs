use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableCellScope, TableColumnWidth, TableHeader, TableHeaderCell, TableResizeColumn,
    TableResizeWidths, TableRow, UseTableColumnResizeConfig, use_table_column_resize,
};

#[component]
fn Fixture() -> Element {
    let columns = [
        ("name", None, true),
        ("role", Some(TableColumnWidth::Pixel(120.0)), false),
        (
            "team",
            Some(TableColumnWidth::Proportional {
                weight: 2.0,
                min_width: Some(130.0),
            }),
            true,
        ),
    ]
    .into_iter()
    .map(|(key, width, is_resizable)| TableResizeColumn {
        key: key.into(),
        width,
        is_resizable,
        label: (key == "name").then(|| "Person".into()),
    })
    .collect();
    let plugin = use_table_column_resize(UseTableColumnResizeConfig {
        columns,
        column_widths: TableResizeWidths::from([("name".into(), 180.0), ("team".into(), 210.0)]),
        min_width: Some(85.0),
        max_width: Some(240.0),
        ..UseTableColumnResizeConfig::default()
    });
    rsx! {
        Table { column_resize: plugin,
            TableHeader { TableRow {
                TableHeaderCell { id: "people", "data-column-key": "name", scope: TableCellScope::Column, "Name" }
                TableHeaderCell { "data-column-key": "role", "Role" }
                TableHeaderCell { "data-column-key": "team", "Team" }
            } }
        }
        Table { TableHeader { TableRow { TableHeaderCell { "data-column-key": "name", "Plain" } } } }
    }
}

#[test]
fn renders_controlled_pixels_and_a_separately_named_splitter_only_for_eligible_headers() {
    let html = render_element(rsx! { Fixture {} });
    assert_eq!(html.matches("role=\"separator\"").count(), 1, "{html}");
    for expected in [
        "--_table-resize-declared:180px",
        "--_table-resize-declared:120px",
        "--_table-resize-declared:210px",
        "scope=\"col\"",
        "aria-labelledby=\"table-resize-label-",
        "aria-controls=\"people\"",
        "aria-label=\"Resize Person column\"",
        "aria-orientation=\"vertical\"",
        ">Plain</th>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }

    let (_, splitter) = html.split_once("role=\"separator\"").unwrap();
    let (attributes, _) = splitter.split_once('>').unwrap();
    // Dioxus SSR emits numeric attributes without quotes.
    for expected in [
        "tabindex=0",
        "aria-valuemin=85",
        "aria-valuenow=180",
        "aria-valuemax=240",
    ] {
        assert!(
            attributes
                .split_ascii_whitespace()
                .any(|attr| attr == expected),
            "missing {expected}: {attributes}"
        );
    }
}
