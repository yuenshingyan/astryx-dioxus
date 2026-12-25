use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::closure::Closure;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::Window;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Function, Object, Reflect};

use astryx_dioxus::{
    BaseTypeaheadOption, Button, ButtonSize, FieldStatusInput, FieldStatusPlacement,
    InputStatusType, SelectorPresentation, TokenizerChange, TokenizerEdit, TokenizerHandle,
    TokenizerListboxRenderProps, TokenizerMenu, TokenizerOverflowBehavior, TokenizerSearchFuture,
    TokenizerSearchRequest, TokenizerSearchSource, TokenizerStatusVariant,
    TokenizerTokenRenderProps, TokenizerWithClear, TokenizerWithOptions,
};

#[cfg(target_arch = "wasm32")]
use super::demo_async::{Settlement, wait_for};

#[component]
pub(super) fn TokenizerExamples() -> Element {
    let options: Vec<_> = [
        "Design",
        "Engineering",
        "Marketing",
        "Product",
        "Research",
        "Sales",
    ]
    .into_iter()
    .enumerate()
    .map(|(index, label)| BaseTypeaheadOption {
        id: (index + 1).to_string(),
        label: label.into(),
        description: None,
    })
    .collect();
    let mut tags = use_signal(|| options[..2].to_vec());
    let source = TokenizerSearchSource::Local(use_callback({
        let options = options.clone();
        move |request: TokenizerSearchRequest| {
            let query = request.query.to_lowercase();
            options
                .iter()
                .filter(|item| item.label.to_lowercase().contains(&query))
                .cloned()
                .collect()
        }
    }));
    let mut value = use_signal(|| options[..2].to_vec());
    let mut change_count = use_signal(|| 0);
    let mut last_change = use_signal(String::new);
    let status = (value.read().len() < 2).then(|| FieldStatusInput {
        status_type: InputStatusType::Error,
        message: Some("Select at least two tags.".into()),
        message_id: None,
    });
    rsx! {
        section { id: "tokenizer-examples",
            h2 { "Tokenizer" }
            TokenizerWithOptions { label: "Tags", id: "tokenizer-tags", search_source: source, value: tags(),
                width: Some(400.into()), placeholder: "Search...", on_change: move |(next, _)| tags.set(next),
            }
            TokenizerOptionsExamples { }
            TokenizerClosureExamples { }
            TokenizerSearchContractExamples { }
            TokenizerInteractionContracts { }
            h3 { "Tokenizer — Form Validation" }
            form { id: "tokenizer-validation", onsubmit: move |event| event.prevent_default(),
                TokenizerWithClear { label: "Tags", options, value: value(), placeholder: "Search...", html_name: "tags",
                    width: Some(400.into()), has_entries_on_focus: true,
                    description: "Choose tags for the project.", status, status_variant: FieldStatusPlacement::Detached,
                    on_change: move |(next, change): (Vec<BaseTypeaheadOption>, TokenizerChange)| {
                        value.set(next);
                        change_count += 1;
                        last_change.set(match change {
                            TokenizerChange::Add(item) => format!("Added {}", item.label),
                            TokenizerChange::Remove(item) => format!("Removed {}", item.label),
                        });
                    },
                }
                if change_count() > 0 {
                    p { id: "tokenizer-last-change", "Change {change_count}: {last_change}" }
                }
            }
        }
    }
}

fn items(labels: &[&str]) -> Vec<BaseTypeaheadOption> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| BaseTypeaheadOption {
            id: (index + 1).to_string(),
            label: (*label).into(),
            description: None,
        })
        .collect()
}

