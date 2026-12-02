use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableCellScope, TableColumnWidth, TableHeader, TableHeaderCell, TableResizeColumn,
    TableResizeWidths, TableRow, UseTableColumnResizeConfig, use_table_column_resize,
};

#[component]
fn Fixture(min_width: Option<f64>) -> Element {
    let columns = [
        ("name", None, true),
        ("role", Some(TableColumnWidth::Pixel(120.0)), false),
        ("status", Some(TableColumnWidth::Pixel(127.75)), false),
        (
            "team",
            Some(TableColumnWidth::Proportional {
                weight: 2.0,
                min_width: Some(130.5),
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
        column_widths: TableResizeWidths::from([
            ("name".into(), 180.0),
            ("role".into(), 145.5),
            ("team".into(), 210.0),
        ]),
        on_column_resize_end: None,
        min_width,
        max_width: Some(240.0),
    });
    rsx! {
        Table { column_resize: plugin,
            TableHeader { TableRow {
                TableHeaderCell { id: "people", "data-column-key": "name", scope: TableCellScope::Column, "Name" }
                TableHeaderCell { "data-column-key": "role", "Role" }
                TableHeaderCell { "data-column-key": "status", "Status" }
                TableHeaderCell { "data-column-key": "team", "Team" }
            } }
        }
        Table { TableHeader { TableRow { TableHeaderCell { "data-column-key": "name", "Plain" } } } }
    }
}

fn header<'a>(html: &'a str, key: &str) -> &'a str {
    let column_key = format!("data-column-key=\"{key}\"");
    html.split("<th ")
        .filter_map(|segment| segment.split_once("</th>"))
        .map(|(cell, _)| cell)
        .find(|cell| cell.contains(&column_key))
        .unwrap_or_else(|| panic!("missing header {key}: {html}"))
}

#[test]
fn numeric_column_minima_apply_without_a_global_override() {
    let html = render_element(rsx! { Fixture {} });
    for (key, min) in [
        ("name", 60.0),
        ("role", 120.0),
        ("status", 127.75),
        ("team", 130.5),
    ] {
        let cell = header(&html, key);
        let (attributes, _) = cell.split_once('>').unwrap();
        assert!(
            attributes.split_ascii_whitespace().any(|attr| attr
                .strip_prefix("data-resize-min=")
                .and_then(|value| value.trim_matches('"').parse::<f64>().ok())
                == Some(min)),
            "wrong minimum for {key}: {attributes}"
        );
    }
}

#[test]
fn renders_controlled_pixels_and_a_separately_named_splitter_only_for_eligible_headers() {
    let html = render_element(rsx! { Fixture { min_width: 85.0 } });
    assert_eq!(html.matches("role=\"separator\"").count(), 1, "{html}");
    for (key, width) in [
        ("name", 180.0),
        ("role", 145.5),
        ("status", 127.75),
        ("team", 210.0),
    ] {
        let cell = header(&html, key);
        assert!(
            cell.contains(&format!("--_table-resize-declared:{width}px")),
            "{cell}"
        );
    }
    let name = header(&html, "name");
    for expected in [
        "scope=\"col\"",
        "aria-labelledby=\"table-resize-label-",
        "aria-controls=\"people\"",
        "aria-label=\"Resize Person column\"",
        "aria-orientation=\"vertical\"",
    ] {
        assert!(name.contains(expected), "missing {expected}: {name}");
    }
    assert!(html.contains(">Plain</th>"));

    let (_, splitter) = name.split_once("role=\"separator\"").unwrap();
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
