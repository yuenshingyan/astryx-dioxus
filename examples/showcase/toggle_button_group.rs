use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    ButtonGroupOrientation, ButtonSize, SpacingStep, StackCrossAlignment, Text, TextColor,
    TextType, ToggleButton, ToggleButtonGroup, ToggleButtonGroupSelection, VStack,
};

#[component]
fn ViewAndStatusFilters(orientation: ButtonGroupOrientation) -> Element {
    let mut view = use_signal(|| Some("grid".to_owned()));
    let mut filters = use_signal(|| vec!["active".to_owned()]);
    rsx! {
        VStack { gap: SpacingStep::Four, align: StackCrossAlignment::Start,
            VStack { gap: SpacingStep::One, align: StackCrossAlignment::Start,
                Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Single select" }
                ToggleButtonGroup { label: "View mode", orientation, selection: ToggleButtonGroupSelection::Single {
                    value: view(), onchange: EventHandler::new(move |next| view.set(next)),
                },
                    ToggleButton { value: "list", label: "List" }
                    ToggleButton { value: "grid", label: "Grid" }
                    ToggleButton { value: "board", label: "Board" }
                }
            }
            VStack { gap: SpacingStep::One, align: StackCrossAlignment::Start,
                Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Multi select" }
                ToggleButtonGroup { label: "Status filters", orientation, selection: ToggleButtonGroupSelection::Multiple {
                    values: filters(), onchange: EventHandler::new(move |next| filters.set(next)),
                },
                    ToggleButton { value: "active", label: "Active" }
                    ToggleButton { value: "pending", label: "Pending" }
                    ToggleButton { value: "closed", label: "Closed" }
                }
            }
        }
    }
}

#[component]
fn ControlledRequests() -> Element {
    let mut single = use_signal(|| Some("grid".to_owned()));
    let mut multiple = use_signal(|| vec!["bold".to_owned()]);
    let mut single_request = use_signal(|| None::<Option<String>>);
    let mut multiple_request = use_signal(|| None::<Vec<String>>);
    let mut member_events = use_signal(|| 0);
    rsx! {
        details { id: "toggle-group-controlled",
            summary { "Controlled selection requests" }
            p { "Requests do not change selection until the caller applies them." }
            ToggleButtonGroup { label: "Deferred view", selection: ToggleButtonGroupSelection::Single {
                value: single(), onchange: EventHandler::new(move |next| single_request.set(Some(next))),
            },
                ToggleButton { id: "toggle-deferred-grid", label: "Deferred grid", value: "grid", is_pressed: false,
                    on_pressed_change: move |_| member_events += 1,
                    pressed_change_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                        member_events += 1;
                        Box::pin(async {})
                    },
                }
                ToggleButton { id: "toggle-deferred-list", label: "Deferred list", value: "list", is_pressed: true }
                ToggleButton { id: "toggle-deferred-disabled", label: "Disabled view", value: "disabled", is_disabled: true }
            }
            ToggleButtonGroup { label: "Deferred formats", selection: ToggleButtonGroupSelection::Multiple {
                values: multiple(), onchange: EventHandler::new(move |next| multiple_request.set(Some(next))),
            },
                ToggleButton { id: "toggle-deferred-bold", label: "Deferred bold", value: "bold" }
                ToggleButton { id: "toggle-deferred-italic", label: "Deferred italic", value: "italic" }
            }
            button { id: "toggle-apply-single", r#type: "button", onclick: move |_| {
                if let Some(next) = single_request() { single.set(next); }
            }, "Apply view request" }
            button { id: "toggle-apply-multiple", r#type: "button", onclick: move |_| {
                if let Some(next) = multiple_request() { multiple.set(next); }
            }, "Apply format request" }
            output { id: "toggle-single-request", "{single_request():?}" }
            output { id: "toggle-multiple-request", "{multiple_request():?}" }
            output { id: "toggle-member-events", "{member_events}" }
        }
    }
}

#[component]
pub(super) fn ToggleButtonGroupExamples() -> Element {
    let mut view = use_signal(|| Some("grid".to_string()));
    let mut formats = use_signal(|| vec!["bold".to_string()]);
    let single = ToggleButtonGroupSelection::Single {
        value: view(),
        onchange: EventHandler::new(move |next| view.set(next)),
    };
    let multiple = ToggleButtonGroupSelection::Multiple {
        values: formats(),
        onchange: EventHandler::new(move |next| formats.set(next)),
    };
    rsx! {
        section { id: "toggle-button-group-examples", "data-astryx-theme": "neutral",
            h2 { "ToggleButtonGroup" }
            ControlledRequests {}
            div { id: "toggle-button-group-showcase",
                h3 { "Toggle Button Group" }
                ViewAndStatusFilters { orientation: ButtonGroupOrientation::Horizontal }
            }
            div { id: "toggle-button-group-vertical",
                h3 { "ToggleButtonGroup — Vertical" }
                ViewAndStatusFilters { orientation: ButtonGroupOrientation::Vertical }
            }
            h3 { "Single selection" }
            ToggleButtonGroup { label: "View mode", id: "toggle-view", selection: single, size: ButtonSize::Small,
                ToggleButton { value: "list", label: "List view", id: "toggle-list", is_icon_only: true, icon: rsx! { span { "≡" } } }
                ToggleButton { value: "grid", label: "Grid view", id: "toggle-grid", is_icon_only: true, icon: rsx! { span { "▦" } } }
                ToggleButton { value: "table", label: "Table view", id: "toggle-table", is_icon_only: true, icon: rsx! { span { "▤" } }, size: ButtonSize::Medium }
            }
            h3 { "Multiple selection" }
            ToggleButtonGroup { label: "Text formatting", id: "toggle-formats", selection: multiple,
                ToggleButton { value: "bold", label: "Bold", id: "toggle-bold" }
                ToggleButton { value: "italic", label: "Italic", id: "toggle-italic" }
                ToggleButton { value: "underline", label: "Underline" }
                ToggleButton { value: "strikethrough", label: "Strikethrough" }
            }
            h3 { "Disabled vertical group" }
            ToggleButtonGroup { label: "Unavailable views", id: "toggle-disabled-group", orientation: ButtonGroupOrientation::Vertical, is_disabled: true,
                selection: ToggleButtonGroupSelection::Single { value: None, onchange: EventHandler::new(|_| {}) },
                ToggleButton { value: "table", label: "Unavailable table" }
                ToggleButton { label: "Unavailable standalone" }
            }
        }
    }
}
