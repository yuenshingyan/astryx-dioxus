use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    UseTableStickyColumnsConfig, use_table_sticky_columns,
};

const COLUMNS: [(&str, &str, u16); 7] = [
    ("name", "Name", 180),
    ("email", "Email", 220),
    ("team", "Team", 180),
    ("role", "Role", 200),
    ("location", "Location", 160),
    ("start_date", "Start date", 140),
    ("status", "Status", 140),
];
const EMPLOYEES: [[&str; 7]; 5] = [
    [
        "Alice Johnson",
        "alice@example.com",
        "Design Systems",
        "Staff Engineer",
        "San Francisco",
        "2019-03-12",
        "Active",
    ],
    [
        "Bob Smith",
        "bob@example.com",
        "Design Systems",
        "Senior Designer",
        "New York",
        "2020-07-01",
        "Active",
    ],
    [
        "Charlie Brown",
        "charlie@example.com",
        "Platform",
        "Engineering Manager",
        "London",
        "2017-11-20",
        "On leave",
    ],
    [
        "Diana Prince",
        "diana@example.com",
        "Platform",
        "Staff Engineer",
        "Remote",
        "2021-01-15",
        "Active",
    ],
    [
        "Eve Davis",
        "eve@example.com",
        "Growth",
        "Product Engineer",
        "Berlin",
        "2022-05-30",
        "Active",
    ],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pins {
    Both,
    Start,
    End,
    None,
}

#[component]
pub(super) fn StickyColumnsHookUsage() -> Element {
    let mut pins = use_signal(|| Pins::Both);
    let (start, end): (&[&str], &[&str]) = match pins() {
        Pins::Both => (&["name"], &["status"]),
        Pins::Start => (&["team", "name"], &[]),
        Pins::End => (&[], &["status", "location"]),
        Pins::None => (&[], &[]),
    };
    let sticky_columns = use_table_sticky_columns(UseTableStickyColumnsConfig {
        start_keys: start.iter().map(|key| (*key).to_owned()).collect(),
        end_keys: end.iter().map(|key| (*key).to_owned()).collect(),
    });
    let data = TableData {
        header: Some(rsx! {
            TableHeader {
                TableRow {
                    for (key, heading, width) in COLUMNS {
                        TableHeaderCell {
                            key: "{key}", scope: TableCellScope::Column, "data-column-key": key,
                            style: "width:{width}px;max-width:none;", "{heading}"
                        }
                    }
                }
            }
        }),
        rows: EMPLOYEES
            .iter()
            .enumerate()
            .map(|(index, values)| TableDataRow {
                id: index.to_string(),
                cells: values.iter().map(|&value| rsx! { "{value}" }).collect(),
            })
            .collect(),
        ..Default::default()
    };
    rsx! {
        section {
            h3 { "useTableStickyColumns — Pinned Columns" }
            p { "Scroll to see the pinned columns stay in view." }
            for (mode, label) in [(Pins::Both, "Pin both edges"), (Pins::Start, "Pin start only"), (Pins::End, "Pin end only"), (Pins::None, "Clear pins")] {
                button {
                    key: "{label}", r#type: "button", "aria-pressed": pins() == mode,
                    onclick: move |_| pins.set(mode), "{label}"
                }
            }
            div {
                id: "sticky-columns-example", style: "width:560px;max-width:100%",
                Table {
                    id: "table-sticky-columns", label: "Employees with pinned columns",
                    style: "table-layout:fixed;min-width:1220px;", has_hover: true,
                    data, sticky_columns,
                }
            }
        }
    }
}
