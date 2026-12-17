use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableRowStatus, TableRowStatusColor, TableRowStatusGetter, TableSemanticRowStatus,
    UseTableRowStatusConfig, use_table_row_status,
};

#[path = "use_table_row_status_cases.rs"]
mod cases;
use cases::{LiveRowStatus, RowStatusMatrix};
#[path = "use_table_row_status_theme.rs"]
mod theme_cases;
use theme_cases::ThemedRowStatusExamples;

#[derive(Clone, Copy)]
enum JobState {
    Failed,
    Running,
    Queued,
    Succeeded,
    NeedsAttention,
}

impl JobState {
    fn display(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Running => "running",
            Self::Queued => "queued",
            Self::Succeeded => "succeeded",
            Self::NeedsAttention => "needsAttention",
        }
    }

    fn marker(self) -> TableRowStatus {
        let status = match self {
            Self::Failed => TableSemanticRowStatus::Error,
            Self::Succeeded => TableSemanticRowStatus::Success,
            Self::NeedsAttention => TableSemanticRowStatus::Warning,
            Self::Running => {
                return TableRowStatus::Custom {
                    color: TableRowStatusColor::Warning,
                    icon: Some("clock".to_owned()),
                    label: "Running".to_owned(),
                };
            }
            Self::Queued => {
                return TableRowStatus::Custom {
                    color: TableRowStatusColor::Gray,
                    icon: None,
                    label: "Queued".to_owned(),
                };
            }
        };
        let label = match status {
            TableSemanticRowStatus::Error => "Failed",
            TableSemanticRowStatus::Success => "Succeeded",
            TableSemanticRowStatus::Warning => "Needs attention",
        };
        TableRowStatus::Semantic {
            status,
            label: label.to_owned(),
        }
    }
}

const JOBS: [(&str, &str, &str, JobState); 6] = [
    ("j1", "build-core", "Ava", JobState::Failed),
    ("j2", "lint", "Liam", JobState::Running),
    ("j3", "unit-tests", "Zoe", JobState::Succeeded),
    ("j4", "docsite-deploy", "Max", JobState::Queued),
    ("j5", "smoke-test", "Mia", JobState::Succeeded),
    ("j6", "snapshot-review", "Noah", JobState::NeedsAttention),
];

#[component]
pub(super) fn TableRowStatusTable(#[props(default)] has_diagnostics: bool) -> Element {
    // Avoid mounting dozens of unused Tooltip controllers in the full showcase.
    let mut is_matrix_open = use_signal(|| false);
    let get_status = use_hook(|| -> TableRowStatusGetter {
        Rc::new(|row| {
            JOBS.iter()
                .find(|(id, ..)| *id == row.id.as_str())
                .map(|(_, _, _, state)| state.marker())
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        header: Some(rsx! {
            TableHeader {
                TableRow {
                    TableHeaderCell { scope: TableCellScope::Column, "Job" }
                    TableHeaderCell { scope: TableCellScope::Column, style: "width:120px", "Owner" }
                    TableHeaderCell { scope: TableCellScope::Column, style: "width:120px", "State" }
                }
            }
        }),
        rows: JOBS
            .into_iter()
            .map(|(id, job, owner, state)| {
                let state = state.display();
                TableDataRow {
                    id: id.to_owned(),
                    cells: vec![rsx! { "{job}" }, rsx! { "{owner}" }, rsx! { "{state}" }],
                }
            })
            .collect(),
        body_modifier: None,
    };
    rsx! {
        h3 { "useTableRowStatus - Semantic and Custom Markers" }
        Table { id: "table-row-status-jobs", label: "Jobs", data, row_status, has_hover: true }
        CustomStatusPaint {}
        details { id: "row-status-matrix-disclosure",
            summary { onclick: move |_| is_matrix_open.toggle(), "Row status marker matrix" }
            if is_matrix_open() { RowStatusMatrix {} ThemedRowStatusExamples {} }
        }
        if has_diagnostics { LiveRowStatus {} }
    }
}

#[component]
fn CustomStatusPaint() -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter {
        Rc::new(|row| {
            let (color, icon, label) = match row.id.as_str() {
                "reviewed" => (
                    TableRowStatusColor::Css("rgb(98, 43, 129)".to_owned()),
                    Some("check".to_owned()),
                    "Reviewed",
                ),
                "waiting" => (TableRowStatusColor::Warning, None, "Awaiting review"),
                _ => return None,
            };
            Some(TableRowStatus::Custom {
                color,
                icon,
                label: label.to_owned(),
            })
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        header: Some(
            rsx! { TableHeader { TableRow { TableHeaderCell { scope: TableCellScope::Column, "Pull request" } } } },
        ),
        rows: [("reviewed", "#101"), ("waiting", "#102"), ("draft", "#103")]
            .into_iter()
            .map(|(id, name)| TableDataRow {
                id: id.to_owned(),
                cells: vec![rsx! { "{name}" }],
            })
            .collect(),
        body_modifier: None,
    };
    rsx! {
        h4 { "Custom CSS paint and empty status" }
        Table { id: "table-row-status-custom-paint", label: "Pull request status", data, row_status }
    }
}
