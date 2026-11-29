use dioxus::prelude::*;

use super::config::{
    PowerSearchClause, PowerSearchConfig, PowerSearchConfiguredField, PowerSearchEditorKind,
    PowerSearchFilterValue,
};
use super::date_zone::PowerSearchDateContext;
use super::nested_editor::NestedValues;
use super::value_editor::ValueEditor;

#[derive(Clone, PartialEq)]
pub(super) struct EditTarget {
    pub index: Option<usize>,
    pub field: String,
    pub initial: Option<PowerSearchClause>,
}

#[component]
pub(super) fn FilterEditor(
    field: PowerSearchConfiguredField,
    config: PowerSearchConfig,
    date_context: PowerSearchDateContext,
    initial: Option<PowerSearchClause>,
    save_label: String,
    limit: usize,
    is_staged: bool,
    on_save: EventHandler<PowerSearchClause>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut operator_key = use_signal(|| {
        initial
            .as_ref()
            .map(|initial| initial.operator.clone())
            .or_else(|| {
                field
                    .default_operator()
                    .map(|operator| operator.key.clone())
            })
            .unwrap_or_default()
    });
    let mut value = use_signal(|| initial.as_ref().map(|filter| filter.value.clone()));
    let mut value_step = use_signal(|| !is_staged);
    let operator = field
        .operators
        .iter()
        .find(|operator| operator.key == *operator_key.read());
    let is_empty = operator.is_some_and(|operator| operator.kind == PowerSearchEditorKind::Empty);
    let next_value = if is_empty {
        Some(PowerSearchFilterValue::Empty)
    } else {
        value().filter(|value| operator.is_some_and(|op| op.kind.matches_value(value)))
    };
    let filter = operator
        .zip(next_value)
        .map(|(operator, value)| PowerSearchClause {
            field: field.key.clone(),
            operator: operator.key.clone(),
            value,
            is_read_only: false,
        });
    let can_save = filter.is_some();
    let is_value_step = value_step();
    rsx! {
        div { class: "astryx-power-search__editor",
            if !is_staged || !is_value_step {
                select { "aria-label": "Operator", value: operator_key(), autofocus: !is_staged,
                    onchange: move |event| { operator_key.set(event.value()); value.set(None); },
                    for operator in &field.operators {
                        option { key: "{operator.key}", value: operator.key.clone(), {operator.label.resolve()} }
                    }
                }
            }
            if is_value_step && let Some(operator) = operator {
                if operator.kind == PowerSearchEditorKind::Nested {
                    NestedValues { key: "{operator.key}", config, date_context, value: value(), limit, is_staged,
                        on_change: move |next| value.set(next),
                    }
                } else {
                    ValueEditor { key: "{operator.key}", kind: operator.kind.clone(), value: value(), limit, date_context, is_staged,
                        on_change: move |next| value.set(next),
                    }
                }
            }
            div { class: "astryx-power-search__actions",
                button { r#type: "button", onclick: move |_| on_cancel.call(()), "Cancel" }
                if is_staged && is_value_step {
                    button { r#type: "button", onclick: move |_| value_step.set(false), "Back" }
                }
                if is_staged && !is_value_step && !is_empty {
                    button { r#type: "button", disabled: operator.is_none(), onclick: move |_| value_step.set(true), "Next" }
                } else {
                    button { r#type: "button", disabled: !can_save, onclick: move |_| {
                        if let Some(filter) = &filter { on_save.call(filter.clone()); }
                    }, "{save_label}" }
                }
            }
        }
    }
}
