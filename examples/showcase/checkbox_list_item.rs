use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{CheckboxIndicatorState, CheckboxList, CheckboxListItem, ItemAlign, List};

#[component]
pub(super) fn CheckboxListItemExamples() -> Element {
    rsx! {
        section { id: "checkbox-list-item-examples",
            h2 { "CheckboxListItem examples" }
            h3 { "CheckboxListItem — Basic" }
            EmailPreferences { id: "checkbox-list-item-basic", has_dividers: false }
            h3 { "CheckboxListItem" }
            EmailPreferences { id: "checkbox-list-item-showcase", has_dividers: true }
            CheckboxListItemInteractions {}
            CheckboxListItemClosureExample {}
        }
    }
}

#[component]
fn EmailPreferences(id: &'static str, has_dividers: bool) -> Element {
    let mut selection = use_signal(|| {
        let mut selected = vec![String::from("updates")];
        if has_dividers {
            selected.push(String::from("security"));
        }
        selected
    });
    rsx! {
        CheckboxList { id, label: "Email preferences", value: selection(), on_change: move |next| selection.set(next), has_dividers,
            for (identity, label, description) in [
                ("updates", "Product updates", "New features and improvements"),
                ("security", "Security alerts", "Important account security notifications"),
                ("marketing", "Marketing", "Tips, offers, and promotions"),
            ] {
                CheckboxListItem { key: "{identity}", value: identity.to_owned(), label, description: Some(description.into()) }
            }
            if has_dividers {
                CheckboxListItem { value: "beta", label: "Beta program", description: Some("Currently closed to new members".into()), is_disabled: true }
            }
        }
    }
}

#[component]
fn CheckboxListItemInteractions() -> Element {
    let mut standalone = use_signal(|| CheckboxIndicatorState::Indeterminate);
    let mut row_requests = use_signal(|| 0);
    let mut extras = use_signal(|| 0);
    let mut selection = use_signal(Vec::<String>::new);
    let mut change_requests = use_signal(|| 0);
    let mut completions = use_signal(Vec::<(u32, document::Eval)>::new);
    rsx! {
        h3 { "Rich content and alignment" }
        div { id: "checkbox-list-item-standalone",
            List {
                CheckboxListItem { id: "checkbox-list-item-rich", is_checked: standalone(),
                    on_check: move |checked| {
                        row_requests += 1;
                        standalone.set(if checked { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked });
                    },
                    label: rsx! { span { "Policy updates " a { href: "#checkbox-list-item-standalone", "Learn more" } } },
                    description: Some(rsx! { span { "Notifications " button { r#type: "button", onclick: move |_| extras += 1, "Details" } } }.into()),
                    end_content: rsx! { button { r#type: "button", onclick: move |_| extras += 1, "Manage" } },
                }
                CheckboxListItem { id: "checkbox-list-item-loading", label: "Saving your preferences", is_loading: true,
                    on_check: move |_| row_requests += 1,
                }
            }
            output { id: "checkbox-list-item-counts", "{row_requests}:{extras}" }
        }
        div { id: "checkbox-list-item-alignment", style: "inline-size: 16rem; max-inline-size: 100%;",
            List {
                for (name, align) in [("center", ItemAlign::Center), ("start", ItemAlign::Start), ("first-line", ItemAlign::FirstLine)] {
                    CheckboxListItem { key: "{name}", align,
                        label: rsx! { span { style: "line-height: 32px;", "A longer notification label that wraps onto multiple lines" } },
                        description: Some("Delivery settings".into()),
                    }
                }
            }
        }
        h3 { "Pending preference change" }
        CheckboxList { id: "checkbox-list-item-pending", label: "Sync options", value: selection(),
            on_change: move |_| change_requests += 1,
            change_action: move |next: Vec<String>| -> Pin<Box<dyn Future<Output = ()>>> {
                let request = *change_requests.peek();
                Box::pin(async move {
                    let eval = document::eval("return await dioxus.recv();");
                    completions.write().push((request, eval));
                    if matches!(eval.join::<bool>().await, Ok(true)) {
                        selection.set(next);
                    }
                    completions.write().retain(|(id, _)| *id != request);
                })
            },
            CheckboxListItem { id: "checkbox-list-item-sync", label: "Sync preferences", value: "sync",
                is_checked: CheckboxIndicatorState::Indeterminate, on_check: move |_| row_requests += 1,
            }
            CheckboxListItem { id: "checkbox-list-item-backup", label: "Back up preferences", value: "backup" }
        }
        button { id: "checkbox-list-item-settle", r#type: "button", disabled: completions.read().is_empty(),
            onclick: move |_| { if let Some((_, eval)) = completions.peek().first() { let _ = eval.send(false); } },
            "Keep previous preferences"
        }
        button { id: "checkbox-list-item-accept", r#type: "button", disabled: completions.read().is_empty(),
            onclick: move |_| { if let Some((_, eval)) = completions.peek().first() { let _ = eval.send(true); } },
            "Save preferences"
        }
        output { id: "checkbox-list-item-change-requests", "{change_requests}" }
    }
}

#[component]
fn CheckboxListItemClosureExample() -> Element {
    let mut state = use_signal(|| CheckboxIndicatorState::Indeterminate);
    let mut requests = use_signal(Vec::<bool>::new);
    let mut previews = use_signal(|| 0);
    let requests_text = format!("{:?}", requests());
    rsx! {
        h3 { "Standalone rich label controls" }
        CheckboxList { id: "checkbox-list-item-closure", label: "Standalone delivery",
            CheckboxListItem {
                label: rsx! { span {
                    "Delivery "
                    button { r#type: "button", onclick: move |_| previews += 1, "Preview" }
                } },
                "aria-label": "Delivery Preview option",
                description: Some("Choose delivery updates".into()),
                end_content: rsx! { span { "Optional" } },
                is_checked: state(),
                on_check: move |checked| {
                    requests.write().push(checked);
                    state.set(if checked { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked });
                },
            }
        }
        output { id: "checkbox-list-item-closure-requests", "{requests_text}" }
        output { id: "checkbox-list-item-closure-previews", "{previews}" }
    }
}
