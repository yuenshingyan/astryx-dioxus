use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::{Icon, IconSize, TableCellScope, TableHeaderCell};

/// Sort direction for one key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableSortDirection {
    /// Lowest values first.
    Ascending,
    /// Highest values first.
    Descending,
}

impl TableSortDirection {
    /// The HTML and upstream spelling of this direction.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }
}

/// One column or derived key in an ordered sort.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSortEntry {
    /// The sortable key, which can differ from the display column.
    pub sort_key: String,
    /// Direction of this key's comparison.
    pub direction: TableSortDirection,
}

/// Primary key first, then tiebreakers. Empty means unsorted.
pub type TableSortState = Vec<TableSortEntry>;

/// Controlled header behavior, independent of where the rows are sorted.
#[derive(Clone, PartialEq)]
pub struct UseTableSortableConfig {
    /// Current ordered sort.
    pub sort: TableSortState,
    /// Reports the requested sort; the caller decides whether to accept it.
    pub on_sort_change: EventHandler<TableSortState>,
    /// Set to `true` to cycle through unsorted. The bare behavior defaults to `false`.
    pub allow_unsorted_state: bool,
    /// Set to `true` to append or step tiebreakers with Shift. Defaults to `false`.
    pub is_multi_sort_enabled: bool,
}

impl UseTableSortableConfig {
    /// Create bare behavior with both optional modes off.
    pub fn new(sort: TableSortState, on_sort_change: EventHandler<TableSortState>) -> Self {
        Self {
            sort,
            on_sort_change,
            allow_unsorted_state: false,
            is_multi_sort_enabled: false,
        }
    }
}

/// Sort behavior for caller-owned Table headers. Does not read or sort rows.
#[derive(Clone, PartialEq)]
pub struct TableSortable(UseTableSortableConfig);

impl TableSortable {
    /// Report the next sort for a header activation. Blank keys are ignored.
    pub fn request_sort(&self, sort_key: &str, is_shift_pressed: bool) {
        if sort_key.trim().is_empty() {
            return;
        }
        let config = &self.0;
        let index = config
            .sort
            .iter()
            .position(|entry| entry.sort_key == sort_key);
        let direction = match index.map(|index| config.sort[index].direction) {
            None => Some(TableSortDirection::Ascending),
            Some(TableSortDirection::Ascending) => Some(TableSortDirection::Descending),
            Some(TableSortDirection::Descending) if config.allow_unsorted_state => None,
            Some(TableSortDirection::Descending) => Some(TableSortDirection::Ascending),
        };

        let next = if is_shift_pressed && config.is_multi_sort_enabled {
            let mut sort = config.sort.clone();
            match (index, direction) {
                (Some(index), Some(direction)) => sort[index].direction = direction,
                (Some(index), None) => {
                    sort.remove(index);
                }
                (None, Some(direction)) => sort.push(TableSortEntry {
                    sort_key: sort_key.into(),
                    direction,
                }),
                (None, None) => return,
            }
            sort
        } else {
            direction
                .into_iter()
                .map(|direction| TableSortEntry {
                    sort_key: sort_key.into(),
                    direction,
                })
                .collect()
        };
        config.on_sort_change.call(next);
    }
}

/// Bind controlled behavior to [`TableSortHeaderCell`]. For server-side sorting,
/// request the appropriate page in `on_sort_change` and render the returned rows unchanged.
pub fn use_table_sortable(config: UseTableSortableConfig) -> TableSortable {
    TableSortable(config)
}

/// A native column header with an opt-in sort button for a caller-built header row.
#[component]
pub fn TableSortHeaderCell(
    /// Behavior returned by [`use_table_sortable`].
    sortable: TableSortable,
    /// Nonblank key used to sort this column.
    #[props(into)]
    sort_key: String,
    /// Visible column label and accessible button name.
    children: Element,
    /// End-align the label and indicator above end-aligned cells.
    #[props(default)]
    is_end_aligned: bool,
) -> Element {
    let id = use_hook(|| format!("astryx-table-sort-priority-{}", current_scope_id().0));
    let config = &sortable.0;
    let index = config
        .sort
        .iter()
        .position(|entry| entry.sort_key == sort_key);
    let direction = index.map(|index| config.sort[index].direction);
    let rank = index
        .filter(|_| config.is_multi_sort_enabled && config.sort.len() > 1)
        .map(|index| index + 1);
    let description = rank.map(|rank| {
        use_message(
            "@astryx.table.sort.priority",
            "Sort priority {rank} of {total}",
        )
        .replace("{rank}", &rank.to_string())
        .replace("{total}", &config.sort.len().to_string())
    });
    let icon = match direction {
        Some(TableSortDirection::Ascending) => "arrowUp",
        Some(TableSortDirection::Descending) => "arrowDown",
        None => "arrowsUpDown",
    };
    let style = is_end_aligned.then(|| "text-align:end".to_owned());
    if sort_key.trim().is_empty() {
        return rsx! { TableHeaderCell { scope: TableCellScope::Column, style, {children} } };
    }
    let described_by = rank.map(|_| id.clone());
    rsx! {
        TableHeaderCell { scope: TableCellScope::Column, style, aria_sort: direction.map(TableSortDirection::as_str),
            button {
                r#type: "button",
                class: "astryx-table-sort__button",
                "data-align-end": is_end_aligned.then_some(""),
                "data-sorted": direction.map(TableSortDirection::as_str),
                aria_describedby: described_by,
                onclick: move |event| sortable.request_sort(&sort_key, event.modifiers().contains(Modifiers::SHIFT)),
                span { class: "astryx-table-sort__label", {children} }
                span { class: "astryx-table-sort__icon", aria_hidden: "true", Icon { icon, size: IconSize::ExtraSmall } }
                if let Some(rank) = rank {
                    span { class: "astryx-table-sort__rank", aria_hidden: "true", "{rank}" }
                }
            }
            if let Some(description) = description {
                span { id, hidden: true, "{description}" }
            }
        }
    }
}
