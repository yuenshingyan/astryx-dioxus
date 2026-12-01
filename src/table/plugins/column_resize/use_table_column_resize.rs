use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use crate::i18n::use_message;

/// Declared numeric layout width of a resizable Table column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TableColumnWidth {
    /// Fixed pixels, also used as the resize minimum unless globally overridden.
    Pixel(f64),
    /// A share of the remaining table width, with a default minimum of 120 px.
    Proportional {
        /// Positive weight relative to the other proportional columns.
        weight: f64,
        /// An optional minimum in pixels.
        min_width: Option<f64>,
    },
}

/// Width definition for a `TableHeaderCell` identified by `data-column-key`.
#[derive(Clone, Debug, PartialEq)]
pub struct TableResizeColumn {
    /// Stable key matching the header cell's `data-column-key`.
    pub key: String,
    /// `None` is a proportional column with weight 1 and a 60 px minimum.
    pub width: Option<TableColumnWidth>,
    /// Set to false to exclude the column from resize interactions.
    pub is_resizable: bool,
    /// Optional name of the column for the splitter. Otherwise uses its header text.
    pub label: Option<String>,
}

/// Width updates in pixels, keyed by column key.
pub type TableResizeWidths = BTreeMap<String, f64>;

/// Controlled settings for [`use_table_column_resize`].
#[derive(Clone, Default, PartialEq)]
pub struct UseTableColumnResizeConfig {
    /// Pixel widths that override the declared layout for keys that are present.
    pub column_widths: TableResizeWidths,
    /// Merge these changed widths into `column_widths` to accept a resize.
    pub on_column_resize_end: Option<Callback<TableResizeWidths>>,
    /// Overrides each column's resize minimum. Does not change declared layout widths.
    pub min_width: Option<f64>,
    /// Global maximum for resize interactions. The default has no upper limit.
    pub max_width: Option<f64>,
    /// Visible columns in display order, including non-resizable data columns.
    pub columns: Vec<TableResizeColumn>,
}

/// Controlled resize plugin for `Table::column_resize`.
#[derive(Clone, PartialEq)]
pub struct TableColumnResize(Rc<UseTableColumnResizeConfig>);

/// Add draggable and keyboard-operated splitters to keyed Table header cells.
/// Preview widths are temporary; the caller owns the committed widths.
pub fn use_table_column_resize(mut config: UseTableColumnResizeConfig) -> TableColumnResize {
    config.min_width = config.min_width.filter(|value| is_pixel(*value));
    config.max_width = config.max_width.filter(|value| is_pixel(*value));
    config.column_widths.retain(|_, value| is_pixel(*value));
    let mut keys = HashSet::new();
    config.columns.retain_mut(|column| {
        if column.key.trim().is_empty() || !keys.insert(column.key.clone()) {
            return false;
        }
        column.width = match column.width {
            Some(TableColumnWidth::Pixel(width)) if is_pixel(width) => column.width,
            Some(TableColumnWidth::Proportional { weight, min_width }) => {
                Some(TableColumnWidth::Proportional {
                    weight: if weight.is_finite() && weight > 0.0 {
                        weight
                    } else {
                        1.0
                    },
                    min_width: min_width.filter(|value| is_pixel(*value)),
                })
            }
            _ => None,
        };
        true
    });
    TableColumnResize(Rc::new(config))
}

