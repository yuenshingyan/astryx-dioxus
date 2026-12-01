use std::collections::BTreeSet;

use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, CheckboxIndicatorState, CheckboxInput, ElementSize, IndicatorSize,
    SectionVariant, Table, TableBody, TableCell, TableCellScope, TableHeader, TableHeaderCell,
    TableRow, TableSelectionSummary, TableSelectionToolbar,
};

#[path = "use_table_selection_state.rs"]
mod use_table_selection_state;

use self::use_table_selection_state::ControlledSelectionExample;

const REPORT_QUERY: &str = "status=open";
const MATCHING_COUNT: usize = 12;
const PAGE_SIZE: usize = 3;

#[component]
pub(super) fn TableSelectionToolbarExamples() -> Element {
    rsx! {
        section { id: "table-selection-toolbar-examples",
            h2 { "TableSelectionToolbar" }
            LocalBulkActions { is_floating: false }
            LocalBulkActions { is_floating: true }
            MatchingReports {}
            ControlledSelectionExample {}
        }
    }
}

#[component]
fn LocalBulkActions(is_floating: bool) -> Element {
    let mut selected_keys = use_signal(BTreeSet::new);
    let mut result = use_signal(String::new);
    let rows = (1..=if is_floating { 15 } else { 3 }).collect::<Vec<_>>();
    let keys = selected_keys();
    let count = keys.len();
    let (label, region_id, toolbar_id, size, variant) = if is_floating {
        (
            "Table: Floating Bulk Actions",
            "floating-bulk-actions-region",
            "floating-bulk-actions",
            ElementSize::Medium,
            SectionVariant::SECTION,
        )
    } else {
        (
            "Table: Bulk Actions",
            "in-flow-bulk-actions-region",
            "table-bulk-actions",
            ElementSize::Small,
            SectionVariant::MUTED,
        )
    };
    let clear_selection = EventHandler::new(move |()| selected_keys.write().clear());
    let page_rows = rows.clone();

    rsx! {
        h3 { "{label}" }
        div {
            id: region_id,
            style: is_floating.then_some("max-block-size: 16rem; overflow: auto; isolation: isolate; \
                padding-block-start: var(--spacing-4); \
                --bulk-actions-space: calc(var(--size-element-md) + 2 * var(--spacing-2));"),
            if is_floating && count == 0 {
                // Keep the table in place when selection adds or removes the floating bar.
                div { aria_hidden: "true", style: "block-size: var(--bulk-actions-space);" }
            }
            TableSelectionToolbar {
                id: toolbar_id, size, variant,
                style: if is_floating {
                    "position: sticky; inset-block-start: var(--spacing-4); z-index: 1; \
                        block-size: var(--bulk-actions-space); border-radius: var(--radius-element); \
                        box-shadow: var(--shadow-med);"
                } else { "" },
                selection: TableSelectionSummary { selected_count: count, clear_selection },
                start_content: rsx! {
                    if is_floating {
                        Button { label: "Approve", variant: ButtonVariant::Ghost, onclick: move |_| {
                            result.set(format!("Approved {count} reports"));
                            clear_selection.call(());
                        } }
                    } else {
                        Button { label: "Export", variant: ButtonVariant::Ghost, onclick: move |_| {
                            result.set(format!("Exported {count} reports"));
                        } }
                        Button { label: "Delete", variant: ButtonVariant::Ghost, onclick: move |_| {
                            result.set(format!("Deleted {count} reports"));
                            clear_selection.call(());
                        } }
                    }
                },
            }
            ReportSelectionTable {
                rows, selected_keys: keys,
                on_select_row: move |(key, is_selected)| {
                    update_keys(&mut selected_keys.write(), [key], is_selected);
                },
                on_select_page: move |is_selected| {
                    update_keys(&mut selected_keys.write(), page_rows.iter().copied(), is_selected);
                },
            }
        }
        p { role: "status", "{result}" }
    }
}

enum ReportSelection {
    Picked(BTreeSet<usize>),
    AllMatching { excluded: BTreeSet<usize> },
}

impl ReportSelection {
    fn empty() -> Self {
        Self::Picked(BTreeSet::new())
    }

    fn contains(&self, key: &usize) -> bool {
        match self {
            Self::Picked(keys) => keys.contains(key),
            Self::AllMatching { excluded } => !excluded.contains(key),
        }
    }

    fn set_rows(&mut self, rows: impl IntoIterator<Item = usize>, is_selected: bool) {
        match self {
            Self::Picked(keys) => update_keys(keys, rows, is_selected),
            Self::AllMatching { excluded } => update_keys(excluded, rows, !is_selected),
        }
    }

    fn selected_count(&self) -> usize {
        match self {
            Self::Picked(keys) => keys.len(),
            Self::AllMatching { excluded } => MATCHING_COUNT - excluded.len(),
        }
    }

    fn archive_request(&self) -> ArchiveRequest<'_> {
        match self {
            Self::Picked(keys) => ArchiveRequest::Picked(keys),
            Self::AllMatching { excluded } => ArchiveRequest::Matching {
                query: REPORT_QUERY,
                excluded,
            },
        }
    }
}

fn update_keys(
    keys: &mut BTreeSet<usize>,
    rows: impl IntoIterator<Item = usize>,
    should_add: bool,
) {
    if should_add {
        keys.extend(rows);
    } else {
        for key in rows {
            keys.remove(&key);
        }
    }
}

enum ArchiveRequest<'a> {
    Picked(&'a BTreeSet<usize>),
    Matching {
        query: &'a str,
        excluded: &'a BTreeSet<usize>,
    },
}

