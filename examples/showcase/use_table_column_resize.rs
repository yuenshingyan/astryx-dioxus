use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableColumnWidth, TableData, TableDataRow, TableHeader, TableHeaderCell,
    TableResizeColumn, TableResizeWidths, TableRow, UseTableColumnResizeConfig,
    use_table_column_resize,
};

const PEOPLE: [(&str, &str, &str); 5] = [
    ("Alice Johnson", "alice@example.com", "Engineer"),
    ("Bob Smith", "bob@example.com", "Designer"),
    ("Charlie Brown", "charlie@example.com", "PM"),
    ("Diana Prince", "diana@example.com", "Engineer"),
    ("Eve Davis", "eve@example.com", "Analyst"),
];

#[component]
pub(super) fn ColumnResizeHookUsage() -> Element {
    rsx! {
        section { id: "column-resize-examples", style: "max-inline-size:640px",
            h3 { "useTableColumnResize — Draggable Columns" }
            p { "Drag a header border, or focus one and use the arrow keys. Press Enter to keep keyboard changes or Escape to cancel." }
            ResizeDemo { is_rtl: false }
            h3 { "Resize limits (right-to-left)" }
            ResizeDemo { is_rtl: true }
        }
    }
}

#[component]
fn ResizeDemo(is_rtl: bool) -> Element {
    let mut widths = use_signal(|| {
        if is_rtl {
            TableResizeWidths::from([("name".into(), 160.0)])
        } else {
            TableResizeWidths::new()
        }
    });
    let mut last = use_signal(TableResizeWidths::new);
    let on_resize = use_callback(move |updates: TableResizeWidths| {
        widths
            .write()
            .extend(updates.iter().map(|(key, &width)| (key.clone(), width)));
        last.set(updates);
    });
    let columns = [
        ("name", is_rtl.then_some(TableColumnWidth::Pixel(140.0))),
        (
            "email",
            Some(TableColumnWidth::Proportional {
                weight: 2.0,
                min_width: None,
            }),
        ),
        ("role", (!is_rtl).then_some(TableColumnWidth::Pixel(120.0))),
    ]
    .into_iter()
    .map(|(key, width)| TableResizeColumn {
        key: key.into(),
        width,
        is_resizable: true,
        label: None,
    })
    .collect();
    let column_resize = use_table_column_resize(UseTableColumnResizeConfig {
        column_widths: widths(),
        on_column_resize_end: Some(on_resize),
        min_width: is_rtl.then_some(100.0),
        max_width: is_rtl.then_some(230.0),
        columns,
    });
    let data = TableData {
        header: Some(rsx! {
            TableHeader { TableRow {
                for (key, label) in [("name", "Name"), ("email", "Email"), ("role", "Role")] {
                    TableHeaderCell { key: "{key}", "data-column-key": key, scope: TableCellScope::Column, "{label}" }
                }
            } }
        }),
        rows: PEOPLE
            .iter()
            .enumerate()
            .map(|(index, &(name, email, role))| TableDataRow {
                id: index.to_string(),
                cells: vec![rsx! { "{name}" }, rsx! { "{email}" }, rsx! { "{role}" }],
            })
            .collect(),
        body_modifier: None,
    };
    let id = if is_rtl {
        "column-resize-rtl"
    } else {
        "column-resize-demo"
    };
    let direction = if is_rtl { "rtl" } else { "ltr" };
    let updates = last
        .read()
        .iter()
        .map(|(key, width)| format!("{key}: {width:.2}"))
        .collect::<Vec<_>>()
        .join(", ");
    rsx! {
        div { id, dir: direction,
            Table { label: "Team members", data, column_resize, has_hover: true }
            output { "{updates}" }
        }
    }
}
