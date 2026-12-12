// Adapted from Meta Astryx useTableSelection. See THIRD_PARTY_NOTICES.md.
use std::rc::Rc;

use dioxus::prelude::*;

use super::use_table_selection_state::TableSelectionPredicate;
use crate::i18n::use_message;
use crate::table::plugins::tree::TreeRowProps;
use crate::{
    CheckboxIndicatorState, CheckboxInput, IndicatorSize, TableCell, TableCellScope, TableDataRow,
    TableHeaderCell, TableRow,
};

/// A request to change the selection of one row.
pub struct TableSelectItem<'a, T> {
    /// The row whose checkbox was activated.
    pub item: &'a T,
    /// The requested selection state.
    pub is_selected: bool,
}

/// A request to select or deselect the scope controlled by the header checkbox.
pub struct TableSelectAll {
    /// The requested select-all state.
    pub is_all_selected: bool,
}

/// Callback for a row checkbox request.
pub type TableSelectItemCallback<T> = Box<dyn Fn(TableSelectItem<'_, T>)>;
/// Derives a human-readable checkbox identity from a row.
pub type TableSelectionRowLabel<T> = Box<dyn Fn(&T) -> String>;

/// Caller-owned queries and toggle callbacks for the Table selection plugin.
pub struct TableSelectionCallbacks<T> {
    /// Whether this row is selected.
    pub get_is_item_selected: TableSelectionPredicate<T>,
    /// Request a selection change for this row.
    pub on_select_item: TableSelectItemCallback<T>,
    /// Request a selection change for the caller-defined scope.
    pub on_select_all: Box<dyn Fn(TableSelectAll)>,
    /// Whether the selection scope is fully selected.
    pub get_is_all_selected: Box<dyn Fn() -> bool>,
    /// Whether the selection scope is partially selected. Defaults to false.
    pub get_is_indeterminate: Option<Box<dyn Fn() -> bool>>,
    /// Whether the row has a checkbox. Defaults to true.
    pub get_is_item_selectable: Option<TableSelectionPredicate<T>>,
    /// Whether the row checkbox is interactive. Defaults to true.
    pub get_is_item_enabled: Option<TableSelectionPredicate<T>>,
    /// Optional row identity in “Select {label}”; otherwise “Select row”.
    pub get_row_label: Option<TableSelectionRowLabel<T>>,
    /// Whether to paint selected rows with an inline accent wash. Defaults to true.
    pub has_row_highlight: Option<bool>,
}

/// Controlled selection for the `selection` prop of a flat or tree data-mode Table.
#[derive(Clone, Copy, PartialEq)]
pub struct TableSelectionPlugin(Signal<Rc<TableSelectionCallbacks<TableDataRow>>>);

/// Add selection checkboxes and row semantics without taking ownership of selection.
/// The state helper's config for `TableDataRow` items converts via `Into::into`.
pub fn use_table_selection(config: TableSelectionCallbacks<TableDataRow>) -> TableSelectionPlugin {
    let config = Rc::new(config);
    let mut store = use_signal(|| Rc::clone(&config));
    // Keep Table's handle stable. The row and header memos compare their own
    // snapshots, so a new caller config needn't render unaffected cells again.
    if !Rc::ptr_eq(&config, &store.peek()) {
        store.set(config);
    }
    TableSelectionPlugin(store)
}

#[derive(Clone, Copy)]
struct SelectionHeaderContext(Signal<Option<TableSelectionPlugin>>);

pub(in crate::table) fn provide_selection_header(selection: Option<TableSelectionPlugin>) {
    let mut context = use_context_provider(|| SelectionHeaderContext(Signal::new(selection)));
    if *context.0.peek() != selection {
        context.0.set(selection);
    }
}

#[component]
pub(in crate::table) fn SelectionHeader(
    selection: TableSelectionPlugin,
    children: Element,
) -> Element {
    provide_selection_header(Some(selection));
    children
}

pub(in crate::table) fn render_selection_header() -> Element {
    let Some(selection) = try_consume_context::<SelectionHeaderContext>().and_then(|ctx| (ctx.0)())
    else {
        return VNode::empty();
    };
    rsx! {
        TableHeaderCell { class: "astryx-table-selection", scope: TableCellScope::Column,
            "data-column-key": "__xds_selection",
            SelectAllCheckbox { selection }
        }
    }
}

#[component]
fn SelectAllCheckbox(selection: TableSelectionPlugin) -> Element {
    let value = use_memo(use_reactive(&selection, |selection| {
        let config = selection.0.read();
        if (config.get_is_all_selected)() {
            CheckboxIndicatorState::Checked
        } else if config
            .get_is_indeterminate
            .as_ref()
            .is_some_and(|get| get())
        {
            CheckboxIndicatorState::Indeterminate
        } else {
            CheckboxIndicatorState::Unchecked
        }
    }))();
    let label = use_message("@astryx.table.selection.selectAllRows", "Select all rows");
    rsx! {
        div { class: "astryx-table-selection__control",
            CheckboxInput { label, value, is_label_hidden: true, size: IndicatorSize::Small,
                on_change: move |_| {
                    let config = Rc::clone(&selection.0.peek());
                    (config.on_select_all)(TableSelectAll { is_all_selected: value != CheckboxIndicatorState::Checked });
                },
            }
        }
    }
}

#[derive(PartialEq)]
struct RowSelection {
    is_selected: bool,
    has_wash: bool,
    checkbox: Option<RowCheckbox>,
}

#[derive(Clone, PartialEq)]
struct RowCheckbox {
    is_enabled: bool,
    identity: Option<String>,
}

#[component]
pub(in crate::table) fn SelectionRow(
    selection: TableSelectionPlugin,
    item: Rc<TableDataRow>,
    #[props(default)] tree_row: Option<TreeRowProps>,
    children: Element,
) -> Element {
    let snapshot = use_memo(use_reactive((&selection, &item), |(selection, item)| {
        let config = selection.0.read();
        let is_selected = (config.get_is_item_selected)(&item);
        let checkbox = config
            .get_is_item_selectable
            .as_ref()
            .is_none_or(|get| get(&item))
            .then(|| RowCheckbox {
                is_enabled: config
                    .get_is_item_enabled
                    .as_ref()
                    .is_none_or(|get| get(&item)),
                identity: config.get_row_label.as_ref().map(|get| get(&item)),
            });
        RowSelection {
            is_selected,
            has_wash: is_selected && config.has_row_highlight.unwrap_or(true),
            checkbox,
        }
    }));
    let snapshot = snapshot.read();
    let is_selected = snapshot.is_selected;
    // Sticky cells paint on top of their row and need to replay the same wash.
    let style = snapshot.has_wash.then(|| "background-color:var(--color-accent-muted);--_table-sticky-overlay:var(--color-accent-muted)".to_owned());
    let checkbox = snapshot.checkbox.clone();
    let cells = rsx! {
        TableCell { class: "astryx-table-selection",
            if let Some(checkbox) = checkbox {
                SelectRowCheckbox { selection, item, checkbox, is_selected }
            }
        }
        {children}
    };
    if let Some(tree_row) = tree_row {
        let mut attributes = Vec::new();
        if let Some(style) = style {
            attributes.push(Attribute::new("style", style, None, false));
        }
        if is_selected {
            attributes.push(Attribute::new("aria-selected", "true", None, false));
            attributes.push(Attribute::new("data-selected", "selected", None, false));
        }
        tree_row.render("tree".to_owned(), cells, attributes)
    } else {
        rsx! {
            TableRow { style, "aria-selected": is_selected.then_some("true"), "data-selected": is_selected.then_some("selected"),
                {cells}
            }
        }
    }
}

#[component]
fn SelectRowCheckbox(
    selection: TableSelectionPlugin,
    item: Rc<TableDataRow>,
    checkbox: RowCheckbox,
    is_selected: bool,
) -> Element {
    let label = match checkbox.identity {
        Some(identity) => use_message("@astryx.table.selection.selectRowNamed", "Select {label}")
            .replace("{label}", &identity),
        None => use_message("@astryx.table.selection.selectRow", "Select row"),
    };
    let value = if is_selected {
        CheckboxIndicatorState::Checked
    } else {
        CheckboxIndicatorState::Unchecked
    };
    rsx! {
        div { class: "astryx-table-selection__control",
            CheckboxInput { label, value, is_label_hidden: true, size: IndicatorSize::Small,
                is_disabled: !checkbox.is_enabled,
                on_change: move |_| {
                    let config = Rc::clone(&selection.0.peek());
                    (config.on_select_item)(TableSelectItem { item: &item, is_selected: !is_selected });
                },
            }
        }
    }
}