// Stand-in for the app's server call: show what would be sent without mutating data.
fn mock_archive(request: ArchiveRequest<'_>) -> String {
    match request {
        ArchiveRequest::Picked(keys) => format!("Archive request: selected IDs {keys:?}"),
        ArchiveRequest::Matching { query, excluded } => {
            format!("Archive request: query {query}; excluded IDs {excluded:?}")
        }
    }
}

#[component]
fn MatchingReports() -> Element {
    let mut selection = use_signal(ReportSelection::empty);
    let mut page = use_signal(|| 0);
    let mut archive_result = use_signal(String::new);
    let page_index = page();
    let page_number = page_index + 1;
    let page_count = MATCHING_COUNT.div_ceil(PAGE_SIZE);
    // Simulated server response: the client only constructs the current page's rows.
    let rows = (page_index * PAGE_SIZE + 1..=(page_number * PAGE_SIZE).min(MATCHING_COUNT))
        .collect::<Vec<_>>();
    let (selected_keys, count, is_all_matching) = {
        let current = selection.read();
        let loaded_keys: BTreeSet<_> = rows
            .iter()
            .copied()
            .filter(|key| current.contains(key))
            .collect();
        (
            loaded_keys,
            current.selected_count(),
            matches!(*current, ReportSelection::AllMatching { .. }),
        )
    };
    let is_page_selected = selected_keys.len() == rows.len();
    let page_rows = rows.clone();
    let scope_rows = rows.clone();

    rsx! {
        section { id: "matching-reports-example",
            h3 { "Select every matching row across server pages" }
            p { "Each page loads only its own reports. Archive shows the request it would send to the server." }
            TableSelectionToolbar {
                id: "matching-reports-actions",
                label: "Report bulk actions", clear_label: "Clear report selection",
                size: ElementSize::Large, variant: SectionVariant::TRANSPARENT,
                selection: TableSelectionSummary {
                    selected_count: count,
                    clear_selection: EventHandler::new(move |()| selection.set(ReportSelection::empty())),
                },
                render_selection_label: Callback::new(move |count| {
                    if !is_all_matching {
                        rsx! { "{count} selected" }
                    } else if count == MATCHING_COUNT {
                        rsx! { "All {MATCHING_COUNT} matching selected" }
                    } else {
                        rsx! { "{count} of {MATCHING_COUNT} matching selected" }
                    }
                }),
                start_content: rsx! {
                    Button { id: "archive-matching-reports", label: "Archive", variant: ButtonVariant::Ghost,
                        onclick: move |_| archive_result.set(mock_archive(selection.read().archive_request())),
                    }
                    if is_all_matching || is_page_selected {
                        // One button in both modes, so changing scope does not move focus to Archive.
                        Button {
                            id: "matching-reports-scope", variant: ButtonVariant::Ghost,
                            label: if is_all_matching { "Select only this page".to_owned() } else { format!("Select all {MATCHING_COUNT} matching") },
                            onclick: move |_| {
                                let next = if matches!(*selection.peek(), ReportSelection::AllMatching { .. }) {
                                    ReportSelection::Picked(scope_rows.iter().copied().collect())
                                } else {
                                    ReportSelection::AllMatching { excluded: BTreeSet::new() }
                                };
                                selection.set(next);
                            },
                        }
                    }
                },
            }
            ReportSelectionTable {
                rows, selected_keys,
                on_select_row: move |(key, is_selected)| selection.write().set_rows([key], is_selected),
                on_select_page: move |is_selected| selection.write().set_rows(page_rows.iter().copied(), is_selected),
            }
            Button { id: "matching-reports-prev", label: "Previous page", is_disabled: page_index == 0, onclick: move |_| page -= 1 }
            " Page {page_number} of {page_count} "
            Button { id: "matching-reports-next", label: "Next page", is_disabled: page_number == page_count, onclick: move |_| page += 1 }
            p { id: "matching-reports-request", role: "status", "{archive_result}" }
        }
    }
}

// The current Rust Table takes children, not a selection plugin. Render the
// visible checkboxes as caller-owned cells until the Table plugin is available.
#[component]
fn ReportSelectionTable(
    rows: Vec<usize>,
    selected_keys: BTreeSet<usize>,
    on_select_row: EventHandler<(usize, bool)>,
    on_select_page: EventHandler<bool>,
) -> Element {
    let selected_count = rows
        .iter()
        .filter(|key| selected_keys.contains(*key))
        .count();
    let header_selection = if selected_count == 0 {
        CheckboxIndicatorState::Unchecked
    } else if selected_count == rows.len() {
        CheckboxIndicatorState::Checked
    } else {
        CheckboxIndicatorState::Indeterminate
    };
    rsx! {
        Table { label: "Reports",
            TableHeader {
                TableRow {
                    TableHeaderCell { scope: TableCellScope::Column,
                        CheckboxInput { label: "Select all reports on this page", value: header_selection,
                            size: IndicatorSize::Small, is_label_hidden: true, on_change: on_select_page,
                        }
                    }
                    TableHeaderCell { scope: TableCellScope::Column, "Report" }
                }
            }
            TableBody {
                for key in rows {
                    TableRow { key: "{key}",
                        TableCell {
                            CheckboxInput { label: "Select report {key}",
                                value: if selected_keys.contains(&key) { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                                size: IndicatorSize::Small, is_label_hidden: true,
                                on_change: move |is_selected| on_select_row.call((key, is_selected)),
                            }
                        }
                        TableCell { "Report {key}" }
                    }
                }
            }
        }
    }
}
