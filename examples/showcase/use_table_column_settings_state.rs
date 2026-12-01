use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, CheckboxIndicatorState, CheckboxInput, ColumnSettingsOption,
    HStack, Popover, SpacingStep, StackMainAlignment, Table, TableBody, TableCell, TableCellScope,
    TableHeader, TableHeaderCell, TableRow, UseTableColumnSettingsStateConfig, VStack,
    use_table_column_settings, use_table_column_settings_state,
};

const COLUMNS: [(&str, &str); 3] = [("name", "Name"), ("email", "Email"), ("role", "Role")];
const MEMBERS: [(&str, [&str; COLUMNS.len()]); 3] = [
    ("1", ["Alice", "alice@example.com", "Engineer"]),
    ("2", ["Bob", "bob@example.com", "Designer"]),
    ("3", ["Charlie", "charlie@example.com", "Manager"]),
];

#[component]
pub(super) fn ColumnVisibilityPicker() -> Element {
    let default_keys = use_hook(|| COLUMNS.map(|(key, _)| key.to_owned()).to_vec());
    let mut active_keys = use_signal(|| default_keys.clone());
    let state = use_table_column_settings_state(UseTableColumnSettingsStateConfig {
        columns: COLUMNS
            .map(|(key, label)| ColumnSettingsOption {
                is_always_visible: key == "name",
                ..ColumnSettingsOption::new(key, label)
            })
            .to_vec(),
        active_column_keys: active_keys(),
        on_change_active_column_keys: use_callback(move |keys| active_keys.set(keys)),
        default_column_keys: Some(default_keys),
    });
    let settings = use_table_column_settings(state.column_settings_config().clone());
    let indexed = COLUMNS.iter().enumerate().collect::<Vec<_>>();
    let visible = settings.filter_columns(&indexed, |(_, (key, _))| key);
    let toggle_column = {
        let state = state.clone();
        use_callback(move |key: &'static str| state.toggle_column(key))
    };

    rsx! {
        h3 { "useTableColumnSettingsState — Column Visibility Picker" }
        VStack { id: "table-column-visibility-picker", gap: SpacingStep::Three,
            HStack { h_align: StackMainAlignment::Start,
                Popover { label: "Column settings", width: Some(200.into()),
                    content: rsx! {
                        VStack { gap: SpacingStep::Two,
                            for (key, label) in COLUMNS {
                                CheckboxInput { key: "{key}", id: "column-visibility-{key}", label,
                                    value: if state.is_column_active(key) { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                                    is_disabled: !state.is_column_toggleable(key),
                                    on_change: move |_| toggle_column.call(key),
                                }
                            }
                            Button { label: "Reset", size: ButtonSize::Small, variant: ButtonVariant::Secondary,
                                onclick: move |_| state.reset_to_default(),
                            }
                        }
                    },
                    Button { label: "Columns", size: ButtonSize::Small }
                }
            }
            Table { label: "Team members",
                TableHeader { TableRow {
                    for &(_, &(key, label)) in visible.iter().copied() {
                        TableHeaderCell { key: "{key}", scope: TableCellScope::Column, "{label}" }
                    }
                } }
                TableBody {
                    for (id, cells) in MEMBERS {
                        TableRow { key: "{id}",
                            for &(index, &(key, _)) in visible.iter().copied() {
                                TableCell { key: "{key}", {cells[index]} }
                            }
                        }
                    }
                }
            }
        }
    }
}
