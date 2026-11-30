use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Button, CheckboxIndicatorState, CheckboxInput, IndicatorSize, Table, TableBody, TableCell,
    TableCellScope, TableHeader, TableHeaderCell, TableRow, TableSelectionIdKey,
    TableSelectionSummary, TableSelectionToolbar, TableSelectionUpdate,
    UseTableSelectionStateConfig, use_table_selection_state,
};

#[derive(Clone, Copy)]
struct Report {
    name: &'static str,
    is_selectable: bool,
    is_enabled: bool,
}

const REPORTS: [Report; 5] = [
    Report {
        name: "Budget",
        is_selectable: true,
        is_enabled: true,
    },
    Report {
        name: "Forecast",
        is_selectable: true,
        is_enabled: true,
    },
    Report {
        name: "Locked draft",
        is_selectable: true,
        is_enabled: false,
    },
    Report {
        name: "Locked published report",
        is_selectable: true,
        is_enabled: false,
    },
    Report {
        name: "Section summary",
        is_selectable: false,
        is_enabled: true,
    },
];

#[component]
pub(super) fn ControlledSelectionExample() -> Element {
    let mut selected_keys = use_signal(|| HashSet::from(["Locked draft".to_owned()]));
    let mut is_filtered = use_signal(|| false);
    let data = if is_filtered() {
        &REPORTS[..1]
    } else {
        &REPORTS
    };
    let result = use_table_selection_state(UseTableSelectionStateConfig {
        data,
        id_key: TableSelectionIdKey::function(|report: &Report| report.name.to_owned()),
        selected_keys: selected_keys(),
        set_selected_keys: EventHandler::new(move |update: TableSelectionUpdate| {
            update(&mut selected_keys.write());
        }),
        get_is_item_selectable: Some(Box::new(|report| report.is_selectable)),
        get_is_item_enabled: Some(Box::new(|report| report.is_enabled)),
    });
    let result = match result {
        Ok(result) => result,
        Err(err) => return rsx! { p { role: "alert", "{err}" } },
    };
    let config = Rc::new(result.selection_config);
    let all_value = if config.get_is_all_selected() {
        CheckboxIndicatorState::Checked
    } else if config.get_is_indeterminate() {
        CheckboxIndicatorState::Indeterminate
    } else {
        CheckboxIndicatorState::Unchecked
    };
    let all_config = Rc::clone(&config);
    let summary = TableSelectionSummary::from(result.selection_state);

    rsx! {
        section { id: "controlled-table-selection-example",
            h3 { "useTableSelectionState — Controlled Selection" }
            p { "Select all changes only enabled, selectable reports in the current view. Clear removes every selected report." }
            Button { id: "controlled-selection-filter", label: if is_filtered() { "Show all reports" } else { "Show Budget only" },
                onclick: move |_| is_filtered.toggle(),
            }
            TableSelectionToolbar { id: "controlled-selection-toolbar", selection: summary }
            Table { label: "Controlled report selection",
                TableHeader {
                    TableRow {
                        TableHeaderCell { scope: TableCellScope::Column,
                            CheckboxInput { label: "Select all visible reports", value: all_value,
                                size: IndicatorSize::Small, is_label_hidden: true,
                                on_change: move |is_selected| all_config.on_select_all(is_selected),
                            }
                        }
                        TableHeaderCell { scope: TableCellScope::Column, "Report" }
                    }
                }
                TableBody {
                    for report in data.iter().copied() {
                        TableRow { key: "{report.name}",
                            TableCell {
                                if config.get_is_item_selectable(&report) {
                                    {
                                        let row_config = Rc::clone(&config);
                                        let value = if config.get_is_item_selected(&report) {
                                            CheckboxIndicatorState::Checked
                                        } else {
                                            CheckboxIndicatorState::Unchecked
                                        };
                                        rsx! {
                                            CheckboxInput { label: "Select {report.name}", value,
                                                size: IndicatorSize::Small, is_label_hidden: true,
                                                is_disabled: !config.get_is_item_enabled(&report),
                                                on_change: move |is_selected| row_config.on_select_item(&report, is_selected),
                                            }
                                        }
                                    }
                                }
                            }
                            TableCell { "{report.name}" }
                        }
                    }
                }
            }
        }
    }
}
