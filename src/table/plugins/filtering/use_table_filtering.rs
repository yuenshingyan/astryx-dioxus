use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use dioxus::prelude::*;

use super::{TableFilterState, TableFilterValue};
use crate::i18n::use_message;
use crate::{
    Button, ButtonVariant, CheckboxIndicatorState, CheckboxList, CheckboxListItem, ComplexSelector,
    ComplexSelectorContent, DateInput, ElementSize, EntryErrorBehavior, Icon, IconSize,
    ListDensity, NumberInput, Popover, PopoverAlignment, PopoverTriggerRenderProps,
    PowerSearchChoice, PowerSearchConfig, PowerSearchEditorKind, SelectorEntry, SelectorOptionData,
    SelectorWithOptions, SizeProvider, TextInput,
};

/// Where a data-mode Table displays its column filter controls.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableFilterVariant {
    /// A header trigger opens an editor with Apply and Reset actions.
    #[default]
    Popover,
    /// Edit directly below the column heading.
    Inline,
    /// Edit below the heading, with compact alignment spacers.
    InlineCompact,
}

/// Selects a PowerSearch field and optionally overrides its default operator.
#[derive(Clone, PartialEq, Eq)]
pub struct TableFilterFieldRef {
    /// Field key in the PowerSearch configuration.
    pub field: String,
    /// Explicit operator key, or `None` for the field default (then first operator).
    pub operator: Option<String>,
}

/// Required inputs for the controlled Table filtering plugin.
#[derive(Clone, PartialEq)]
pub struct UseTableFilteringConfig {
    /// Current values keyed by Table column key, not by PowerSearch field key.
    pub filters: ReadSignal<TableFilterState>,
    /// Receives `(column_key, value)`. `None` clears that column's filter.
    pub on_filter_change: Callback<(String, Option<TableFilterValue>)>,
    /// Presentation. [`TableFilterVariant::default`] selects the popover variant.
    pub variant: TableFilterVariant,
    /// Shared PowerSearch field definitions used to choose each control.
    pub search_config: PowerSearchConfig,
    /// Filter field references keyed by Table column key.
    pub columns: HashMap<String, TableFilterFieldRef>,
}

/// A controlled header filter plugin to pass to `Table`'s `filtering` prop.
#[derive(Clone, PartialEq)]
pub struct TableFilteringPlugin(Rc<UseTableFilteringConfig>);

/// Builds a Table plugin without owning filter values or applying them to rows.
/// Pair it with [`super::use_table_filter_state`] to manage the filter map.
pub fn use_table_filtering(config: UseTableFilteringConfig) -> TableFilteringPlugin {
    TableFilteringPlugin(Rc::new(config))
}

// Preserve the separate upstream store and variant contexts. Each Table masks
// outer filters, including children-mode tables that do not admit a plugin.
#[derive(Clone, Copy)]
struct FilterStoreContext(Signal<Option<TableFilteringPlugin>>);

#[derive(Clone, Copy)]
struct FilterVariantContext(Signal<TableFilterVariant>);

pub(in crate::table) fn provide_filtering(plugin: Option<TableFilteringPlugin>) {
    let variant = plugin
        .as_ref()
        .map_or_else(TableFilterVariant::default, |plugin| plugin.0.variant);
    let mut store = use_context_provider(|| FilterStoreContext(Signal::new(plugin.clone())));
    let mut variant_context = use_context_provider(|| FilterVariantContext(Signal::new(variant)));
    if *store.0.peek() != plugin {
        store.0.set(plugin);
    }
    if *variant_context.0.peek() != variant {
        variant_context.0.set(variant);
    }
}

fn resolve<'a>(
    config: &'a UseTableFilteringConfig,
    column_key: &str,
) -> Option<(&'a str, &'a PowerSearchEditorKind)> {
    let reference = config.columns.get(column_key)?;
    let field = config
        .search_config
        .fields
        .iter()
        .find(|field| field.key == reference.field)?;
    let operator = match reference
        .operator
        .as_ref()
        .or(field.default_operator.as_ref())
    {
        Some(key) => field.operators.iter().find(|operator| &operator.key == key),
        None => field.operators.first(),
    }?;
    match &operator.kind {
        kind @ (PowerSearchEditorKind::String(_)
        | PowerSearchEditorKind::Integer(_)
        | PowerSearchEditorKind::Float(_)
        | PowerSearchEditorKind::Enum(_)
        | PowerSearchEditorKind::EnumList(_)
        | PowerSearchEditorKind::DateAbsolute { .. }) => Some((&field.label, kind)),
        _ => None,
    }
}

