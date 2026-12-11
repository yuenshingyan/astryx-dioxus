use dioxus::prelude::*;

use astryx_dioxus::{
    BaseTypeaheadOption, Button, ButtonSize, FieldStatusInput, FieldStatusPlacement,
    InputStatusType, SelectorPresentation, TokenizerChange, TokenizerEdit,
    TokenizerOverflowBehavior, TokenizerSearchRequest, TokenizerSearchSource,
    TokenizerStatusVariant, TokenizerWithClear, TokenizerWithOptions,
};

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
            TokenizerWithOptions { label: "Team Members (inline)", presentation: SelectorPresentation::Popover,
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
            TokenizerWithOptions { label: "Tags", value: tags(), has_create: true, placeholder: "Type a tag and press Enter...", on_change: move |(next, _)| tags.set(next) }
            TokenizerWithOptions { label: "Team Members", value: members(), options: users.clone(), has_create: true,
                placeholder: "Search or type a new name...", on_change: move |(next, _)| members.set(next) }
            h3 { "Tokenizer — End Content" }
            TokenizerWithOptions { label: "Team Members", value: action(), options: users.clone(), placeholder: "Search people...",
                presentation: SelectorPresentation::Popover,
                on_change: move |(next, _)| action.set(next), end_content: rsx! {
                    Button { label: "Apply", size: ButtonSize::Small, onclick: move |_| applied.set(Some(action.peek().len())) }
                },
            }
            if let Some(count) = applied() { p { "Applied {count} team members" } }
            h3 { "Tokenizer — Icon" }
            TokenizerWithOptions { label: "Team Members", value: icon_selection(), options: users.clone(), placeholder: "Search people...",
                on_change: move |(next, _)| icon_selection.set(next), start_icon: rsx! {
                    svg { width: "16", height: "16", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", "aria-hidden": "true",
                        circle { cx: "10", cy: "10", r: "6" }
                        path { d: "m15 15 6 6" }
                    }
                },
            }
            h3 { "Tokenizer — Max Entries" }
            p { "Limited to 3 selections — {remaining} remaining" }
            TokenizerWithOptions { label: "Top Skills", value: top_skills(), options: skills, max_entries: 3_usize,
                description: "Choose up to 3 skills", placeholder: "Search skills...", on_change: move |(next, _)| top_skills.set(next) }
            h3 { "Tokenizer — Overflow" }
            OverflowExample { label: "Inline Overflow", behavior: TokenizerOverflowBehavior::UnfocusedInline, users: users.clone() }
            OverflowExample { label: "Layer Overflow", behavior: TokenizerOverflowBehavior::UnfocusedLayer, users: users.clone() }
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
