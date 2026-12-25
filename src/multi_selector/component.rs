#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
use std::collections::HashSet;
#[cfg(target_arch = "wasm32")]
use std::collections::VecDeque;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use super::browser::use_native_select;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::{
    Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, SelectorChoice, SizeValue,
    Spinner, SpinnerSize,
};

/// A controlled multiple-choice field backed by a native listbox.
#[component]
pub fn MultiSelector(
    label: String,
    options: Vec<SelectorChoice>,
    value: Vec<String>,
    on_change: EventHandler<Vec<String>>,
    #[props(default)] html_name: Option<String>,
    /// Help text associated with the listbox.
    #[props(default)]
    description: Option<String>,
    /// Caller-owned validation feedback, independent of native validity.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Placement of the validation message.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    /// Show caller-owned loading progress without disabling existing options.
    #[props(default)]
    is_loading: bool,
) -> Element {
    let id = use_hook(|| format!("astryx-multi-selector-{}", current_scope_id().0));
    let is_effectively_required = use_resolved_required(is_required, false);
    let mut seen = HashSet::new();
    let options: Vec<_> = options
        .into_iter()
        .filter(|choice| !choice.value.is_empty() && seen.insert(choice.value.clone()))
        .collect();
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{id}-desc"));
    let severity = status.as_ref().map(|status| status.status_type);
    let status_id = status
        .as_ref()
        .filter(|status| status.message.as_ref().is_some_and(|text| !text.is_empty()))
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let described_by = [description_id.as_deref(), status_id.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    #[cfg(target_arch = "wasm32")]
    let mount = {
        let previous = value.clone();
        let report = use_callback(move |next: Vec<String>| {
            if is_disabled {
                return;
            }
            // Preserve the caller's selection order, then append newly chosen values.
            let mut ordered: Vec<_> = previous
                .iter()
                .filter(|choice| next.contains(choice))
                .cloned()
                .collect();
            for choice in next {
                if !ordered.contains(&choice) {
                    ordered.push(choice);
                }
            }
            on_change.call(ordered);
        });
        let queue = use_hook(|| Rc::new(RefCell::new(None::<VecDeque<Vec<String>>>)));
        use_native_select(use_callback(move |next| {
            // Dispatch after the native event. One drain keeps back-to-back changes in event order.
            let mut pending = queue.borrow_mut();
            if let Some(pending) = pending.as_mut() {
                pending.push_back(next);
                return;
            }
            *pending = Some(VecDeque::from([next]));
            drop(pending);
            let queue = queue.clone();
            spawn(async move {
                loop {
                    let next = queue.borrow_mut().as_mut().and_then(VecDeque::pop_front);
                    let Some(next) = next else {
                        *queue.borrow_mut() = None;
                        break;
                    };
                    report.call(next);
                }
            });
        }))
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mount = {
        let _ = on_change;
        EventHandler::<MountedEvent>::new(|_| {})
    };
    rsx! {
        Field { label, input_id: id.clone(), width, is_required, is_disabled, description, description_id, status, status_variant,
            div { class: "astryx-selector__entry", "data-loading": is_loading.then_some("true"),
            select { id, class: "astryx-selector__control astryx-multi-selector__control", name: html_name,
                multiple: true, required: is_required, disabled: is_disabled,
                "aria-required": is_effectively_required.then_some("true"),
                "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                "aria-busy": is_loading.then_some("true"),
                "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                "data-status": severity.map(InputStatusType::as_str),
                onmounted: mount,
                for choice in options {
                    option { key: "{choice.value}", value: choice.value.clone(), disabled: choice.is_disabled,
                        selected: value.contains(&choice.value),
                        "data-astryx-selected": value.contains(&choice.value).to_string(), "{choice.label}" }
                }
            }
            if is_loading { Spinner { size: SpinnerSize::Small, is_decorative: true } }
            }
        }
    }
}
