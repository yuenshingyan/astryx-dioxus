// Adapted from Astryx Table/plugins/pagination/useTablePagination.tsx.
// See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::{PaginationDisplay, PaginationSize, PaginationWithOptions};

/// Display between the previous and next arrows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationVariant {
    /// Numbered pages (default).
    #[default]
    Pages,
    /// Item range when an item total is supplied.
    Count,
    /// Current page and known total.
    Compact,
    /// One selectable dot per known page.
    Dots,
    /// Arrows only, not hidden navigation.
    None,
}

impl From<TablePaginationVariant> for PaginationDisplay {
    fn from(value: TablePaginationVariant) -> Self {
        match value {
            TablePaginationVariant::Pages => Self::Pages,
            TablePaginationVariant::Count => Self::Count,
            TablePaginationVariant::Compact => Self::Compact,
            TablePaginationVariant::Dots => Self::Dots,
            TablePaginationVariant::None => Self::None,
        }
    }
}

/// Placement of automatic controls outside the Table's scroll viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationPosition {
    /// Below the table (default).
    #[default]
    Below,
    /// Above the table.
    Above,
    /// Both sides, with distinct landmark names.
    Both,
    /// No automatic controls; the caller can render Pagination separately.
    None,
}

/// Alignment of the control row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePaginationAlign {
    /// Start of the flex row.
    Start,
    /// Center (default).
    #[default]
    Center,
    /// End of the flex row.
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

    fn justify(self) -> &'static str {
        match self {
            Self::Start => "flex-start",
            Self::Center => "center",
            Self::End => "flex-end",
        }
    }
}

/// One total source, as required by the upstream configuration contract.
/// Simultaneous/conflicting known totals and cursor flags are not representable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TablePaginationTotal {
    /// Known number of items, interpreted using the current page size.
    Items(u32),
    /// Known page count without an item count.
    Pages(u32),
    /// Unknown total; the caller owns cursor state and next-page availability.
    Unknown {
        /// Whether the next page can be requested.
        has_more: bool,
    },
}

impl Default for TablePaginationTotal {
    fn default() -> Self {
        Self::Unknown { has_more: false }
    }
}

/// Caller-controlled inputs for [`use_table_pagination`]. No rows or transport
/// are stored here; the caller supplies the Table's visible data.
#[derive(Clone, PartialEq)]
pub struct UseTablePaginationConfig {
    /// Current 1-based page; zero normalizes to one.
    pub page: u32,
    /// Requests a page change; the caller must commit its next state.
    pub on_page_change: EventHandler<u32>,
    /// The one known-total or unknown-total mode.
    pub total: TablePaginationTotal,
    /// Items per page (default 10). Finite values floor and clamp to at least one;
    /// non-finite values use 10, within the shared Pagination's u32 count range.
    pub page_size: f64,
    /// Positive caller-supplied item counts, not visual control sizes.
    pub page_size_options: Vec<u32>,
    /// Receives a new size before the shared control requests page one.
    pub on_page_size_change: Option<EventHandler<u32>>,
    /// Pages by default; no editable-input variant is added by this plugin.
    pub variant: TablePaginationVariant,
    /// Medium by default; small is the other supported control density.
    pub size: PaginationSize,
    /// Below by default.
    pub position: TablePaginationPosition,
    /// Center by default.
    pub align: TablePaginationAlign,
    /// Explicit label, or the localized `Table pagination` fallback.
    pub label: Option<String>,
}

impl UseTablePaginationConfig {
    /// Set required controlled inputs with released display/page-size defaults.
    pub fn new(page: u32, on_page_change: EventHandler<u32>) -> Self {
        Self {
            page,
            on_page_change,
            total: TablePaginationTotal::default(),
            page_size: 10.0,
            page_size_options: Vec::new(),
            on_page_size_change: None,
            variant: TablePaginationVariant::default(),
            size: PaginationSize::default(),
            position: TablePaginationPosition::default(),
            align: TablePaginationAlign::default(),
            label: None,
        }
    }
}

/// Stable controlled plugin for `TablePlugins.pagination`.
#[derive(Clone, Copy, PartialEq)]
pub struct TablePagination(Signal<UseTablePaginationConfig>);

/// Supplies automatic Pagination controls around the Table, never fetching,
/// slicing, reordering or replacing its rows. Plugin identity remains stable
/// while live configuration/callbacks update.
pub fn use_table_pagination(mut config: UseTablePaginationConfig) -> TablePagination {
    config.page = config.page.max(1);
    config.page_size = if config.page_size.is_finite() {
        f64::from(config.page_size.floor().max(1.0) as u32)
    } else {
        10.0
    };
    config.page_size_options.retain(|size| *size > 0);
    let mut current = use_signal(|| config.clone());
    if *current.peek() != config {
        current.set(config);
    }
    TablePagination(current)
}

#[component]
pub(crate) fn PaginationSurface(plugin: Option<TablePagination>, children: Element) -> Element {
    let Some(plugin) = plugin else {
        return children;
    };
    let config = plugin.0.read();
    let (total_items, total_pages, has_more) = match config.total {
        TablePaginationTotal::Items(items) => (
            Some(items),
            Some(items.div_ceil(config.page_size as u32)),
            false,
        ),
        TablePaginationTotal::Pages(pages) => (None, Some(pages), false),
        TablePaginationTotal::Unknown { has_more } => (None, None, has_more),
    };
    if config.position == TablePaginationPosition::None || total_pages == Some(1) {
        return children;
    }
    let label = config
        .label
        .clone()
        .unwrap_or_else(|| use_message("@astryx.table.pagination.label", "Table pagination"));
    let controls = |side: &'static str, label: String| {
        rsx! {
            div { class: "astryx-table-pagination", "data-position": side, "data-align": config.align.as_str(),
                style: format!("display:flex;justify-content:{};margin-{}:var(--spacing-2)", config.align.justify(), if side == "above" { "bottom" } else { "top" }),
                PaginationWithOptions {
                    page: config.page, on_change: config.on_page_change, total_items, total_pages,
                    has_more, page_size: config.page_size, page_size_options: config.page_size_options.clone(),
                    on_page_size_change: config.on_page_size_change, variant: PaginationDisplay::from(config.variant),
                    size: config.size, label,
                }
            }
        }
    };
    let top = match config.position {
        TablePaginationPosition::Above => Some(controls("above", label.clone())),
        TablePaginationPosition::Both => Some(controls(
            "above",
            use_message("@astryx.table.pagination.labelAbove", "{label} (top)")
                .replace("{label}", &label),
        )),
        _ => None,
    };
    let bottom = match config.position {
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
