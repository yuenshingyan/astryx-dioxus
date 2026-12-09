use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::{PaginationDisplay, PaginationWithOptions};

/// What appears between the pagination arrows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationVariant {
    /// Numbered page controls.
    #[default]
    Pages,
    /// Item range when the item total is known.
    Count,
    /// Current page and known page count.
    Compact,
    /// One dot per known page, for small totals.
    Dots,
    /// Arrows only; use `TablePaginationPosition::None` to hide the navigation.
    None,
}

impl From<TablePaginationVariant> for PaginationDisplay {
    fn from(variant: TablePaginationVariant) -> Self {
        match variant {
            TablePaginationVariant::Pages => Self::Pages,
            TablePaginationVariant::Count => Self::Count,
            TablePaginationVariant::Compact => Self::Compact,
            TablePaginationVariant::Dots => Self::Dots,
            TablePaginationVariant::None => Self::None,
        }
    }
}

/// Where Table places its pagination controls, outside the scroll viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationPosition {
    /// After the table.
    #[default]
    Below,
    /// Before the table.
    Above,
    /// Before and after the table, with distinct landmark names.
    Both,
    /// Do not render controls.
    None,
}

/// Alignment along the table's inline axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationAlign {
    /// Inline start.
    Start,
    /// Center.
    #[default]
    Center,
    /// Inline end.
    End,
}

impl TablePaginationAlign {
    fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Controlled options for [`use_table_pagination`]. Supply one total source.
#[derive(Clone, PartialEq)]
pub struct UseTablePaginationConfig {
    /// Current page (1-based).
    pub page: u32,
    /// Called to request a page change; the caller applies the new page.
    pub on_page_change: EventHandler<u32>,
    /// Known item count; used to calculate the page count and item range.
    pub total_items: Option<u32>,
    /// Known page count when the item count is unavailable.
    pub total_pages: Option<u32>,
    /// Whether the next page is available when neither total is known.
    pub has_more: bool,
    /// Items per page. Defaults to 10; zero is treated as one.
    pub page_size: u32,
    /// Available item counts, not visual sizes. A nonempty list shows a selector.
    pub page_size_options: Vec<u32>,
    /// Receives the new size before the request to reset to page one.
    pub on_page_size_change: Option<EventHandler<u32>>,
    /// Content between the arrow controls. Defaults to Pages.
    pub variant: TablePaginationVariant,
    /// Placement. Defaults to Below.
    pub position: TablePaginationPosition,
    /// Inline alignment. Defaults to Center.
    pub align: TablePaginationAlign,
    /// Landmark name. Defaults to “Table pagination”.
    pub label: Option<String>,
}

impl UseTablePaginationConfig {
    /// Set the required controlled inputs, using defaults for display and page size.
    pub fn new(page: u32, on_page_change: EventHandler<u32>) -> Self {
        Self {
            page,
            on_page_change,
            total_items: None,
            total_pages: None,
            has_more: false,
            page_size: 10,
            page_size_options: Vec::new(),
            on_page_size_change: None,
            variant: TablePaginationVariant::default(),
            position: TablePaginationPosition::default(),
            align: TablePaginationAlign::default(),
            label: None,
        }
    }
}

/// Controlled pagination plugin consumed by [`TablePaginationLayout`].
#[derive(Clone, Copy, PartialEq)]
pub struct TablePagination(Signal<UseTablePaginationConfig>);

/// Compose controlled pagination with a Table using [`TablePaginationLayout`].
/// The caller supplies the visible rows and owns any slicing, requests, cursor
/// state, and page-size changes. This hook does not load or transform rows.
pub fn use_table_pagination(mut config: UseTablePaginationConfig) -> TablePagination {
    config.page = config.page.max(1);
    config.page_size = config.page_size.max(1);
    config.page_size_options.retain(|size| *size > 0);
    // Keep plugin identity stable while invalidating its layout when controlled props change.
    let mut state = use_signal(|| config.clone());
    if *state.peek() != config {
        state.set(config);
    }
    TablePagination(state)
}

/// Table-owned layout adapter for a controlled pagination plugin.
///
/// Wrap a [`Table`](crate::Table) in this component. The adapter places controls
/// around its children without changing the table's data or existing plugin API.
#[component]
pub fn TablePaginationLayout(
    /// Plugin returned by [`use_table_pagination`].
    plugin: TablePagination,
    /// Caller-rendered Table, including caller-owned visible rows.
    children: Element,
) -> Element {
    let config = plugin.0.read();
    let total = config
        .total_items
        .map(|items| items.div_ceil(config.page_size))
        .or(config.total_pages);
    // Hide pagination for a known empty or single-page result, as in upstream.
    let position = match total {
        Some(0) => TablePaginationPosition::None,
        Some(1) if !config.has_more => TablePaginationPosition::None,
        _ => config.position,
    };
    let label = config
        .label
        .clone()
        .unwrap_or_else(|| use_message("@astryx.table.pagination.label", "Table pagination"));
    let controls = |side, label: String| {
        rsx! {
            div { class: "astryx-table-pagination", "data-position": side, "data-align": config.align.as_str(),
                style: format!("display:flex;justify-content:{};margin-block-{}:var(--spacing-2)",
                    match config.align {
                        TablePaginationAlign::Start => "flex-start",
                        TablePaginationAlign::Center => "center",
                        TablePaginationAlign::End => "flex-end",
                    },
                    if side == "above" { "end" } else { "start" }),
                PaginationWithOptions {
                    page: config.page, on_change: config.on_page_change,
                    total_items: config.total_items, total_pages: config.total_pages,
                    has_more: config.has_more, page_size: f64::from(config.page_size),
                    page_size_options: config.page_size_options.clone(),
                    on_page_size_change: config.on_page_size_change,
                    variant: PaginationDisplay::from(config.variant), label,
                }
            }
        }
    };
    let top = match position {
        TablePaginationPosition::Above => Some(controls("above", label.clone())),
        TablePaginationPosition::Both => Some(controls(
            "above",
            use_message("@astryx.table.pagination.labelAbove", "{label} (top)")
                .replace("{label}", &label),
        )),
        _ => None,
    };
    let bottom = match position {
        TablePaginationPosition::Below => Some(controls("below", label)),
        TablePaginationPosition::Both => Some(controls(
            "below",
            use_message("@astryx.table.pagination.labelBelow", "{label} (bottom)")
                .replace("{label}", &label),
        )),
        _ => None,
    };
    rsx! { {top} {children} {bottom} }
}