pub(in crate::table) fn filter_header(column_key: &str, children: Element) -> Element {
    let Some(context) = try_consume_context::<FilterStoreContext>() else {
        return children;
    };
    let plugin = context.0.read();
    let Some(TableFilteringPlugin(config)) = plugin.as_ref() else {
        return children;
    };
    let Some(variant_context) = try_consume_context::<FilterVariantContext>() else {
        return children;
    };
    let variant = *variant_context.0.read();
    let resolved = resolve(config, column_key);
    if variant == TableFilterVariant::Popover && resolved.is_none() {
        return children;
    }
    let control = resolved.map(|(header, kind)| rsx! {
        ColumnFilter {
            column_key: column_key.to_owned(),
            header: if header.trim().is_empty() { column_key.to_owned() } else { header.to_owned() },
            kind: kind.clone(), variant, filters: config.filters, on_filter_change: config.on_filter_change,
        }
    });
    match variant {
        TableFilterVariant::Popover => rsx! {
            div { class: "astryx-table-filter__label-row", {children} {control} }
        },
        TableFilterVariant::Inline | TableFilterVariant::InlineCompact => {
            let inline_variant = if variant == TableFilterVariant::InlineCompact {
                "inline-compact"
            } else {
                "inline"
            };
            rsx! {
                {children}
                div { class: "astryx-table-filter__below", "data-filter-variant": inline_variant,
                    if let Some(control) = control { {control} } else {
                        div { class: "astryx-table-filter__spacer", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}

#[component]
fn ColumnFilter(
    column_key: String,
    header: String,
    kind: PowerSearchEditorKind,
    variant: TableFilterVariant,
    filters: ReadSignal<TableFilterState>,
    on_filter_change: Callback<(String, Option<TableFilterValue>)>,
) -> Element {
    let label = use_message("@astryx.tableFiltering.filterByColumn", "Filter {header}")
        .replace("{header}", &header);
    let value = filters.read().get(&column_key).cloned();
    let on_change = use_callback(move |value: Option<TableFilterValue>| {
        on_filter_change.call((column_key.clone(), value));
    });
    if variant == TableFilterVariant::Popover {
        rsx! { FilterPopover { label, kind, value, on_change } }
    } else {
        rsx! { FilterEditor { label, kind, value, on_change, size: ElementSize::Small, has_clear: true } }
    }
}

#[component]
fn FilterPopover(
    label: String,
    kind: PowerSearchEditorKind,
    value: Option<TableFilterValue>,
    on_change: Callback<Option<TableFilterValue>>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(|| None::<TableFilterValue>);
    let has_value = value.is_some();
    let trigger_label = label.clone();
    let apply = use_message("@astryx.table.filter.apply", "Apply");
    let reset = use_message("@astryx.table.filter.reset", "Reset");
    rsx! {
        Popover {
            label: label.clone(), is_open: is_open(), alignment: PopoverAlignment::Start,
            has_close_button: false,
            on_open_change: move |should_open| {
                if should_open { draft.set(value.clone()); }
                is_open.set(should_open);
            },
            trigger: move |props: PopoverTriggerRenderProps| rsx! {
                button {
                    id: props.anchor_id, r#type: "button", class: "astryx-table-filter__trigger",
                    "data-active": has_value.then_some(""), "aria-label": trigger_label.clone(),
                    "aria-haspopup": "dialog", "aria-controls": props.controls,
                    "aria-expanded": props.is_expanded.to_string(), onclick: props.onclick,
                    Icon { icon: "funnel", size: IconSize::ExtraSmall,
                        color: (if has_value { "accent" } else { "secondary" }).to_owned(),
                    }
                }
            },
            content: rsx! {
                if is_open() {
                    div { class: "astryx-table-filter__panel",
                        FilterEditor { label, kind, value: draft(), size: ElementSize::Medium,
                            on_change: move |next| draft.set(next), has_clear: false,
                        }
                        div { class: "astryx-table-filter__actions",
                            Button { label: reset, variant: ButtonVariant::Ghost, size: ElementSize::Small,
                                onclick: move |_| { on_change.call(None); is_open.set(false); },
                            }
                            Button { label: apply, variant: ButtonVariant::Primary, size: ElementSize::Small,
                                onclick: move |_| { on_change.call(draft()); is_open.set(false); },
                            }
                        }
                    }
                }
            },
        }
    }
}

#[component]
fn FilterEditor(
    label: String,
    kind: PowerSearchEditorKind,
    value: Option<TableFilterValue>,
    on_change: Callback<Option<TableFilterValue>>,
    size: ElementSize,
    has_clear: bool,
) -> Element {
    let all = use_message("@astryx.table.filter.allPlaceholder", "All");
    let text = match &value {
        Some(TableFilterValue::Text(text)) => Some(text.clone()),
        _ => None,
    };
    match kind {
        PowerSearchEditorKind::String(_) => rsx! {
            TextInput { label: label.clone(), placeholder: label, value: text.unwrap_or_default(),
                size, is_label_hidden: true, has_clear,
                on_change: move |text: String| on_change.call((!text.is_empty()).then_some(TableFilterValue::Text(text))),
            }
        },
        PowerSearchEditorKind::Enum(choices) => rsx! {
            SelectorWithOptions { label, options: choices.into_iter().map(|choice| {
                    SelectorEntry::Option(SelectorOptionData::new(choice.value, choice.label))
                }).collect(), value: text, placeholder: all, size, is_label_hidden: true, has_clear,
                on_change: move |value: Option<String>| on_change.call(value.map(TableFilterValue::Text)),
            }
        },
        PowerSearchEditorKind::EnumList(choices) => {
            let values = match value {
                Some(TableFilterValue::List(values)) => values,
                _ => Vec::new(),
            };
            rsx! { MultiFilter { label, choices, values, placeholder: all, size, has_clear, on_change } }
        }
        PowerSearchEditorKind::DateAbsolute { .. } => rsx! {
            DateInput { label, value: text, size, is_label_hidden: true, has_clear,
                entry_error_behavior: EntryErrorBehavior::Complete,
                on_change: move |value: Option<String>| on_change.call(value.map(TableFilterValue::Text)),
            }
        },
        PowerSearchEditorKind::Integer(bounds) => number_filter(
            label,
            value,
            size,
            has_clear,
            (
                bounds.min.map(|value| value as f64),
                bounds.max.map(|value| value as f64),
            ),
            Some(1.0),
            on_change,
        ),
        PowerSearchEditorKind::Float(bounds) => number_filter(
            label,
            value,
            size,
            has_clear,
            (bounds.min, bounds.max),
            None,
            on_change,
        ),
        _ => VNode::empty(),
    }
}

fn number_filter(
    label: String,
    value: Option<TableFilterValue>,
    size: ElementSize,
    has_clear: bool,
    (min, max): (Option<f64>, Option<f64>),
    step: Option<f64>,
    on_change: Callback<Option<TableFilterValue>>,
) -> Element {
    let value = match value {
        Some(TableFilterValue::Number(number)) if number.is_finite() => Some(number),
        _ => None,
    };
    rsx! {
        SizeProvider { size,
            NumberInput { label: label.clone(), placeholder: label, value, min, max, step,
                is_label_hidden: true, has_clear,
                on_change: move |value: Option<f64>| on_change.call(value.map(TableFilterValue::Number)),
            }
        }
    }
}

#[component]
fn MultiFilter(
    label: String,
    choices: Vec<PowerSearchChoice>,
    values: Vec<String>,
    placeholder: String,
    size: ElementSize,
    has_clear: bool,
    on_change: Callback<Option<TableFilterValue>>,
) -> Element {
    let mut seen = HashSet::new();
    let choices: Vec<_> = choices
        .into_iter()
        .filter(|choice| !choice.value.is_empty() && seen.insert(choice.value.clone()))
        .collect();
    let list_label = label.clone();
    let select_all = use_message("@astryx.multiSelector.selectAll", "Select all");
    let reset = use_message("@astryx.table.filter.reset", "Reset");
    let has_value = !values.is_empty();
    let selection = choices
        .iter()
        .filter(|choice| values.contains(&choice.value))
        .map(|choice| choice.label.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let trigger_label = (!selection.is_empty()).then(|| rsx! { "{selection}" });
    rsx! {
        ComplexSelector {
            label, size, value: values, placeholder, trigger_label, is_label_hidden: true,
            on_change: move |value: Vec<String>| on_change.call((!value.is_empty()).then_some(TableFilterValue::List(value))),
            content: move |props: ComplexSelectorContent<Vec<String>>| {
                let choices = choices.clone();
                let all_values = choices.iter().map(|choice| choice.value.clone()).collect::<Vec<_>>();
                let is_all_selected = all_values.iter().all(|value| props.value.contains(value));
                rsx! {
                    if has_clear && has_value {
                        Button { label: reset.clone(), variant: ButtonVariant::Ghost, size: ElementSize::Small,
                            onclick: move |_| props.on_change.call(Vec::new()),
                        }
                    }
                    if !all_values.is_empty() {
                        CheckboxListItem { label: select_all.clone(),
                            is_checked: if is_all_selected { CheckboxIndicatorState::Checked } else if has_value { CheckboxIndicatorState::Indeterminate } else { CheckboxIndicatorState::Unchecked },
                            on_check: move |is_checked| props.on_change.call(if is_checked { all_values.clone() } else { Vec::new() }),
                        }
                    }
                    CheckboxList { label: list_label.clone(), value: props.value, on_change: props.on_change,
                        is_label_hidden: true, density: ListDensity::Compact,
                        for choice in choices {
                            CheckboxListItem { key: "{choice.value}", label: choice.label, value: choice.value }
                        }
                    }
                }
            },
        }
    }
}