#[component]
fn TokenizerOptionsExamples() -> Element {
    let users = items(&[
        "Alice Johnson",
        "Bob Smith",
        "Charlie Brown",
        "Diana Prince",
        "Eve Williams",
    ]);
    let skills = items(&[
        "React",
        "TypeScript",
        "GraphQL",
        "Node.js",
        "Python",
        "Rust",
        "Go",
        "Swift",
    ]);
    let mut clear_inline = use_signal(|| users[..2].to_vec());
    let mut clear_sheet = use_signal(|| users[..2].to_vec());
    let mut sheet_saves = use_signal(|| 0);
    let mut tags = use_signal(Vec::new);
    let mut members = use_signal(Vec::new);
    let mut action = use_signal(|| vec![users[0].clone(), users[2].clone()]);
    let mut applied = use_signal(|| None::<usize>);
    let mut icon_selection = use_signal(|| vec![users[0].clone(), users[2].clone()]);
    let mut top_skills = use_signal(|| skills[..2].to_vec());
    let remaining = 3_usize.saturating_sub(top_skills.read().len());
    rsx! {
        div { style: "display:grid;gap:1rem;max-width:400px",
            h3 { "Tokenizer — Clear" }
            p { "Clear selections inline or use the sheet’s Clear all and Save actions." }
            TokenizerWithOptions { id: "tokenizer-clear-inline", label: "Team Members (inline)", presentation: SelectorPresentation::Popover,
                value: clear_inline(), options: users.clone(), has_clear: true, placeholder: "Search people...",
                on_change: move |(next, _)| clear_inline.set(next),
            }
            form { id: "tokenizer-sheet-example", onsubmit: move |event| event.prevent_default(),
                TokenizerWithOptions { label: "Team Members (sheet)", id: "tokenizer-clear-sheet", "data-example": "sheet-trigger",
                    presentation: SelectorPresentation::BottomSheet, value: clear_sheet(), options: users.clone(),
                    placeholder: "Search people...", html_name: "team", on_change: move |(next, _): (Vec<BaseTypeaheadOption>, TokenizerEdit)| {
                        clear_sheet.set(next);
                        sheet_saves += 1;
                    },
                }
                p { id: "tokenizer-sheet-saves", "Saves: {sheet_saves}" }
            }
            h3 { "Tokenizer — Creatable" }
            TokenizerWithOptions { id: "tokenizer-free-text", label: "Tags", value: tags(), has_create: true, placeholder: "Type a tag and press Enter...", on_change: move |(next, _)| tags.set(next) }
            TokenizerWithOptions { id: "tokenizer-create-search", label: "Team Members", value: members(), options: users.clone(), has_create: true, has_entries_on_focus: true,
                placeholder: "Search or type a new name...", on_change: move |(next, _)| members.set(next) }
            h3 { "Tokenizer — End Content" }
            TokenizerWithOptions { id: "tokenizer-inline-action", label: "Team Members", value: action(),
                options: items(&["Alice Johnson", "Bob Smith", "Charlie Brown", "Diana Prince", "Eve Williams", "Frank Miller"]),
                placeholder: "Search people...",
                presentation: SelectorPresentation::Popover,
                on_change: move |(next, _)| action.set(next), end_content: rsx! {
                    Button { label: "Apply", size: ButtonSize::Small, onclick: move |_| applied.set(Some(action.peek().len())) }
                },
            }
            if let Some(count) = applied() { p { id: "tokenizer-applied", "Applied {count} team members" } }
            h3 { "Tokenizer — Icon" }
            TokenizerWithOptions { id: "tokenizer-search-icon", label: "Team Members", value: icon_selection(), options: users.clone(), placeholder: "Search people...",
                on_change: move |(next, _)| icon_selection.set(next), start_icon: rsx! {
                    svg { width: "16", height: "16", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", "aria-hidden": "true",
                        circle { cx: "10", cy: "10", r: "6" }
                        path { d: "m15 15 6 6" }
                    }
                },
            }
            h3 { "Tokenizer — Max Entries" }
            p { id: "tokenizer-skills-remaining", "Limited to 3 selections — {remaining} remaining" }
            TokenizerWithOptions { id: "tokenizer-top-skills", label: "Top Skills", value: top_skills(), options: skills, max_entries: 3_usize,
                description: "Choose up to 3 skills", placeholder: "Search skills...", on_change: move |(next, _)| top_skills.set(next) }
            h3 { "Tokenizer — Overflow" }
            OverflowExample { label: "Inline Overflow", behavior: TokenizerOverflowBehavior::UnfocusedInline,
                users: items(&["Alice Johnson", "Bob Smith", "Charlie Brown", "Diana Prince", "Eve Williams", "Frank Miller"]) }
            OverflowExample { label: "Layer Overflow", behavior: TokenizerOverflowBehavior::UnfocusedLayer,
                users: items(&["Alice Johnson", "Bob Smith", "Charlie Brown", "Diana Prince", "Eve Williams", "Frank Miller"]) }
            h3 { "Tokenizer — States" }
            TokenizerWithOptions { label: "Disabled field", value: vec![users[0].clone(), users[2].clone()], is_disabled: true, on_change: |_| {} }
            StatusExample { label: "Error message", users: users.clone(), initial: vec![], severity: InputStatusType::Error, message: "At least one reviewer is required" }
            StatusExample { label: "Warning message", users: users.clone(), initial: vec![users[0].clone()], severity: InputStatusType::Warning, message: "Consider adding at least 2 approvers" }
            StatusExample { label: "Success message", initial: vec![users[1].clone(), users[3].clone()], users, severity: InputStatusType::Success, message: "All required reviewers added" }
        }
    }
}

