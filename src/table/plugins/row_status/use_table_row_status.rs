// Adapted from Meta Astryx useTableRowStatus. See THIRD_PARTY_NOTICES.md.
use std::rc::Rc;

use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::{
    Icon, IconSize, TableCell, TableCellScope, TableDataRow, TableHeaderCell, TooltipProps,
    VisuallyHidden,
};

/// The semantic outcomes supported by the status column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableSemanticRowStatus {
    /// Successful outcome.
    Success,
    /// Outcome that requires attention.
    Warning,
    /// Failed outcome.
    Error,
}

impl TableSemanticRowStatus {
    fn icon(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Named Astryx paints or a caller-supplied CSS color for a custom marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableRowStatusColor {
    /// Accent paint.
    Accent,
    /// Success paint, without implying a glyph.
    Success,
    /// Error paint, without implying a glyph.
    Error,
    /// Warning paint, without implying a glyph.
    Warning,
    /// Red paint.
    Red,
    /// Orange paint.
    Orange,
    /// Green paint.
    Green,
    /// Yellow paint.
    Yellow,
    /// Blue paint.
    Blue,
    /// Gray paint.
    Gray,
    /// Use this CSS color value as-is, including CSS custom properties.
    Css(String),
}

impl TableRowStatusColor {
    fn dot_paint(&self) -> &str {
        match self {
            Self::Accent => "var(--color-icon-accent,var(--color-accent))",
            Self::Success | Self::Green => "var(--color-icon-green,var(--color-text-green))",
            Self::Error | Self::Red => "var(--color-icon-red,var(--color-text-red))",
            Self::Warning | Self::Orange => "var(--color-icon-orange,var(--color-text-orange))",
            Self::Yellow => "var(--color-icon-yellow,var(--color-text-yellow))",
            Self::Blue => "var(--color-icon-blue,var(--color-text-blue))",
            Self::Gray => "var(--color-icon-gray,var(--color-text-gray))",
            Self::Css(value) => value,
        }
    }

    fn icon_paint(&self) -> (&'static str, Option<&str>) {
        let name = match self {
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Error => "error",
            // Named icons keep their released Icon colors, distinct from the dot palette.
            Self::Warning | Self::Orange | Self::Yellow => "warning",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Gray => "gray",
            Self::Css(value) => return ("inherit", Some(value)),
        };
        (name, None)
    }
}

/// The exclusive outcomes returned by a row status callback. Return `None` for an empty cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableRowStatus {
    /// Use the shared status glyph and its corresponding theme tone.
    Semantic {
        /// The outcome that selects both glyph and tone.
        status: TableSemanticRowStatus,
        /// Accessible name and supplemental tooltip text.
        label: String,
    },
    /// Use the given paint with either a caller-selected glyph or an 8px dot.
    Custom {
        /// The paint, independent of which marker is rendered.
        color: TableRowStatusColor,
        /// A shared Icon name. Built-ins include `close`, `chevronDown`, `chevronLeft`,
        /// `chevronRight`, `chevronsLeft`, `chevronsRight`, `check`, `success`, `error`,
        /// `warning`, `info`, `calendar`, `clock`, `externalLink`, `menu`,
        /// `moreHorizontal`, `search`, `upload`, `arrowUp`, `arrowDown`, `arrowsUpDown`,
        /// `funnel`, `eyeSlash`, `viewColumns`, `copy`, `checkDouble`, `wrench`, `stop`,
        /// and `microphone`. `None` renders the dot, even for semantic-named colors.
        icon: Option<String>,
        /// Accessible name and supplemental tooltip text.
        label: String,
    },
}

/// Derives an optional status for a row. Reuse the allocation across renders.
pub type TableRowStatusGetter = Rc<dyn Fn(&TableDataRow) -> Option<TableRowStatus>>;

/// Inputs for the generated row-status column.
#[derive(Clone)]
pub struct UseTableRowStatusConfig {
    /// Map a data row to a labeled semantic outcome, a labeled custom marker, or no marker.
    pub get_status: TableRowStatusGetter,
}

/// A leading status column for the `row_status` prop of a data-mode Table.
#[derive(Clone)]
pub struct TableRowStatusPlugin(TableRowStatusGetter);

impl PartialEq for TableRowStatusPlugin {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Builds a status-column plugin. Keep `get_status` in the same `Rc` (for example,
/// with `use_hook`) while the derivation is unchanged, as with upstream `useCallback`.
/// The plugin uses that allocation as its identity without caching row results.
pub fn use_table_row_status(config: UseTableRowStatusConfig) -> TableRowStatusPlugin {
    TableRowStatusPlugin(config.get_status)
}

impl TableRowStatusPlugin {
    pub(in crate::table) fn cell(&self, row: &TableDataRow) -> Element {
        let status = (self.0)(row);
        rsx! {
            TableCell { class: "astryx-table-row-status",
                if let Some(status) = status {
                    RowStatusMarker { status }
                }
            }
        }
    }
}

#[component]
fn RowStatusMarker(status: TableRowStatus) -> Element {
    let (label, custom_paint, glyph) = match status {
        TableRowStatus::Semantic { status, label } => {
            let icon = status.icon();
            (
                label,
                None,
                rsx! { Icon { icon, color: icon.to_owned(), size: IconSize::ExtraSmall } },
            )
        }
        TableRowStatus::Custom {
            color,
            icon: Some(icon),
            label,
        } => {
            let (name, paint) = color.icon_paint();
            (
                label,
                paint.map(str::to_owned),
                rsx! { Icon { icon, color: name.to_owned(), size: IconSize::ExtraSmall } },
            )
        }
        TableRowStatus::Custom {
            color,
            icon: None,
            label,
        } => {
            let paint = color.dot_paint();
            (
                label,
                None,
                rsx! { span { class: "astryx-table-row-status__dot", "aria-hidden": "true", background_color: paint } },
            )
        }
    };
    if label.trim().is_empty() {
        return VNode::empty();
    }
    // Tooltip binds its description to the neutral wrapper, not to the already named image.
    let trigger = rsx! {
        span { class: "astryx-table-row-status__anchor",
            span { class: "astryx-table-row-status__marker", role: "img", "aria-label": label.clone(), color: custom_paint, {glyph} }
        }
    };
    TooltipProps::wrap(TooltipProps::options(), rsx! { "{label}" }, trigger)
}

#[derive(Clone, Copy)]
struct RowStatusHeaderContext(Signal<bool>);

pub(in crate::table) fn provide_row_status_header(has_row_status: bool) {
    let mut context = use_context_provider(|| RowStatusHeaderContext(Signal::new(has_row_status)));
    if *context.0.peek() != has_row_status {
        context.0.set(has_row_status);
    }
}

#[component]
pub(in crate::table) fn RowStatusHeader(children: Element) -> Element {
    provide_row_status_header(true);
    children
}

pub(in crate::table) fn render_row_status_header() -> Element {
    if !try_consume_context::<RowStatusHeaderContext>().is_some_and(|context| (context.0)()) {
        return VNode::empty();
    }
    let label = use_message("@astryx.table.rowStatus.columnHeader", "Row status");
    rsx! {
        TableHeaderCell { class: "astryx-table-row-status", scope: TableCellScope::Column,
            "data-column-key": "__rowStatus",
            VisuallyHidden { "{label}" }
        }
    }
}
