//! Controls for the pinned hook, Dialog and TabList diagnostic owners.

use dioxus::prelude::*;

use astryx_dioxus::{
    Dialog, DialogHeader, STYLES, Tab, TabList, TabListMode, TabMode, use_dev_warning_when,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_shown = use_signal(|| true);
    rsx! {
        style { "{STYLES}" }
        main {
            h1 { "Runtime warning owners" }
            button { id: "toggle-owner", onclick: move |_| is_shown.toggle(), "Mount or remove owners" }
            if is_shown() { WarningOwner {} }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TabContent {
    TabsOnly,
    Button,
    Span,
}

#[derive(Clone, Copy, PartialEq)]
enum DialogName {
    Missing,
    EmptyLabel,
    Header,
}

#[component]
fn WarningOwner() -> Element {
    let mut should_warn = use_signal(|| false);
    let mut is_second_message = use_signal(|| false);
    let mut tab_content = use_signal(|| TabContent::TabsOnly);
    let mut tab_mode = use_signal(|| TabListMode::Panels);
    let mut tab_value = use_signal(|| "one".to_owned());
    let mut dialog_name = use_signal(|| DialogName::Missing);
    let mut is_dialog_open = use_signal(|| false);
    let mut is_inline = use_signal(|| false);
    let message = if is_second_message() {
        "Second"
    } else {
        "First"
    };
    use_dev_warning_when("WarningProbe", message, should_warn());
    let label = (dialog_name() == DialogName::EmptyLabel).then(String::new);
    rsx! {
        section { id: "warning-owner",
            button { id: "toggle-warning", onclick: move |_| should_warn.toggle(), "Toggle warning condition" }
            button { id: "change-message", onclick: move |_| is_second_message.toggle(), "Change warning message" }
            output { id: "warning-message", "{message}" }
            output { id: "warning-condition", "{should_warn()}" }
            button { id: "tabs-valid", onclick: move |_| tab_content.set(TabContent::TabsOnly), "Only tabs" }
            button { id: "tabs-button", onclick: move |_| tab_content.set(TabContent::Button), "Add non-tab button" }
            button { id: "tabs-span", onclick: move |_| tab_content.set(TabContent::Span), "Add non-tab span" }
            button { id: "tabs-navigation", onclick: move |_| tab_mode.set(TabListMode::Navigation), "Navigation pattern" }
            button { id: "tabs-panels", onclick: move |_| tab_mode.set(TabListMode::Panels), "Panels pattern" }
            section { id: "warnings-tabs",
                TabList { value: tab_value(), on_change: move |value| tab_value.set(value), mode: tab_mode(), label: "Diagnostic tabs",
                    Tab { value: "one", label: "One", mode: TabMode::Panel { panel_id: "warning-panel".to_owned() } }
                    match tab_content() {
                        TabContent::TabsOnly => rsx! {},
                        TabContent::Button => rsx! { button { id: "non-tab", "Not a tab" } },
                        TabContent::Span => rsx! { span { id: "non-tab", "Not a tab" } },
                    }
                }
            }
            div { id: "warning-panel", role: "tabpanel", "aria-label": "One panel", "Panel content" }
            button { id: "dialog-unnamed", onclick: move |_| dialog_name.set(DialogName::Missing), "Omit dialog name" }
            button { id: "dialog-empty-label", onclick: move |_| dialog_name.set(DialogName::EmptyLabel), "Explicit empty label" }
            button { id: "dialog-header", onclick: move |_| dialog_name.set(DialogName::Header), "Name dialog with header" }
            button { id: "dialog-inline", onclick: move |_| is_inline.set(true), "Inline preview" }
            button { id: "dialog-modal", onclick: move |_| is_inline.set(false), "Modal dialog" }
            button { id: "dialog-open", onclick: move |_| is_dialog_open.set(true), "Open dialog" }
            Dialog { is_open: is_dialog_open(), on_open_change: move |open| is_dialog_open.set(open), is_inline: is_inline(), label,
                if dialog_name() == DialogName::Header {
                    DialogHeader { title: rsx! { "Named dialog" } }
                }
                p { "Diagnostic example content" }
                button { id: "dialog-close", onclick: move |_| is_dialog_open.set(false), "Close dialog" }
            }
        }
    }
}
