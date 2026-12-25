use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::data::{TableColumn, TableData, TableSharedData};
use super::plugins::TablePlugins;
use super::plugins::column_resize::{
    ColumnResizeSurface, TableColumnResize, provide_column_resize,
};
use super::plugins::filtering::{TableFilteringPlugin, provide_filtering};
use super::plugins::grouped_rows::TableGroupedRows;
use super::plugins::infinite_scroll::{AdmissionFailure, InfiniteScrollSurface};
use super::plugins::pagination::PaginationSurface;
use super::plugins::row_index::{TableRowIndex, provide_row_index_header};
use super::plugins::row_status::{TableRowStatusPlugin, provide_row_status_header};
use super::plugins::selection::{TableSelectionPlugin, provide_selection_header};
use super::plugins::sticky_columns::TableStickyColumns;
#[cfg(target_arch = "wasm32")]
use super::plugins::sticky_columns::use_sticky_columns_controller;
use super::plugins::tree::{TableTreeData, provide_tree_header};
use crate::hooks::use_scrollable_area::use_scrollable_area;

/// Padding density for table cells.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

/// Dividers drawn between table cells.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableDividers {
    #[default]
    Rows,
    Columns,
    Grid,
    None,
}

/// Vertical alignment for data cells.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableVerticalAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// Text overflow policy for data cells.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableTextOverflow {
    #[default]
    Wrap,
    Truncate,
}

