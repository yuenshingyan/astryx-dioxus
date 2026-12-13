use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, FieldStatusInput, FieldStatusPlacement, InputGroup, InputStatusType,
    ItemLayout, Selector, SelectorChoice, SelectorEntry, SelectorOption, SelectorOptionData,
    SelectorPresentation, SelectorStatusVariant, SelectorVariant, SelectorWithOptions,
};

#[component]
pub(super) fn SelectorExamples() -> Element {
    let mut value = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let mut is_rejected = use_signal(|| false);
    let status = is_rejected().then(|| FieldStatusInput {
        status_type: InputStatusType::Error,
        message: Some("Mango is not available for this order.".into()),
        message_id: Some("selector-fruit-error".into()),
    });
    let options = ["Apple", "Banana", "Orange", "Mango", "Pineapple"]
        .into_iter()
        .map(|fruit| SelectorChoice {
            value: fruit.into(),
            label: fruit.into(),
            is_disabled: false,
        })
        .collect();
    rsx! {
        section { id: "selector-examples",
            h2 { "Selector" }
            form { onsubmit: move |event| event.prevent_default(),
                Selector { label: "Fruit", placeholder: "Select a fruit...", width: Some(300.into()),
                    options, value: value(), html_name: "fruit", is_required: true, is_loading: is_loading(),
                    description: "Choose a fruit for this order.", status, status_variant: FieldStatusPlacement::Detached,
                    on_change: move |next: String| {
                        // Keep Mango uncommitted in this demo to exercise caller rejection.
                        is_rejected.set(next == "Mango");
                        if next != "Mango" { value.set(Some(next)); }
                    },
                }
            }
            button { id: "selector-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            p { "This demo does not accept Mango." }
            RichSelectorPatterns {}
            SelectorContractExamples {}
            SelectorContentExamples {}
        }
    }
}

#[component]
fn SelectorContractExamples() -> Element {
    let mut value = use_signal(|| Some("Editor".to_owned()));
    let mut is_read_only = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    let mut reject = use_signal(|| false);
    let mut last_request = use_signal(String::new);
    rsx! {
        section { id: "selector-contract-fixtures",
            h3 { "Selector — Controlled policies and adaptive presentation" }
            button { id: "selector-contract-readonly", r#type: "button", onclick: move |_| is_read_only.toggle(), "Toggle read-only" }
            button { id: "selector-contract-disabled", r#type: "button", onclick: move |_| is_disabled.toggle(), "Toggle disabled" }
            button { id: "selector-contract-reject", r#type: "button", onclick: move |_| reject.toggle(), "Toggle caller rejection" }
            form { id: "selector-contract-form", onsubmit: move |event| event.prevent_default(),
                SelectorWithOptions { label: "Contract role", options: names(&["Editor", "Viewer"]),
                    value: value(), html_name: "contract-role", has_clear: true, has_search: true,
                    is_read_only: is_read_only(), is_disabled: is_disabled(),
                    disabled_message: "Permission required", presentation: SelectorPresentation::Adaptive,
                    on_change: move |next: Option<String>| {
                        last_request.set(next.clone().unwrap_or_else(|| "null".into()));
                        if !reject() { value.set(next); }
                    },
                }
            }
            output { id: "selector-contract-request", "{last_request}" }
        }
    }
}

#[component]
fn SelectorContentExamples() -> Element {
    let mut is_loading = use_signal(|| false);
    let mut has_custom_text = use_signal(|| false);
    let mut value = use_signal(|| Some("editor".to_owned()));
    let entries = vec![
        "Plain".into(),
        SelectorEntry::Divider,
        SelectorEntry::Section {
            title: "Team".into(),
            options: vec![
                SelectorOptionData {
                    description: Some("Can publish".into()),
                    icon: Some(rsx! { span { "aria-hidden": "true", "★" } }),
                    ..SelectorOptionData::new("editor", "Editor")
                }
                .into(),
                SelectorOptionData {
                    is_disabled: true,
                    ..SelectorOptionData::new("admin", "Admin")
                }
                .into(),
            ],
        },
    ];
    rsx! {
        section { id: "selector-content-fixtures",
            h3 { "Selector — Content and empty states" }
            div { id: "selector-mixed-content",
                SelectorWithOptions { label: "Mixed content", options: entries, value: value(),
                    on_change: move |next| value.set(next), width: Some(300.into()), }
            }
            button { id: "selector-empty-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle empty loading" }
            button { id: "selector-empty-custom", r#type: "button", onclick: move |_| has_custom_text.toggle(), "Toggle custom empty content" }
            div { id: "selector-empty-content",
                SelectorWithOptions { label: "Empty content", options: vec![], value: None,
                    on_change: |_| (), has_search: true, is_loading: is_loading(),
                    empty_text: has_custom_text().then(|| rsx! {
                        strong { "No projects" } span { "aria-hidden": "true", "Hidden empty decoration" }
                    }),
                    empty_search_text: has_custom_text().then(|| rsx! {
                        span { "No matching " em { "projects" } }
                        span { "aria-hidden": "true", "Hidden search decoration" }
                    }),
                }
            }
            div { id: "selector-tall-standalone",
                SelectorWithOptions { label: "Tall standalone", options: names(&["Editor"]),
                    value: Some("Editor".into()), on_change: |_| (), render_option: bare_option,
                    render_value: tall_value, }
            }
            div { id: "selector-tall-grouped",
                InputGroup { label: "Tall grouped",
                    SelectorWithOptions { label: "Tall grouped value", options: names(&["Editor"]),
                        value: Some("Editor".into()), on_change: |_| (), render_option: bare_option,
                        render_value: tall_value, }
                }
            }
        }
    }
}

fn bare_option(option: SelectorOptionData) -> Element {
    rsx! { strong { "Bare {option.label}" } }
}

fn tall_value(option: SelectorOptionData) -> Element {
    rsx! { div { style: "height:100px;line-height:20px", "Custom {option.label}" } }
}

fn names(values: &[&str]) -> Vec<SelectorEntry> {
    values.iter().copied().map(SelectorEntry::from).collect()
}

fn feedback(status_type: InputStatusType, message: Option<&str>) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: message.map(str::to_owned),
        message_id: None,
    }
}

fn visibility_value(option: SelectorOptionData) -> Element {
    rsx! { SelectorOption { label: option.label, description: option.description.map(Into::into), icon: option.icon } }
}

#[component]
fn RichSelectorPatterns() -> Element {
    let mut fruit = use_signal(|| None::<String>);
    let mut team = use_signal(|| None::<String>);
    let mut department = use_signal(|| Some("Engineering".to_owned()));
    let mut office = use_signal(|| None::<String>);
    let mut view = use_signal(|| Some("Week".to_owned()));
    let mut density = use_signal(|| Some("Comfortable".to_owned()));
    let mut condensed = use_signal(|| Some("private".to_owned()));
    let mut full = use_signal(|| Some("private".to_owned()));
    let mut inline = use_signal(|| Some("private".to_owned()));
    let mut grouped = use_signal(|| Some("private".to_owned()));
    let mut role_error = use_signal(|| None::<String>);
    let mut role_warning = use_signal(|| Some("Viewer".to_owned()));
    let mut role_success = use_signal(|| Some("Admin".to_owned()));
    let mut action = use_signal(String::new);
    let visibility: Vec<SelectorEntry> = [
        (
            "private",
            "Private",
            "Only members can access this space and its content.",
        ),
        (
            "public",
            "Public",
            "Anyone at the company can find and join this space.",
        ),
    ]
    .into_iter()
    .map(|(value, label, description)| {
        SelectorOptionData {
            description: Some(description.to_owned()),
            ..SelectorOptionData::new(value, label)
        }
        .into()
    })
    .collect();
    let sections = [
        (
            "North America",
            names(&["New York", "San Francisco", "Seattle"]),
        ),
        ("Europe", names(&["London", "Berlin"])),
        ("Asia Pacific", names(&["Tokyo", "Singapore"])),
    ]
    .into_iter()
    .map(|(title, options)| SelectorEntry::Section {
        title: title.to_owned(),
        options,
    })
    .collect();
    let roles = names(&["Admin", "Editor", "Viewer"]);
    let mut searchable = names(&["Apple", "Banana", "Orange", "Mango", "Pineapple"]);
    if let Some(SelectorEntry::Option(option)) = searchable.get_mut(3) {
        option.is_disabled = true;
    }
    rsx! {
        h3 { "Selector" }
        SelectorWithOptions { label: "Fruit", placeholder: "Select a fruit...", width: Some(300.into()),
            has_search: true, options: searchable, value: fruit(), on_change: move |next| fruit.set(next), }
        h3 { "Selector — Bottom Sheet" }
        SelectorWithOptions { label: "Team", placeholder: "Choose a team", width: Some(320.into()),
            presentation: SelectorPresentation::BottomSheet, options: names(&["Design", "Engineering", "Marketing", "Operations"]),
            value: team(), on_change: move |next| team.set(next), }
        h3 { "Selector — Clearable" }
        SelectorWithOptions { label: "Department", placeholder: "Choose a department...", has_clear: true,
            width: Some(300.into()), options: names(&["Engineering", "Design", "Marketing", "Sales"]),
            value: department(), on_change: move |next| department.set(next), }
        h3 { "Selector — Ghost Toolbar" }
        div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--spacing-2)",
            Button { label: "Today", variant: ButtonVariant::Ghost, onclick: move |_| action.set("Demo: the calendar would jump to today here".into()) }
            SelectorWithOptions { label: "Calendar view", is_label_hidden: true, variant: SelectorVariant::Ghost,
                options: names(&["Day", "Week", "Month"]), value: view(), on_change: move |next| view.set(next), }
            SelectorWithOptions { label: "Density", is_label_hidden: true, variant: SelectorVariant::Ghost,
                options: names(&["Compact", "Comfortable", "Spacious"]), value: density(), on_change: move |next| density.set(next),
                status: feedback(InputStatusType::Warning, Some("This setting affects all users")), status_variant: SelectorStatusVariant::Tooltip, }
            Button { label: "Export", variant: ButtonVariant::Ghost, onclick: move |_| action.set("Demo: an export would start here".into()) }
        }
        h3 { "Selector — Option descriptions" }
        div { id: "selector-visibility-layouts",
            SelectorWithOptions { label: "Visibility", width: Some(320.into()), description: "Default trigger: one line at the size token.",
                options: visibility.clone(), value: condensed(), on_change: move |next| condensed.set(next), }
            SelectorWithOptions { label: "Visibility", width: Some(320.into()), description: "A stacked SelectorOption adds a line.",
                options: visibility.clone(), value: full(), on_change: move |next| full.set(next), render_value: visibility_value, }
            SelectorWithOptions { label: "Visibility", width: Some(320.into()), description: "An inline SelectorOption stays on one line.",
                options: visibility.clone(), value: inline(), on_change: move |next| inline.set(next),
                render_value: |option: SelectorOptionData| rsx! {
                    SelectorOption { label: option.label, description: option.description.map(Into::into), layout: ItemLayout::Inline }
                },
            }
            InputGroup { label: "Visibility",
                SelectorWithOptions { label: "Visibility", width: Some(290.into()), is_label_hidden: true,
                    options: visibility, value: grouped(), on_change: move |next| grouped.set(next), render_value: visibility_value, }
                Button { label: "Save", onclick: move |_| action.set("Demo: your choice would be saved here".into()) }
            }
        }
        p { role: "status", "{action}" }
        h3 { "Selector — Grouped Sections" }
        SelectorWithOptions { label: "Office", placeholder: "Choose an office...", width: Some(300.into()),
            options: sections, value: office(), on_change: move |next| office.set(next), }
        h3 { "Selector — Validation States" }
        SelectorWithOptions { label: "Role", width: Some(300.into()), placeholder: "Choose a role...",
            options: roles.clone(), value: role_error(), on_change: move |next| role_error.set(next),
            status: feedback(InputStatusType::Error, Some("Please select a role")), }
        SelectorWithOptions { label: "Role", width: Some(300.into()), options: roles.clone(),
            value: role_warning(), on_change: move |next| role_warning.set(next),
            status: feedback(InputStatusType::Warning, Some("Viewer has limited access")), }
        SelectorWithOptions { label: "Role", width: Some(300.into()), options: roles,
            value: role_success(), on_change: move |next| role_success.set(next),
            status: feedback(InputStatusType::Success, None), }
    }
}
