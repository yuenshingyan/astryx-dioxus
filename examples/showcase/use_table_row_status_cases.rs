use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    InternationalizationProvider, Table, TableData, TableDataRow, TableHeader, TableHeaderCell,
    TableRow, TableRowStatus, TableRowStatusColor, TableRowStatusGetter, TableSemanticRowStatus,
    UseTableRowIndexConfig, UseTableRowStatusConfig, use_table_row_index, use_table_row_status,
};

const PAINTS: [(TableRowStatusColor, &str); 10] = [
    (TableRowStatusColor::Accent, "accent"),
    (TableRowStatusColor::Success, "success"),
    (TableRowStatusColor::Error, "error"),
    (TableRowStatusColor::Warning, "warning"),
    (TableRowStatusColor::Red, "red"),
    (TableRowStatusColor::Orange, "orange"),
    (TableRowStatusColor::Green, "green"),
    (TableRowStatusColor::Yellow, "yellow"),
    (TableRowStatusColor::Blue, "blue"),
    (TableRowStatusColor::Gray, "gray"),
];

const ICONS: [&str; 29] = [
    "close",
    "chevronDown",
    "chevronLeft",
    "chevronRight",
    "chevronsLeft",
    "chevronsRight",
    "check",
    "success",
    "error",
    "warning",
    "info",
    "calendar",
    "clock",
    "externalLink",
    "menu",
    "moreHorizontal",
    "search",
    "upload",
    "arrowUp",
    "arrowDown",
    "arrowsUpDown",
    "funnel",
    "eyeSlash",
    "viewColumns",
    "copy",
    "checkDouble",
    "wrench",
    "stop",
    "microphone",
];

fn matrix_cases() -> Vec<(String, Option<TableRowStatus>)> {
    let mut cases = Vec::new();
    for (color, name) in PAINTS {
        for icon in [None, Some("clock".to_owned())] {
            let label = format!("{name} {}", if icon.is_some() { "icon" } else { "dot" });
            cases.push((
                label.clone(),
                Some(TableRowStatus::Custom {
                    color: color.clone(),
                    icon,
                    label,
                }),
            ));
        }
    }
    for (status, name) in [
        (TableSemanticRowStatus::Success, "success"),
        (TableSemanticRowStatus::Warning, "warning"),
        (TableSemanticRowStatus::Error, "error"),
    ] {
        let label = format!("semantic {name}");
        cases.push((
            label.clone(),
            Some(TableRowStatus::Semantic { status, label }),
        ));
    }
    for paint in ["rgb(98, 43, 129)", "var(--project-status-paint)"] {
        for icon in [None, Some("check".to_owned())] {
            let label = format!("{paint} {}", if icon.is_some() { "icon" } else { "dot" });
            cases.push((
                label.clone(),
                Some(TableRowStatus::Custom {
                    color: TableRowStatusColor::Css(paint.into()),
                    icon,
                    label,
                }),
            ));
        }
    }
    for icon in ICONS {
        let label = format!("glyph {icon}");
        cases.push((
            label.clone(),
            Some(TableRowStatus::Custom {
                color: TableRowStatusColor::Blue,
                icon: Some(icon.into()),
                label,
            }),
        ));
    }
    cases.push(("Empty".into(), None));
    cases.push((
        "Blank label".into(),
        Some(TableRowStatus::Semantic {
            status: TableSemanticRowStatus::Success,
            label: "  ".into(),
        }),
    ));
    for (name, label) in [
        ("Empty semantic label", ""),
        ("Empty custom label", ""),
        ("Blank custom label", "  "),
    ] {
        let status = if name == "Empty semantic label" {
            TableRowStatus::Semantic {
                status: TableSemanticRowStatus::Success,
                label: label.into(),
            }
        } else {
            TableRowStatus::Custom {
                color: TableRowStatusColor::Blue,
                icon: Some("check".into()),
                label: label.into(),
            }
        };
        cases.push((name.into(), Some(status)));
    }
    cases
}

