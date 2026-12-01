use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::table::{TableData, TableDataRow};
use crate::{Icon, IconSize};

/// Inputs for grouping flat data. Filter, sort, and slice the data before passing it in.
pub struct UseTableGroupedRowsConfig<'a, T> {
    /// Flat rows in display order, before adding group headers.
    pub data: &'a [T],
    /// Column renderers in the same order as the Table header. Only called for visible members.
    pub columns: &'a [&'a dyn Fn(&T) -> Element],
    /// Return the section key for each item.
    pub group_by: &'a dyn Fn(&T) -> String,
    /// The caller's current set of collapsed groups.
    pub collapsed_groups: &'a HashSet<String>,
    /// Request that the caller toggle the given section key.
    pub on_toggle_group: EventHandler<String>,
    /// Optional replacement for the default label and count to the right of the chevron.
    pub render_group_header: Option<GroupHeaderRenderer<'a>>,
    /// Return a unique, nonblank row ID, or omit for a positional fallback.
    pub get_row_key: Option<&'a dyn Fn(&T) -> String>,
    /// Existing sections listed here come first; the rest keep their first-seen order.
    pub group_order: &'a [String],
}

type GroupHeaderRenderer<'a> = &'a dyn Fn(&str, usize, bool) -> Element;

/// Grouped Table inputs, derived from the same controlled state snapshot.
pub struct UseTableGroupedRowsResult {
    /// Visible member rows for the Table's `data` prop. Set its `header` to add column headings.
    pub data: TableData,
    /// Section header plugin for the Table's `grouped` prop.
    pub plugin: TableGroupedRows,
    /// The row-key accessor. Table data mode already reads this ID from each `TableDataRow`.
    pub id_key: fn(&TableDataRow) -> &str,
}

/// Section headers for the matching grouped Table data.
#[derive(Clone, PartialEq)]
pub struct TableGroupedRows {
    sections: Vec<Group>,
    column_count: usize,
    on_toggle_group: EventHandler<String>,
}

#[derive(Clone, PartialEq)]
struct Group {
    key: String,
    count: usize,
    is_collapsed: bool,
    content: Option<Element>,
}

/// Build a section per distinct key. Counts include all supplied members, whether visible or not.
/// For an accumulating page, use a prefix sorted by group first to keep new rows at the bottom.
/// If the full result is available, extend the prefix to the end of its final group for total counts.
pub fn use_table_grouped_rows<T>(
    config: UseTableGroupedRowsConfig<'_, T>,
) -> UseTableGroupedRowsResult {
    let mut members = HashMap::<_, Vec<_>>::new();
    let mut first_seen = Vec::new();
    for item in config.data {
        let key = (config.group_by)(item);
        let group = members.entry(key.clone()).or_insert_with(|| {
            first_seen.push(key);
            Vec::new()
        });
        group.push(item);
    }

    let mut rows = Vec::new();
    let mut sections = Vec::with_capacity(first_seen.len());
    for key in config.group_order.iter().chain(&first_seen) {
        // Removal also ignores absent or repeated keys in the explicit order.
        let Some(items) = members.remove(key) else {
            continue;
        };
        let count = items.len();
        let is_collapsed = config.collapsed_groups.contains(key);
        let content = config
            .render_group_header
            .map(|render| render(key, count, is_collapsed));
        sections.push(Group {
            key: key.clone(),
            count,
            is_collapsed,
            content,
        });
        if !is_collapsed {
            let position = rows.len() + sections.len();
            rows.extend(
                items
                    .into_iter()
                    .enumerate()
                    .map(|(index, item)| TableDataRow {
                        id: config.get_row_key.map_or_else(
                            || (position + index).to_string(),
                            |get_row_key| get_row_key(item),
                        ),
                        cells: config.columns.iter().map(|render| render(item)).collect(),
                    }),
            );
        }
    }

    UseTableGroupedRowsResult {
        data: TableData {
            rows,
            ..TableData::default()
        },
        plugin: TableGroupedRows {
            sections,
            column_count: config.columns.len().clamp(1, 1000),
            on_toggle_group: config.on_toggle_group,
        },
        id_key: |row| &row.id,
    }
}

impl TableGroupedRows {
    pub(in crate::table) fn matches_row_count(&self, count: usize) -> bool {
        self.sections
            .iter()
            .filter(|group| !group.is_collapsed)
            .map(|group| group.count)
            .sum::<usize>()
            == count
    }

    pub(in crate::table) fn with_headers(
        &self,
        mut rows: impl Iterator<Item = Element>,
        extra_column_count: usize,
    ) -> Vec<Element> {
        let mut elements = Vec::new();
        let on_toggle_group = self.on_toggle_group;
        let column_count = (self.column_count + extra_column_count).min(1000);
        for group in &self.sections {
            elements.push(rsx! {
                GroupHeader { key: "group:{group.key}", group: group.clone(), column_count, on_toggle_group }
            });
            if !group.is_collapsed {
                elements.extend(rows.by_ref().take(group.count));
            }
        }
        elements
    }
}

#[component]
fn GroupHeader(
    group: Group,
    column_count: usize,
    on_toggle_group: EventHandler<String>,
) -> Element {
    let Group {
        key,
        count,
        is_collapsed,
        content,
    } = group;
    let label = if is_collapsed {
        use_message(
            "@astryx.tableGroupedRows.expandGroup",
            "Expand group {groupKey}",
        )
    } else {
        use_message(
            "@astryx.tableGroupedRows.collapseGroup",
            "Collapse group {groupKey}",
        )
    }
    .replace("{groupKey}", &key);
    let is_custom = content.is_some();
    let row_key = key.clone();
    let button_key = key.clone();
    rsx! {
        tr {
            class: "astryx-table-grouped-row",
            onclick: move |_| on_toggle_group.call(row_key.clone()),
            td { class: "astryx-table-grouped-row__cell", colspan: column_count,
                span { class: "astryx-table-grouped-row__inner", "data-custom-header": is_custom.then_some(""),
                    button {
                        r#type: "button",
                        class: "astryx-table-grouped-row__disclosure",
                        "aria-label": label,
                        "aria-expanded": if is_collapsed { "false" } else { "true" },
                        onclick: move |event| {
                            event.stop_propagation();
                            on_toggle_group.call(button_key.clone());
                        },
                        Icon { icon: "chevronRight", size: IconSize::Small, class: "astryx-table-grouped-row__chevron" }
                    }
                    if let Some(content) = content {
                        {content}
                    } else {
                        span { class: "astryx-table-grouped-row__label",
                            "{key} "
                            span { class: "astryx-table-grouped-row__count", "({count})" }
                        }
                    }
                }
            }
        }
    }
}
