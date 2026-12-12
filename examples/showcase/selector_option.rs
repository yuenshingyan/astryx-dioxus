use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Icon, IconSize, ItemLayout, SelectorOption, SelectorOptionData, SelectorWithOptions,
};

const ROLES: [(&str, &str, &str); 4] = [
    ("admin", "Admin", "Full access to all resources"),
    ("editor", "Editor", "Can edit and publish content"),
    ("viewer", "Viewer", "Read-only access"),
    ("billing", "Billing", "Manage plans and payments"),
];

fn role_icon() -> Element {
    rsx! {
        Icon { size: IconSize::Small, color: "secondary", icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                path { stroke_linecap: "round", stroke_linejoin: "round",
                    d: "M15.75 6a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0ZM4.501 20.118a7.5 7.5 0 0 1 14.998 0A17.933 17.933 0 0 1 12 21.75c-2.676 0-5.216-.584-7.499-1.632Z",
                }
            }
        } }
    }
}

#[component]
fn RoleSelector(has_icon: bool, #[props(default)] is_admin_disabled: bool) -> Element {
    let mut value = use_signal(|| Some("editor".to_owned()));
    let count = if has_icon {
        ROLES.len()
    } else {
        ROLES.len() - 1
    };
    let options = ROLES
        .into_iter()
        .take(count)
        .map(|(value, label, description)| {
            SelectorOptionData {
                description: Some(description.to_owned()),
                is_disabled: is_admin_disabled && value == "admin",
                ..SelectorOptionData::new(value, label)
            }
            .into()
        })
        .collect();

    rsx! {
        SelectorWithOptions { label: "Role", options, value: value(), on_change: move |next| value.set(next),
            width: Some(300.into()), placeholder: "Assign a role...",
            render_option: move |option: SelectorOptionData| rsx! {
                SelectorOption { label: option.label, description: option.description.map(Into::into),
                    icon: has_icon.then(role_icon), }
            },
        }
    }
}

#[component]
pub(super) fn SelectorOptionExamples() -> Element {
    rsx! {
        section { id: "selector-option-examples",
            h2 { "SelectorOption" }
            div { id: "selector-option-showcase",
                h3 { "Selector Option" }
                RoleSelector { has_icon: true }
            }
            div { id: "selector-option-basic",
                h3 { "SelectorOption — Basic" }
                RoleSelector { has_icon: false }
            }
            div { id: "selector-option-ownership",
                h3 { "Owning row interaction" }
                RoleSelector { has_icon: false, is_admin_disabled: true }
            }
            h3 { "Layout and content slots" }
            div { id: "selector-option-descriptions", style: "max-width:200px",
                SelectorOption { label: "Private" }
                SelectorOption { label: "Private", description: Some("Only members can access this space and its content.".into()) }
                SelectorOption { label: "Public", description: Some("Anyone at the company can find and join this space.".into()),
                    layout: ItemLayout::Inline, end_content: rsx! { Badge { label: "Default" } },
                }
            }
        }
    }
}
