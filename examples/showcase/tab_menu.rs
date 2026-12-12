use dioxus::prelude::*;

use astryx_dioxus::{Tab, TabList, TabMenu, TabMenuOption};

#[component]
pub(super) fn TabMenuExamples() -> Element {
    let mut selected = use_signal(|| "settings".to_owned());
    let mut clicks = use_signal(|| 0);
    let mut dragovers = use_signal(|| 0);
    let mut drops = use_signal(|| 0);
    let options = [
        ("settings", "Settings"),
        ("integrations", "Integrations"),
        ("billing", "Billing"),
    ]
    .into_iter()
    .map(|(value, label)| TabMenuOption {
        value: value.into(),
        label: label.into(),
        icon: None,
    })
    .collect();
    rsx! {
        section { id: "tab-menu-examples",
            "data-trigger-clicks": clicks().to_string(),
            "data-trigger-dragovers": dragovers().to_string(),
            "data-trigger-drops": drops().to_string(),
            h2 { "Tab Menu" }
            TabList { value: selected(), on_change: move |next| selected.set(next), label: "Workspace",
                Tab { value: "overview", label: "Overview" }
                Tab { value: "activity", label: "Activity" }
                TabMenu { label: "More", options, "aria-describedby": "tab-menu-example-description",
                    "data-view": "overflow",
                    onclick: move |event: MouseEvent| { clicks += 1; event.prevent_default(); },
                    ondragover: move |event: DragEvent| { dragovers += 1; event.prevent_default(); },
                    ondrop: move |_| drops += 1,
                }
            }
            p { id: "tab-menu-example-description", hidden: true, "Choose a secondary workspace view." }
            button { id: "tab-menu-after", r#type: "button", "After tabs" }
        }
        TabMenuBasic {}
    }
}

#[component]
fn TabMenuBasic() -> Element {
    let mut selected = use_signal(|| "overview".to_owned());
    let options = [("settings", "Settings"), ("billing", "Billing")]
        .into_iter()
        .map(|(value, label)| TabMenuOption {
            value: value.into(),
            label: label.into(),
            icon: None,
        })
        .collect();
    rsx! {
        section { id: "tab-menu-basic",
            h2 { "TabMenu — Basic" }
            TabList { value: selected(), on_change: move |next| selected.set(next), label: "Workspace",
                Tab { value: "overview", label: "Overview" }
                Tab { value: "activity", label: "Activity" }
                TabMenu { label: "More", options }
            }
        }
    }
}