/// A styled native table for caller-supplied sections or data rows.
#[component]
pub fn Table(
    /// Caption and table sections in native HTML order in children mode.
    #[props(default = VNode::empty())]
    children: Element,
    /// Use data mode instead of `children` when supplied.
    #[props(default)]
    data: Option<TableData>,
    /// Data mode preserving caller-owned row identities. Takes precedence over `data`.
    #[props(default)]
    shared_data: Option<TableSharedData>,
    /// Columns in positional cell order. Generates a header in data mode when
    /// nonempty and the data does not supply an explicit header.
    #[props(default)]
    columns: Vec<TableColumn>,
    /// Optional behavior for this Table.
    #[props(default)]
    plugins: TablePlugins,
    /// Optional row numbering in data mode. Use `TableRow` in the provided header.
    #[props(default)]
    row_index: Option<TableRowIndex>,
    /// Optional leading status column in data mode. Use `TableRow` in the provided header.
    #[props(default)]
    row_status: Option<TableRowStatusPlugin>,
    /// Optional controlled selection for flat or tree data mode. Use `TableRow` in the header.
    #[props(default)]
    selection: Option<TableSelectionPlugin>,
    /// Optional disclosure plugin for visible, preflattened data rows.
    #[props(default)]
    tree: Option<TableTreeData>,
    /// Section headers for the matching data from `use_table_grouped_rows`.
    /// Takes precedence over tree and row numbering.
    #[props(default)]
    grouped: Option<TableGroupedRows>,
    /// Optional contiguous inline-start and inline-end column pinning.
    #[props(default)]
    sticky_columns: Option<TableStickyColumns>,
    /// Optional controlled resize plugin for keyed column headers.
    #[props(default)]
    column_resize: Option<TableColumnResize>,
    /// Optional controlled filter controls for keyed data-mode headers.
    #[props(default)]
    filtering: Option<TableFilteringPlugin>,
    /// Accessible label for the table and, when `labelled_by` is absent, its scroll region.
    #[props(default)]
    label: Option<String>,
    /// IDs of elements that name the table and its scroll region.
    #[props(default)]
    labelled_by: Option<String>,
    #[props(default)] density: TableDensity,
    #[props(default)] dividers: TableDividers,
    #[props(default)] vertical_align: TableVerticalAlign,
    #[props(default)] text_overflow: TableTextOverflow,
    #[props(default)] is_striped: bool,
    #[props(default)] has_hover: bool,
    #[props(default)] class: String,
    #[props(default)] style: Option<String>,
    /// Attributes on the native `table`, not on the scroll region.
    #[props(extends = table, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut label = label;
    let mut labelled_by = labelled_by;
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| match attr.name {
            "aria-label" | "aria-labelledby" => {
                if let AttributeValue::Text(value) = &attr.value {
                    if attr.name == "aria-label" {
                        label.get_or_insert_with(|| value.clone());
                    } else {
                        labelled_by.get_or_insert_with(|| value.clone());
                    }
                }
                false
            }
            "data-density"
            | "data-dividers"
            | "data-vertical-align"
            | "data-text-overflow"
            | "data-striped"
            | "data-hover" => false,
            _ => true,
        })
        .collect();
    let density = match density {
        TableDensity::Compact => "compact",
        TableDensity::Balanced => "balanced",
        TableDensity::Spacious => "spacious",
    };
    let dividers = match dividers {
        TableDividers::Rows => "rows",
        TableDividers::Columns => "columns",
        TableDividers::Grid => "grid",
        TableDividers::None => "none",
    };
    let align = match vertical_align {
        TableVerticalAlign::Top => "top",
        TableVerticalAlign::Middle => "middle",
        TableVerticalAlign::Bottom => "bottom",
    };
    let overflow = match text_overflow {
        TableTextOverflow::Wrap => "wrap",
        TableTextOverflow::Truncate => "truncate",
    };
    // Table owns the viewport name; the shared hook still manages scrolling and focus.
    let viewport_label = labelled_by
        .is_none()
        .then(|| label.as_deref().unwrap_or("Table"));
    let viewport_id = format!("scrollable-area-{}", current_scope_id().0);
    let mounted = use_scrollable_area(viewport_id.clone(), ("inline", false, true));
    #[cfg(target_arch = "wasm32")]
    let mount_sticky_columns = use_sticky_columns_controller(viewport_id.clone(), sticky_columns);
    #[cfg(not(target_arch = "wasm32"))]
    drop(sticky_columns);
    provide_column_resize(column_resize.clone());
    provide_filtering(
        (data.is_some() || shared_data.is_some())
            .then_some(filtering)
            .flatten(),
    );
    let has_column_resize = column_resize.is_some();
    // A nested Table must not inherit an outer data header's generated cells.
    provide_row_index_header(None);
    provide_row_status_header(false);
    provide_selection_header(None);
    let grouped = grouped.as_ref().filter(|plugin| {
        shared_data
            .as_ref()
            .map(|data| data.rows.len())
            .or_else(|| data.as_ref().map(|data| data.rows.len()))
            .is_some_and(|count| plugin.matches_row_count(count))
    });
    let row_index = row_index.as_ref().filter(|_| grouped.is_none());
    let (data, prepared_row_index) = match shared_data {
        Some(shared) => {
            let prepared =
                row_index.map(|plugin| plugin.prepare(shared.rows.iter().map(AsRef::as_ref)));
            (Some(shared.into_owned()), prepared)
        }
        None => {
            let prepared = data
                .as_ref()
                .zip(row_index)
                .map(|(data, plugin)| plugin.prepare(data.rows.iter()));
            (data, prepared)
        }
    };
    let tree = tree
        .as_ref()
        .filter(|tree| grouped.is_none() && tree.is_active());
    let (infinite_scroll, diagnostic) = match (plugins.infinite_scroll, &data) {
        (Some(plugin), None) => (None, Some((plugin, AdmissionFailure::Children))),
        (Some(plugin), Some(data)) if grouped.is_some() || tree.is_some() || !data.is_flat() => {
            (None, Some((plugin, AdmissionFailure::RowModel)))
        }
        (plugin, _) => (plugin, None),
    };
    use_effect(use_reactive(&diagnostic, move |diagnostic| {
        if let Some((plugin, reason)) = diagnostic {
            plugin.diagnose(reason);
        }
    }));
    let prepared_tree = data
        .as_ref()
        .zip(tree)
        .map(|(data, tree)| tree.prepare(&data.rows, &viewport_id));
    provide_tree_header(prepared_tree.as_ref());
    let sections = data.map_or(children, |data| {
        data.into_sections(
            columns,
            prepared_tree,
            prepared_row_index,
            row_status.as_ref(),
            grouped,
            selection,
        )
    });
    let infinite_scroll = infinite_scroll.map(|plugin| (plugin, viewport_id.clone()));
    let column_resize = column_resize.map(|plugin| (plugin, viewport_id.clone()));
    let viewport = rsx! {
        div {
            class: "astryx-scrollable-area astryx-table-scroll-wrapper",
            role: "group", "aria-label": viewport_label, "aria-labelledby": labelled_by.clone(),
            "data-axis": "inline", "data-scroll-axis": "inline", "data-astryx-scroll-viewport": viewport_id,
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                {
                    mounted.call(event.clone());
                    mount_sticky_columns.call(event);
                }
                #[cfg(not(target_arch = "wasm32"))]
                mounted.call(event);
            },
            div {
                class: "astryx-scrollable-area__content", "data-scroll-content": "",
                style: "--container-padding-inline-start:var(--spacing-0);\
                        --container-padding-inline-end:var(--spacing-0);\
                        --container-padding-block-start:var(--spacing-0);\
                        --container-padding-block-end:var(--spacing-0);",
                table { class: "astryx-table {class}", style, "aria-label": label, "aria-labelledby": labelled_by,
                    "data-density": density, "data-dividers": dividers, "data-vertical-align": align, "data-text-overflow": overflow,
                    "data-striped": is_striped.then_some("true"), "data-hover": has_hover.then_some("true"),
                    "data-column-resize": has_column_resize.then_some(""), ..attributes, {sections}
                }
                if let Some((plugin, surface_viewport_id)) = column_resize {
                    ColumnResizeSurface { plugin, viewport_id: surface_viewport_id }
                }
                if let Some((plugin, surface_viewport_id)) = infinite_scroll {
                    InfiniteScrollSurface { plugin, viewport_id: surface_viewport_id }
                }
            }
        }
    };
    rsx! { PaginationSurface { plugin: plugins.pagination, children: viewport } }
}
