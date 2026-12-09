use dioxus::prelude::*;

use astryx_dioxus::{Calendar, UseInputContainerOptions, use_input_container};

#[component]
pub(super) fn UseInputContainerExamples() -> Element {
    rsx! {
        section { id: "use-input-container-examples",
            h2 { "useInputContainer" }
            h3 { "Search wrapper" }
            SearchWrapper {}
            h3 { "Focus and activation" }
            ControlWrapper { id: "notes", label: "Notes", control: ExampleControl::TextArea }
            ControlWrapper { id: "quantity", label: "Quantity", control: ExampleControl::Number }
            ControlWrapper { id: "subscribe", label: "Subscribe", control: ExampleControl::Checkbox }
            ControlWrapper { id: "delivery", label: "Standard delivery", control: ExampleControl::Radio }
            ControlWrapper { id: "attachment", label: "Attach a file", control: ExampleControl::File }
            h3 { "Calendar wrapper" }
            CalendarWrapper {}
            p { id: "uic-search-help", "Search by project name." }
        }
    }
}

#[component]
fn SearchWrapper() -> Element {
    let mut container_ref = use_signal(|| None);
    let mut input_ref = use_signal(|| None);
    let mut is_disabled = use_signal(|| false);
    let mut query = use_signal(|| String::from("Design systems"));
    let delegation = use_input_container(UseInputContainerOptions {
        is_disabled: is_disabled(),
        ..UseInputContainerOptions::new(container_ref, input_ref)
    });
    rsx! {
        label { r#for: "uic-search-input", "Search projects" }
        div { id: "uic-search-wrapper", class: "astryx-text-input", "data-pressable-container": "true",
            "data-delegation-disabled": is_disabled().then_some("true"),
            onmounted: move |event| container_ref.set(Some(event)),
            onclick: delegation.on_click,
            onmouseup: delegation.on_mouse_up,
            span { id: "uic-search-icon", class: "astryx-text-input__icon", "aria-hidden": "true", "⌕" }
            input { id: "uic-search-input", class: "astryx-text-input-control", r#type: "search", value: query(),
                aria_describedby: "uic-search-status",
                onmounted: move |event| input_ref.set(Some(event)),
                oninput: move |event| query.set(event.value()),
            }
            span { id: "uic-search-status", "Ready" }
            button { id: "uic-clear", r#type: "button", onclick: move |_| query.set(String::new()),
                span { "Clear search" }
            }
            a { id: "uic-help", href: "#uic-search-help", span { "Search help" } }
        }
        label {
            input { id: "uic-disable", r#type: "checkbox", checked: is_disabled(),
                onchange: move |event| is_disabled.set(event.checked()),
            }
            "Disable search wrapper delegation"
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ExampleControl {
    TextArea,
    Number,
    Checkbox,
    Radio,
    File,
}

impl ExampleControl {
    fn input_type(self) -> Option<&'static str> {
        match self {
            Self::TextArea => None,
            Self::Number => Some("number"),
            Self::Checkbox => Some("checkbox"),
            Self::Radio => Some("radio"),
            Self::File => Some("file"),
        }
    }
}

#[component]
fn ControlWrapper(id: &'static str, label: &'static str, control: ExampleControl) -> Element {
    let mut container_ref = use_signal(|| None);
    let mut input_ref = use_signal(|| None);
    let delegation = use_input_container(UseInputContainerOptions::new(container_ref, input_ref));
    rsx! {
        label { r#for: "uic-{id}-input", "{label}" }
        div { id: "uic-{id}-wrapper", "data-pressable-container": "true",
            style: "display: flex; align-items: center; gap: 1rem; padding: 0.75rem;",
            onmounted: move |event| container_ref.set(Some(event)),
            onclick: delegation.on_click,
            onmouseup: delegation.on_mouse_up,
            span { id: "uic-{id}-chrome", "aria-hidden": "true", "•" }
            if let Some(input_type) = control.input_type() {
                input { id: "uic-{id}-input", r#type: input_type,
                    onmounted: move |event| input_ref.set(Some(event)),
                }
            } else {
                textarea { id: "uic-{id}-input", onmounted: move |event| input_ref.set(Some(event)) }
            }
        }
    }
}

#[component]
fn CalendarWrapper() -> Element {
    let mut container_ref = use_signal(|| None);
    let mut input_ref = use_signal(|| None);
    let mut is_open = use_signal(|| false);
    let mut selected = use_signal(|| Some("2026-04-15".to_owned()));
    let delegation = use_input_container(UseInputContainerOptions::new(container_ref, input_ref));
    rsx! {
        label { r#for: "uic-date-input", "Delivery date" }
        div { id: "uic-date-wrapper", class: "astryx-text-input", "data-pressable-container": "true",
            onmounted: move |event| container_ref.set(Some(event)),
            onclick: delegation.on_click,
            onmouseup: delegation.on_mouse_up,
            span { id: "uic-date-chrome", class: "astryx-text-input__icon", "aria-hidden": "true", "▦" }
            input { id: "uic-date-input", class: "astryx-text-input-control", r#type: "text",
                readonly: true, value: selected().unwrap_or_default(),
                role: "combobox", aria_haspopup: "dialog", aria_controls: "uic-date-picker",
                aria_expanded: is_open(),
                onmounted: move |event| input_ref.set(Some(event)),
                onclick: move |_| is_open.set(true),
            }
            button { id: "uic-calendar-toggle", r#type: "button", aria_controls: "uic-date-picker",
                aria_expanded: is_open(), onclick: move |_| is_open.toggle(),
                span { "Toggle calendar" }
            }
        }
        div { id: "uic-date-picker", role: "dialog", aria_label: "Delivery calendar", hidden: !is_open(),
            if is_open() {
                Calendar { value: selected(), on_change: move |date| selected.set(Some(date)) }
            }
        }
    }
}
