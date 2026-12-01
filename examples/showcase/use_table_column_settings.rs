use dioxus::prelude::*;

use astryx_dioxus::{
    ColumnSettingsOption, MultiSelector, SpacingStep, Table, TableBody, TableCell, TableCellScope,
    TableHeader, TableHeaderCell, TableRow, Text, TextType, Toolbar, UseTableColumnSettingsConfig,
    VStack, use_table_column_settings,
};

const COLUMNS: [(&str, &str, u32); 5] = [
    ("name", "Name", 1),
    ("email", "Email", 2),
    ("role", "Role", 1),
    ("department", "Department", 1),
    ("status", "Status", 1),
];

const USERS: [(&str, [&str; COLUMNS.len()]); 5] = [
    (
        "1",
        [
            "Alice Johnson",
            "alice@example.com",
            "Engineer",
            "Platform",
            "Active",
        ],
    ),
    (
        "2",
        [
            "Bob Smith",
            "bob@example.com",
            "Designer",
            "Product",
            "Active",
        ],
    ),
    (
        "3",
        [
            "Charlie Brown",
            "charlie@example.com",
            "Manager",
            "Platform",
            "Away",
        ],
    ),
    (
        "4",
        [
            "Diana Prince",
            "diana@example.com",
            "Engineer",
            "Infra",
            "Active",
        ],
    ),
    (
        "5",
        [
            "Eve Davis",
            "eve@example.com",
            "Admin",
            "Operations",
            "Inactive",
        ],
    ),
];

#[component]
pub(super) fn TableColumnSettingsTable() -> Element {
    let mut active_keys = use_signal(|| COLUMNS.map(|(key, ..)| key.to_owned()).to_vec());
    let on_change = use_callback(move |keys| active_keys.set(keys));
    let settings = use_table_column_settings(UseTableColumnSettingsConfig {
        columns: COLUMNS
            .map(|(key, label, _)| ColumnSettingsOption {
                is_always_visible: key == "name",
                ..ColumnSettingsOption::new(key, label)
            })
            .to_vec(),
        active_column_keys: active_keys(),
        on_change_active_column_keys: on_change,
        default_column_keys: None,
    });
    let indexed = COLUMNS.iter().enumerate().collect::<Vec<_>>();
    let visible = settings.filter_columns(&indexed, |(_, (key, ..))| key);
    let total_weight: u32 = visible.iter().map(|(_, (_, _, weight))| weight).sum();
    let options = settings.multi_selector_options();
    let value = settings.active_column_keys().to_vec();

    rsx! {
        h3 { "Table — Column Settings" }
        VStack { id: "table-column-settings", gap: SpacingStep::Three, style: "inline-size:100%",
            Toolbar { label: "Table actions",
                start_content: rsx! { Text { text_type: TextType::LABEL, "Team" } },
                end_content: rsx! {
                    MultiSelector { label: "Columns", options, value,
                        on_change: move |keys| settings.set_active_column_keys(keys),
                    }
                },
            }
            Table { label: "Team columns", has_hover: true,
                TableHeader { TableRow {
                    for &(_, &(key, label, weight)) in visible.iter().copied() {
                        TableHeaderCell { key: "{key}", scope: TableCellScope::Column,
                            style: format!("width:{}%", 100.0 * f64::from(weight) / f64::from(total_weight)), "{label}"
                        }
                    }
                } }
                TableBody {
                    for (id, cells) in USERS {
                        TableRow { key: "{id}",
                            for &(index, &(key, _, _)) in visible.iter().copied() {
                                TableCell { key: "{key}", {cells[index]} }
                            }
                        }
                    }
                }
            }
        }
    }
}