#[component]
pub(super) fn RowStatusMatrix() -> Element {
    let cases = use_hook(|| Rc::new(matrix_cases()));
    let get_status = use_hook({
        let cases = Rc::clone(&cases);
        move || -> TableRowStatusGetter {
            Rc::new(move |row| {
                cases
                    .iter()
                    .find(|(id, _)| id == &row.id)
                    .and_then(|(_, status)| status.clone())
            })
        }
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        header: Some(rsx! { TableHeader { TableRow { TableHeaderCell { "Case" } } } }),
        rows: cases
            .iter()
            .map(|(id, _)| TableDataRow {
                id: id.clone(),
                cells: vec![rsx! { "{id}" }],
            })
            .collect(),
        ..TableData::default()
    };
    rsx! { Table { id: "row-status-matrix", label: "Row status contract matrix", data, row_status, style: "--project-status-paint:rgb(7, 19, 31)" } }
}

#[derive(Clone, Copy)]
enum LiveStatus {
    Semantic,
    Icon,
    Dot,
    Empty,
    Blank,
}

#[component]
pub(super) fn LiveRowStatus() -> Element {
    let mut status = use_signal(|| LiveStatus::Semantic);
    let mut has_alternate_getter = use_signal(|| false);
    let mut has_status = use_signal(|| true);
    let mut is_selected = use_signal(|| false);
    let mut is_reversed = use_signal(|| false);
    let mut is_french = use_signal(|| false);
    let mut is_new_label = use_signal(|| false);
    let calls = use_hook(|| Rc::new(Cell::new(0_u32)));
    let mut observed_calls = use_signal(|| 0_u32);
    let getter = |is_alternate| {
        let calls = Rc::clone(&calls);
        Rc::new(move |row: &TableDataRow| {
            calls.set(calls.get().saturating_add(1));
            if row.id != "active" {
                return None;
            }
            let prefix = if is_alternate { "Alternate " } else { "" };
            let label = if is_new_label() {
                "Changed label"
            } else {
                "Live outcome"
            };
            let label = format!("{prefix}{label}");
            match status() {
                LiveStatus::Semantic => Some(TableRowStatus::Semantic {
                    status: TableSemanticRowStatus::Success,
                    label,
                }),
                LiveStatus::Icon => Some(TableRowStatus::Custom {
                    color: TableRowStatusColor::Css("var(--project-live-paint)".into()),
                    icon: Some("clock".into()),
                    label,
                }),
                LiveStatus::Dot => Some(TableRowStatus::Custom {
                    color: TableRowStatusColor::Warning,
                    icon: None,
                    label,
                }),
                LiveStatus::Empty => None,
                LiveStatus::Blank => Some(TableRowStatus::Semantic {
                    status: TableSemanticRowStatus::Error,
                    label: "  ".into(),
                }),
            }
        }) as TableRowStatusGetter
    };
    let first_getter = use_hook(|| getter(false));
    let alternate_getter = use_hook(|| getter(true));
    let get_status = if has_alternate_getter() {
        alternate_getter
    } else {
        first_getter
    };
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let initial_plugin = use_hook(|| row_status.clone());
    let has_initial_getter = initial_plugin == row_status;
    let row_index = use_table_row_index(UseTableRowIndexConfig::default());
    let mut rows = vec![
        TableDataRow {
            id: "active".into(),
            cells: vec![
                rsx! { input { r#type: "checkbox", "aria-label": "Select live row", checked: is_selected(), onchange: move |event| is_selected.set(event.checked()) } },
                rsx! { "Live row" },
            ],
        },
        TableDataRow {
            id: "empty".into(),
            cells: vec![rsx! { "" }, rsx! { "Empty row" }],
        },
    ];
    if is_reversed() {
        rows.reverse();
    }
    let data = TableData {
        rows,
        header: Some(
            rsx! { TableHeader { TableRow { TableHeaderCell { "Selection" } TableHeaderCell { "Name" } } } },
        ),
        ..TableData::default()
    };
    let messages = [(
        "fr".into(),
        [(
            "@astryx.table.rowStatus.columnHeader".into(),
            "État de la ligne".into(),
        )]
        .into(),
    )]
    .into();
    rsx! {
        section { id: "row-status-live",
            div {
                button { id: "row-status-semantic", onclick: move |_| status.set(LiveStatus::Semantic), "Semantic" }
                button { id: "row-status-icon", onclick: move |_| status.set(LiveStatus::Icon), "Raw paint icon" }
                button { id: "row-status-dot", onclick: move |_| status.set(LiveStatus::Dot), "Named paint dot" }
                button { id: "row-status-empty", onclick: move |_| status.set(LiveStatus::Empty), "No status" }
                button { id: "row-status-blank", onclick: move |_| status.set(LiveStatus::Blank), "Invalid blank label" }
                button { id: "row-status-getter", onclick: move |_| has_alternate_getter.toggle(), "Replace getter allocation" }
                button { id: "row-status-toggle", onclick: move |_| has_status.toggle(), "Toggle status column" }
                button { id: "row-status-reverse", onclick: move |_| is_reversed.toggle(), "Reverse caller rows" }
                button { id: "row-status-language", onclick: move |_| is_french.toggle(), "Toggle header language" }
                button { id: "row-status-label", onclick: move |_| is_new_label.toggle(), "Change label" }
                button { id: "row-status-calls", onclick: move |_| observed_calls.set(calls.get()), "Read getter calls" }
            }
            output { id: "row-status-observed", "data-initial-getter": has_initial_getter.to_string(), "data-selected": is_selected().to_string(), "{observed_calls()}" }
            InternationalizationProvider { locale: if is_french() { "fr" } else { "en-US" }, messages,
                Table { id: "row-status-live-table", label: "Live status rows", data, row_index, row_status: has_status().then_some(row_status), style: "--project-live-paint:rgb(37, 59, 83)" }
            }
        }
    }
}