fn is_pixel(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

#[derive(Clone, Copy)]
struct ResizeContext(Signal<Option<TableColumnResize>>);

pub(in crate::table) fn provide_column_resize(plugin: Option<TableColumnResize>) {
    let mut context = use_context_provider(|| ResizeContext(Signal::new(plugin.clone())));
    if *context.0.peek() != plugin {
        context.0.set(plugin);
    }
}

pub(in crate::table) fn resize_header(
    key: &str,
    children: Element,
    attributes: &mut Vec<Attribute>,
    style: &mut Option<String>,
) -> Element {
    let Some(context) = try_consume_context::<ResizeContext>() else {
        return children;
    };
    let value = context.0.read();
    let Some(TableColumnResize(config)) = value.as_ref() else {
        return children;
    };
    let Some((index, column)) = config
        .columns
        .iter()
        .enumerate()
        .find(|(_, col)| col.key == key)
    else {
        return children;
    };
    let (weight, floor, fixed) = match column.width {
        Some(TableColumnWidth::Pixel(width)) => (None, width, Some(width)),
        Some(TableColumnWidth::Proportional { weight, min_width }) => {
            (Some(weight), min_width.unwrap_or(120.0), None)
        }
        None => (Some(1.0), 60.0, None),
    };
    let fixed = config.column_widths.get(key).copied().or(fixed);
    let min = config.min_width.unwrap_or(floor);
    let max = config.max_width.map(|max| max.max(min));
    let may_resize = column.is_resizable
        && (weight.is_none()
            || config.columns[index + 1..]
                .iter()
                .any(|col| col.is_resizable));

    attributes.extend([
        Attribute::new("data-astryx-resize-column", "", None, false),
        Attribute::new("data-resize-min", min, None, false),
        Attribute::new("data-resize-floor", floor, None, false),
        Attribute::new(
            "data-resize-enabled",
            if column.is_resizable { "true" } else { "false" },
            None,
            false,
        ),
    ]);
    for (name, value) in [
        ("data-resize-fixed", fixed),
        ("data-resize-weight", weight),
        ("data-resize-max", max),
    ] {
        attributes.push(Attribute::new(name, value, None, false));
    }
    let declarations = style.get_or_insert_with(String::new);
    if !declarations.is_empty() && !declarations.trim_end().ends_with(';') {
        declarations.push(';');
    }
    let declared = fixed.unwrap_or(floor);
    declarations.push_str(&format!("--_table-resize-declared:{declared}px"));
    if !may_resize {
        return children;
    }

    let scope = current_scope_id().0;
    let label_id = format!("table-resize-label-{scope}");
    let cell_id = attributes
        .iter()
        .find_map(|attr| match (attr.name, &attr.value) {
            ("id", AttributeValue::Text(id)) if !id.is_empty() => Some(id.clone()),
            _ => None,
        })
        .unwrap_or_else(|| {
            let id = format!("table-resize-cell-{scope}");
            attributes.retain(|attribute| attribute.name != "id");
            attributes.push(Attribute::new("id", id.clone(), None, false));
            id
        });
    if !attributes.iter().any(|attr| {
        matches!((attr.name, &attr.value),
        ("aria-label" | "aria-labelledby", AttributeValue::Text(name)) if !name.trim().is_empty())
    }) {
        attributes.retain(|attr| attr.name != "aria-labelledby");
        attributes.push(Attribute::new(
            "aria-labelledby",
            label_id.clone(),
            None,
            false,
        ));
    }
    let label_template = use_message(
        "@astryx.table.columnResize.resizeColumn",
        "Resize {label} column",
    );
    let value_template = use_message("@astryx.table.columnResize.widthValue", "{width} pixels");
    let label = label_template.replace("{label}", column.label.as_deref().unwrap_or(key));
    let value_now = declared.round();
    let value_text = max
        .is_none()
        .then(|| value_template.replace("{width}", &value_now.to_string()));
    rsx! {
        span { id: label_id, "data-resize-label": "", {children} }
        div {
            class: "astryx-table-resize-handle", role: "separator", tabindex: 0,
            "aria-label": label, "aria-controls": cell_id, "aria-orientation": "vertical",
            "aria-valuenow": value_now, "aria-valuemin": min.min(value_now),
            "aria-valuemax": max.map(|max| max.max(value_now)), "aria-valuetext": value_text,
            "data-resize-name-template": column.label.is_none().then_some(label_template),
            "data-resize-value-template": value_template,
        }
    }
}

#[component]
pub(in crate::table) fn ColumnResizeSurface(
    plugin: TableColumnResize,
    viewport_id: String,
) -> Element {
    let on_commit = use_callback(move |widths| {
        if let Some(callback) = plugin.0.on_column_resize_end {
            callback.call(widths);
        }
    });
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    rsx! {
        span {
            hidden: true,
            onmounted: move |_| {
                let mut eval = document::eval(include_str!("use_table_column_resize.js"));
                if eval.send(&viewport_id).is_ok() {
                    controller.set(Some(eval));
                    spawn(async move {
                        while let Ok(widths) = eval.recv::<TableResizeWidths>().await {
                            on_commit.call(widths);
                        }
                    });
                }
            },
        }
    }
}