#[component]
fn OverflowExample(
    label: String,
    behavior: TokenizerOverflowBehavior,
    users: Vec<BaseTypeaheadOption>,
) -> Element {
    let mut value = use_signal(|| users.clone());
    rsx! {
        TokenizerWithOptions { label, value: value(), options: users, token_overflow_behavior: behavior,
            presentation: SelectorPresentation::Popover,
            placeholder: "Add more...", on_change: move |(next, _)| value.set(next) }
    }
}

#[component]
fn StatusExample(
    label: String,
    users: Vec<BaseTypeaheadOption>,
    initial: Vec<BaseTypeaheadOption>,
    severity: InputStatusType,
    message: String,
) -> Element {
    let mut value = use_signal(|| initial);
    rsx! {
        TokenizerWithOptions { label, value: value(), options: users, is_required: severity == InputStatusType::Error,
            status: FieldStatusInput { status_type: severity, message: Some(message), message_id: None },
            placeholder: "Search people...", on_change: move |(next, _)| value.set(next) }
    }
}

#[component]
fn TokenizerInteractionContracts() -> Element {
    let choices = items(&["Alpha", "Beta", "Gamma"]);
    let mut value = use_signal(Vec::new);
    let mut custom = use_signal(|| choices[..1].to_vec());
    let mut handle = use_signal(|| None::<TokenizerHandle>);
    let mut switch_handle = use_signal(|| None::<TokenizerHandle>);
    let mut is_dialog = use_signal(|| false);
    let mut reports = use_signal(Vec::<bool>::new);
    let mut actions = use_signal(|| 0_usize);
    let wrapper = use_callback(move |props: TokenizerListboxRenderProps| {
        rsx! {
            p { id: "tokenizer-wrapper-state", "{props.query}|{props.is_busy}|{props.is_empty_search}" }
            {props.listbox}
            button { id: "tokenizer-wrapper-close", onclick: move |_| props.close.call(()), "Close results" }
        }
    });
    let dialog = use_callback(move |close: EventHandler<()>| {
        rsx! {
            button { id: "tokenizer-dialog-close", onclick: move |_| close.call(()), "Close dialog" }
        }
    });
    rsx! {
        section { id: "tokenizer-interaction-contracts",
            h3 { "Tokenizer — Inline interaction contracts" }
            for command in ["focus", "blur", "open", "close"] {
                button { id: "tokenizer-command-{command}", r#type: "button",
                    onclick: move |_| {
                        if let Some(handle) = handle() {
                            match command {
                                "focus" => handle.focus.call(()),
                                "blur" => handle.blur.call(()),
                                "open" => handle.open.call(()),
                                _ => handle.close.call(()),
                            }
                        }
                    }, "{command}"
                }
            }
            TokenizerWithOptions { id: "tokenizer-interaction", label: "Interaction tags",
                presentation: SelectorPresentation::Popover, options: choices.clone(), value: value(),
                placeholder: "Choose tags", description: "Choose a category", label_tooltip: "Category help",
                has_entries_on_focus: true, menu: TokenizerMenu::Listbox(wrapper),
                on_handle: move |next| handle.set(Some(next)),
                on_open_change: move |state| reports.write().push(state),
                on_change: move |(next, _)| value.set(next),
            }
            p { id: "tokenizer-open-reports", "{reports():?}" }
            TokenizerWithOptions { id: "tokenizer-role-switch", label: "Switch tags",
                presentation: SelectorPresentation::Popover, options: choices.clone(), value: vec![],
                has_entries_on_focus: true,
                menu: if is_dialog() { TokenizerMenu::Dialog(dialog) } else { TokenizerMenu::Results },
                on_handle: move |next| switch_handle.set(Some(next)),
                on_change: move |_| {
                    is_dialog.set(true);
                    if let Some(handle) = switch_handle() { handle.open.call(()); }
                },
            }
            TokenizerWithOptions { id: "tokenizer-custom-render", label: "Custom tags",
                presentation: SelectorPresentation::Popover, options: choices.clone(), value: custom(),
                has_entries_on_focus: true,
                on_change: move |(next, _)| custom.set(next),
                render_token: move |props: TokenizerTokenRenderProps| rsx! {
                    button { "data-custom-token": props.item.id, onclick: move |event| {
                        if let Some(remove) = props.on_remove { remove.call(event); }
                    }, "Custom {props.item.label}" }
                },
                render_item: move |item: BaseTypeaheadOption| rsx! {
                    button { r#type: "button", tabindex: -1, "Custom result {item.label}" }
                },
                start_icon: rsx! { span { "data-leading-node": "true", "@" } },
                end_content: rsx! {
                    span { id: "tokenizer-end-count", "{custom().len()} selected" }
                    button { id: "tokenizer-end-action", onclick: move |_| actions += 1, "Apply" }
                },
            }
            p { id: "tokenizer-end-actions", "{actions}" }
            for (name, overflow, reason) in [
                ("ordinary", TokenizerOverflowBehavior::None, None),
                ("layer", TokenizerOverflowBehavior::UnfocusedLayer, None),
                ("reason", TokenizerOverflowBehavior::UnfocusedLayer, Some("Permission required".to_string())),
            ] {
                button { id: "tokenizer-before-{name}", "Before {name}" }
                TokenizerWithOptions { id: "tokenizer-disabled-{name}", label: "Disabled {name}",
                    presentation: SelectorPresentation::Popover, options: choices.clone(), value: vec![],
                    is_disabled: true, disabled_message: reason, token_overflow_behavior: overflow,
                    has_entries_on_focus: true, on_change: move |_| actions += 100,
                }
                button { id: "tokenizer-after-{name}", "After {name}" }
            }
        }
    }
}

#[component]
fn TokenizerClosureExamples() -> Element {
    let choices = items(&["Alpha", "Beta", "Gamma"]);
    let mut value = use_signal(|| choices[..2].to_vec());
    let mut should_accept = use_signal(|| false);
    let mut calls = use_signal(|| 0_usize);
    let mut metadata = use_signal(String::new);
    let mut proposed = use_signal(String::new);
    rsx! {
        section { id: "tokenizer-closure",
            h3 { "Tokenizer — Controlled edits" }
            button { id: "tokenizer-accept", r#type: "button", onclick: move |_| should_accept.toggle(),
                if should_accept() { "Accepting edits" } else { "Rejecting edits" }
            }
            form { id: "tokenizer-controlled-form", onsubmit: move |event| event.prevent_default(),
                TokenizerWithOptions { id: "tokenizer-controlled", label: "Controlled tokens",
                    presentation: SelectorPresentation::Popover, value: value(), options: choices,
                    html_name: "chosen", has_create: true,
                    on_change: move |(next, edit): (Vec<BaseTypeaheadOption>, TokenizerEdit)| {
                        let (kind, item) = match edit {
                            TokenizerEdit::Add(item) => ("add", item),
                            TokenizerEdit::Create(item) => ("create", item),
                            TokenizerEdit::Remove(item) => ("remove", item),
                            TokenizerEdit::Reorder(item) => ("reorder", item),
                        };
                        calls += 1;
                        metadata.set(format!("{kind}|{}|{}", item.id, item.label));
                        proposed.set(next.iter().map(|item| item.id.as_str()).collect::<Vec<_>>().join(","));
                        if should_accept() { value.set(next); }
                    },
                }
            }
            output { id: "tokenizer-edit", "{metadata}" }
            output { id: "tokenizer-proposed", "{proposed}" }
            output { id: "tokenizer-calls", "{calls}" }
            h3 { "Tokenizer — Status placement" }
            for (name, variant) in [
                ("attached", TokenizerStatusVariant::Attached),
                ("detached", TokenizerStatusVariant::Detached),
                ("tooltip", TokenizerStatusVariant::Tooltip),
            ] {
                div { id: "tokenizer-status-{name}",
                    TokenizerWithOptions { label: "Status {name}", value: vec![], on_change: |_| {},
                        presentation: SelectorPresentation::Popover, status_variant: variant,
                        status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Review these tokens".into()), message_id: None },
                    }
                }
            }
            h3 { "Tokenizer — Overflow layout" }
            for (name, behavior) in [
                ("none", TokenizerOverflowBehavior::None),
                ("inline", TokenizerOverflowBehavior::UnfocusedInline),
                ("layer", TokenizerOverflowBehavior::UnfocusedLayer),
            ] {
                div { id: "tokenizer-layout-{name}", style: "width:260px",
                    OverflowExample { label: "Layout {name}", behavior,
                        users: items(&["Alice Johnson", "Bob Smith", "Charlie Brown", "Diana Prince", "Eve Williams"]),
                    }
                    button { r#type: "button", "data-layout-marker": "true", "Next control" }
                }
            }
        }
    }
}

#[component]
fn TokenizerSearchContractExamples() -> Element {
    let mut show_auto_focus = use_signal(|| false);
    rsx! {
        section { id: "tokenizer-search-contract",
            h3 { "Tokenizer — Search contract" }
            button { id: "tokenizer-mount-autofocus", r#type: "button", onclick: move |_| show_auto_focus.set(true), "Mount autofocus" }
            if show_auto_focus() {
                TokenizerWithOptions { id: "tokenizer-autofocus", label: "Autofocus", value: vec![],
                    presentation: SelectorPresentation::Popover, has_auto_focus: true, on_change: |_| {},
                }
                TokenizerWithOptions { id: "tokenizer-no-autofocus", label: "No autofocus", value: vec![],
                    presentation: SelectorPresentation::Popover, on_change: |_| {},
                }
            }
            for create in [false, true] {
                div { id: "tokenizer-menu-cap-{create}",
                    TokenizerWithOptions { label: "Menu cap", value: vec![],
                        presentation: SelectorPresentation::Popover, has_create: create,
                        options: items(&["A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10", "A11", "A12"]),
                        on_change: |_| {},
                    }
                }
            }
            TokenizerSourceProbe { name: "local", is_async: false, delay: None }
            TokenizerSourceProbe { name: "async", is_async: true, delay: None }
            TokenizerSourceProbe { name: "immediate", is_async: true, delay: Some(0) }
            for (name, create) in [("threshold", false), ("threshold-create", true)] {
                TokenizerSourceProbe { name, is_async: false, delay: None, min_length: 3, has_create: create }
            }
            for width in [80_u32, 600] {
                div { id: "tokenizer-width-{width}", style: "width:320px",
                    TokenizerWithOptions { label: "Width {width}", value: vec![],
                        presentation: SelectorPresentation::Popover, menu_width: width,
                        has_entries_on_focus: true, options: items(&["Alpha"]), on_change: |_| {},
                    }
                }
            }
            for (name, content) in [
                ("default", None),
                ("null", None),
                ("empty", Some(rsx! { "" })),
                ("rich", Some(rsx! {
                    span { "No matches. " span { "aria-hidden": "true", "Decorative" } }
                    a { href: "#tokenizer-search-contract", "Browse tags" }
                    button { r#type: "button", "Create a tag" }
                })),
            ] {
                div { id: "tokenizer-empty-{name}",
                    TokenizerWithOptions { label: "Empty {name}", value: vec![],
                        presentation: SelectorPresentation::Popover, empty_search_text: content,
                        on_change: |_| {},
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct SearchRelease {
    window: Window,
    property: JsValue,
    callback: Closure<dyn Fn()>,
}

#[cfg(target_arch = "wasm32")]
impl SearchRelease {
    fn register(name: &str, settle: Settlement<()>) -> Option<Self> {
        let window = web_sys::window()?;
        let performance = Reflect::get(window.as_ref(), &JsValue::from_str("performance")).ok()?;
        let now = Reflect::get(&performance, &JsValue::from_str("now"))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let now = now.call0(&performance).ok()?;
        let times_key = JsValue::from_str("tokenizerProbeTimes");
        let times = Reflect::get(window.as_ref(), &times_key).ok()?;
        let times = if times.is_null() || times.is_undefined() {
            let times = JsValue::from(Object::new());
            Reflect::set(window.as_ref(), &times_key, &times)
                .ok()?
                .then_some(())?;
            times
        } else {
            times
        };
        Reflect::set(&times, &JsValue::from_str(name), &now)
            .ok()?
            .then_some(())?;

        let property = JsValue::from_str(&format!("tokenizerRelease-{name}"));
        let callback = Closure::wrap_aborting(Box::new(move || settle(())) as Box<dyn Fn()>);
        Reflect::set(window.as_ref(), &property, callback.as_ref())
            .ok()?
            .then_some(())?;
        Some(Self {
            window,
            property,
            callback,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for SearchRelease {
    fn drop(&mut self) {
        // An older request must not remove the release control of its replacement.
        if Reflect::get(self.window.as_ref(), &self.property)
            .is_ok_and(|current| current.eq(self.callback.as_ref()))
        {
            let _ = Reflect::delete_property(self.window.unchecked_ref::<Object>(), &self.property);
        }
    }
}

#[component]
fn TokenizerSourceProbe(
    name: String,
    is_async: bool,
    delay: Option<u32>,
    #[props(default = 1)] min_length: usize,
    #[props(default)] has_create: bool,
) -> Element {
    let mut calls = use_signal(String::new);
    let mut late_update = use_signal(|| None::<EventHandler<Vec<BaseTypeaheadOption>>>);
    let local = use_callback(move |request: TokenizerSearchRequest| {
        calls.set(if request.query.is_empty() {
            "bootstrap".into()
        } else {
            request.query
        });
        request.update.call(items(&["Alpha", "Beta"]));
        // IDs must stay stable across publications: Beta is 2 and the new Gamma is 3.
        items(&["Alpha", "Beta", "Gamma"])
            .into_iter()
            .skip(1)
            .collect()
    });
    #[cfg(target_arch = "wasm32")]
    let key = name.clone();
    let remote = use_callback(move |request: TokenizerSearchRequest| {
        calls.set(if request.query.is_empty() {
            "bootstrap".into()
        } else {
            request.query
        });
        late_update.set(Some(request.update));
        request.update.call(items(&["Alpha", "Beta"]));
        #[cfg(target_arch = "wasm32")]
        let key = key.clone();
        Box::pin(async move {
            #[cfg(target_arch = "wasm32")]
            {
                let (settle, result) = wait_for(None);
                let Some(_release) = SearchRelease::register(&key, settle) else {
                    return Vec::new();
                };
                let _ = result.await;
            }
            request.update.call(vec![
                BaseTypeaheadOption {
                    id: "2".into(),
                    label: "Beta".into(),
                    description: None,
                },
                BaseTypeaheadOption {
                    id: "3".into(),
                    label: "Gamma".into(),
                    description: None,
                },
            ]);
            vec![BaseTypeaheadOption {
                id: "4".into(),
                label: "Delta".into(),
                description: None,
            }]
        }) as TokenizerSearchFuture
    });
    let source = if is_async {
        TokenizerSearchSource::Async(remote)
    } else {
        TokenizerSearchSource::Local(local)
    };
    rsx! {
        div { id: "tokenizer-probe-{name}",
            if let Some(delay) = delay {
                TokenizerWithOptions { id: "tokenizer-source-{name}", label: "Source {name}",
                    value: vec![], presentation: SelectorPresentation::Popover, search_source: source,
                    debounce_ms: delay, min_query_length: min_length, has_create,
                    has_entries_on_focus: true, on_change: |_| {},
                }
            } else {
                TokenizerWithOptions { id: "tokenizer-source-{name}", label: "Source {name}",
                    value: vec![], presentation: SelectorPresentation::Popover, search_source: source,
                    min_query_length: min_length, has_create,
                    has_entries_on_focus: true, on_change: |_| {},
                }
            }
            output { id: "tokenizer-source-calls-{name}", "{calls}" }
            button { r#type: "button", "data-late-update": "true", onclick: move |_| {
                if let Some(update) = late_update() {
                    update.call(vec![BaseTypeaheadOption { id: "late".into(), label: "Late".into(), description: None }]);
                }
            }, "Publish after settlement" }
        }
    }
}
