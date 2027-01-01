use dioxus::prelude::*;

use crate::hooks::use_announce::use_announce;
use crate::i18n::use_message;
use crate::{
    BaseTypeaheadOption, BottomSheet, BottomSheetHeight, Button, ButtonSize, ButtonVariant,
    CheckboxIndicator, CheckboxIndicatorState, Dialog, SpacingStep,
};

use super::focus::focus_control;
use super::search::{
    TokenizerSearchSource, create_candidate, local_matches, unique, use_tokenizer_search,
};
use super::with_options::TokenizerEdit;

#[cfg(target_arch = "wasm32")]
mod confirmation_focus;
#[cfg(target_arch = "wasm32")]
use self::confirmation_focus::restore_in_sheet;

#[derive(Clone, Copy, PartialEq)]
enum Confirmation {
    Clear,
    Discard,
}

#[derive(Clone)]
struct Draft {
    initial: Vec<BaseTypeaheadOption>,
    items: Vec<BaseTypeaheadOption>,
    last_edit: Option<TokenizerEdit>,
}

impl Draft {
    fn new(initial: Vec<BaseTypeaheadOption>) -> Self {
        Self {
            items: initial.clone(),
            initial,
            last_edit: None,
        }
    }

    fn contains(&self, id: &str) -> bool {
        self.items.iter().any(|item| item.id == id)
    }

    fn had(&self, id: &str) -> bool {
        self.initial.iter().any(|item| item.id == id)
    }

    fn apply(&mut self, edit: TokenizerEdit) {
        match &edit {
            TokenizerEdit::Add(item) | TokenizerEdit::Create(item) => self.items.push(item.clone()),
            TokenizerEdit::Remove(item) => self.items.retain(|selected| selected.id != item.id),
            TokenizerEdit::Reorder(_) => return,
        }
        self.last_edit = Some(edit);
    }

    fn clear(&mut self) {
        if let Some(item) = self.items.pop() {
            self.last_edit = Some(TokenizerEdit::Remove(item));
            self.items.clear();
        }
    }

    fn net_edit(&self) -> Option<TokenizerEdit> {
        // Save reports the last edit only if it still contributes to the net draft.
        let removed = || {
            self.initial
                .iter()
                .find(|item| !self.contains(&item.id))
                .cloned()
                .map(TokenizerEdit::Remove)
        };
        match &self.last_edit {
            Some(TokenizerEdit::Remove(item)) => {
                if self.had(&item.id) && !self.contains(&item.id) {
                    return self.last_edit.clone();
                }
                if let Some(change) = removed() {
                    return Some(change);
                }
            }
            Some(TokenizerEdit::Add(item) | TokenizerEdit::Create(item))
                if !self.had(&item.id) && self.contains(&item.id) =>
            {
                return self.last_edit.clone();
            }
            _ => {}
        }
        self.items
            .iter()
            .find(|item| !self.had(&item.id))
            .cloned()
            .map(TokenizerEdit::Add)
            .or_else(removed)
    }
}

#[component]
pub(super) fn TokenizerBottomSheet(
    label: String,
    trigger_id: String,
    is_open: bool,
    value: Vec<BaseTypeaheadOption>,
    options: Vec<BaseTypeaheadOption>,
    search_source: Option<TokenizerSearchSource>,
    debounce_ms: u32,
    min_query_length: usize,
    max_menu_items: usize,
    max_entries: Option<usize>,
    empty_content: Element,
    has_create: bool,
    initial_query: String,
    on_query_change: EventHandler<String>,
    on_commit: EventHandler<(Vec<BaseTypeaheadOption>, TokenizerEdit)>,
    on_close: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(|| Draft::new(value));
    let mut query = use_signal(|| initial_query);
    let mut confirmation = use_signal(|| None::<Confirmation>);
    let search_id = format!("{trigger_id}-sheet-search");
    let clear_id = format!("{trigger_id}-sheet-clear");
    let body_id = format!("{trigger_id}-sheet-body");
    let announce = use_announce(&body_id);
    let query_text = query();
    let trimmed = query_text.trim();
    let has_query = !trimmed.is_empty();
    let should_search = is_open && (!has_query || trimmed.chars().count() >= min_query_length);
    let search_query = should_search.then(|| {
        if has_query {
            query_text.clone()
        } else {
            String::new()
        }
    });
    let has_source = search_source.is_some();
    let (remote, is_busy) = use_tokenizer_search(search_source, search_query, debounce_ms);
    let results = if has_source {
        remote
    } else if should_search {
        local_matches(&options, trimmed)
    } else {
        Vec::new()
    };
    let snapshot = draft.read();
    let is_at_cap = max_entries.is_some_and(|cap| snapshot.items.len() >= cap);
    let is_over_cap = max_entries.is_some_and(|cap| snapshot.items.len() > cap);
    let has_items = !snapshot.items.is_empty();
    let create = (has_create && !is_at_cap && !is_busy)
        .then(|| create_candidate(trimmed, results.iter().chain(&snapshot.items)))
        .flatten();
    let needle = trimmed.to_lowercase();
    let matches_query = |item: &&BaseTypeaheadOption| item.label.to_lowercase().contains(&needle);
    let result_rows = &results[..results.len().min(max_menu_items)];
    // The snapshot, not the current checked state, determines the leading order.
    let rows = unique(
        snapshot
            .initial
            .iter()
            .filter(matches_query)
            .chain(
                snapshot
                    .items
                    .iter()
                    .filter(matches_query)
                    .filter(|item| !result_rows.iter().any(|row| row.id == item.id)),
            )
            .chain(result_rows)
            .cloned(),
    );
    let is_empty = has_query && should_search && !is_busy && rows.is_empty() && create.is_none();
    let rows: Vec<_> = rows
        .into_iter()
        .map(|item| {
            let is_checked = snapshot.contains(&item.id);
            (item, is_checked)
        })
        .collect();
    drop(snapshot);

    let search_label =
        use_message("@astryx.tokenizer.search", "Search {label}").replace("{label}", &label);
    let search_placeholder = use_message("@astryx.tokenizer.searchPlaceholder", "Search...");
    let create_label = use_message("@astryx.tokenizer.create", "Create “{label}”");
    let add_label = use_message("@astryx.tokenizer.add", "Add");
    let add_name = use_message("@astryx.tokenizer.addValue", "Add {value}");
    let clear_label = use_message("@astryx.tokenizer.clearAll", "Clear all");
    let save_label = use_message("@astryx.tokenizer.save", "Save");
    let loading_label = use_message("@astryx.typeahead.loading", "Loading");
    let added_message = use_message("@astryx.tokenizer.tokenAdded", "Added {label}");
    let removed_message = use_message("@astryx.tokenizer.tokenRemoved", "Removed {label}");
    let clear_message = use_message("@astryx.tokenizer.allRemoved", "All items removed");
    let nothing_to_clear = use_message("@astryx.tokenizer.nothingToClear", "Nothing to clear");
    let selection_limit = use_message(
        "@astryx.tokenizer.selectionLimit",
        "Select at most {count} items",
    )
    .replace("{count}", &max_entries.unwrap_or_default().to_string());
    let set_query = use_callback(move |next: String| {
        query.set(next.clone());
        on_query_change.call(next);
    });
    let edit = use_callback(move |change: TokenizerEdit| {
        let current = draft.peek();
        let message = match &change {
            TokenizerEdit::Add(item) | TokenizerEdit::Create(item)
                if !current.contains(&item.id)
                    && !max_entries.is_some_and(|cap| current.items.len() >= cap) =>
            {
                added_message.replace("{label}", &item.label)
            }
            TokenizerEdit::Remove(item) if current.contains(&item.id) => {
                removed_message.replace("{label}", &item.label)
            }
            _ => return,
        };
        drop(current);
        draft.write().apply(change);
        announce.call(message);
    });
    let request_dismiss = move |open| {
        if open || !is_open || confirmation.peek().is_some() {
            return;
        }
        if draft.peek().net_edit().is_some() {
            confirmation.set(Some(Confirmation::Discard));
        } else {
            on_close.call(());
        }
    };
    let save = move |_| {
        let current = draft.peek();
        if max_entries.is_some_and(|cap| current.items.len() > cap) {
            return;
        }
        let commit = current.net_edit().map(|edit| (current.items.clone(), edit));
        drop(current);
        on_close.call(());
        if let Some(change) = commit {
            on_commit.call(change);
        }
    };
    let create_focus = search_id.clone();
    let dismiss_confirmation = use_callback({
        let search_id = search_id.clone();
        let clear_id = clear_id.clone();
        move |(kind, was_confirmed)| {
            confirmation.set(None);
            let target = match kind {
                Confirmation::Clear => &clear_id,
                Confirmation::Discard => &search_id,
            };
            // Let the nested modal close before focusing or speaking in the sheet.
            let message =
                (kind == Confirmation::Clear && was_confirmed).then(|| clear_message.clone());
            #[cfg(target_arch = "wasm32")]
            {
                let target = target.clone();
                spawn(async move {
                    if restore_in_sheet(&target).await
                        && let Some(message) = message
                    {
                        announce.call(message);
                    }
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = (target, message);
        }
    });
    let empty_query = is_empty.then(|| query_text.clone());
    rsx! {
        BottomSheet {
            label: label.clone(), is_open, on_open_change: request_dismiss,
            height: BottomSheetHeight::Tall, padding: SpacingStep::Zero, final_focus_ref: trigger_id,
            div { id: body_id, class: "astryx-tokenizer__sheet",
                input { id: search_id, class: "astryx-tokenizer__sheet-search", r#type: "search",
                    "aria-label": search_label, placeholder: search_placeholder, autocomplete: "off", value: query_text,
                    oninput: move |event| set_query.call(event.value()),
                }
                div { class: "astryx-tokenizer__sheet-list", "aria-busy": is_busy.then_some("true"),
                    if let Some(item) = create {
                        div { class: "astryx-tokenizer__sheet-create",
                            span { {create_label.replace("{label}", &item.label)} }
                            Button { label: add_label, "aria-label": add_name.replace("{value}", &item.label), size: ButtonSize::Large,
                                variant: ButtonVariant::Secondary, onclick: move |_| {
                                    edit.call(TokenizerEdit::Create(item.clone()));
                                    set_query.call(String::new());
                                    focus_control(&create_focus);
                                },
                            }
                        }
                    }
                    if is_busy {
                        div { class: "astryx-base-typeahead__empty", "data-tokenizer-busy": "true", "{loading_label}" }
                    }
                    if let Some(empty_query) = empty_query {
                        div { class: "astryx-base-typeahead__empty", "data-tokenizer-empty": "true", "data-tokenizer-empty-query": empty_query, {empty_content} }
                    }
                    if !rows.is_empty() {
                        div { role: "list",
                            for (item, is_checked) in rows {
                                {
                                    let is_blocked = !is_checked && is_at_cap;
                                    let row_item = item.clone();
                                    rsx! {
                                        div { role: "listitem", key: "{item.id}",
                                            button { class: "astryx-tokenizer__sheet-row", r#type: "button", role: "checkbox",
                                                "aria-checked": is_checked.to_string(), "aria-disabled": is_blocked.then_some("true"),
                                                onclick: move |_| {
                                                    if !is_blocked {
                                                        let row = row_item.clone();
                                                        let change = if draft.peek().contains(&row.id) { TokenizerEdit::Remove(row) } else { TokenizerEdit::Add(row) };
                                                        edit.call(change);
                                                    }
                                                },
                                                span { "{item.label}" }
                                                CheckboxIndicator {
                                                    state: if is_checked { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                                                    is_disabled: is_blocked,
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "astryx-tokenizer__sheet-footer",
                    Button { id: clear_id, label: clear_label, size: ButtonSize::Large, variant: ButtonVariant::Secondary,
                        is_disabled: !has_items, tooltip: (!has_items).then_some(nothing_to_clear),
                        onclick: move |_| confirmation.set(Some(Confirmation::Clear)),
                    }
                    Button { label: save_label, size: ButtonSize::Large, variant: ButtonVariant::Primary,
                        is_disabled: is_over_cap, tooltip: is_over_cap.then_some(selection_limit), onclick: save,
                    }
                }
            }
            if is_open && let Some(kind) = confirmation() {
                SheetConfirmation { label, kind,
                    on_cancel: move |_| dismiss_confirmation.call((kind, false)),
                    on_confirm: move |_| match kind {
                        Confirmation::Clear => {
                            draft.write().clear();
                            dismiss_confirmation.call((kind, true));
                        }
                        Confirmation::Discard => {
                            confirmation.set(None);
                            on_close.call(());
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn SheetConfirmation(
    label: String,
    kind: Confirmation,
    on_cancel: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    let (title, description, action, cancel) = match kind {
        Confirmation::Clear => (
            use_message("@astryx.tokenizer.clearAllTitle", "Clear all selections?"),
            use_message(
                "@astryx.tokenizer.clearAllDescription",
                "Remove all selected items from {label}?",
            ),
            use_message("@astryx.tokenizer.clearSelection", "Clear selection"),
            use_message("@astryx.alertDialog.cancel", "Cancel"),
        ),
        Confirmation::Discard => (
            use_message("@astryx.tokenizer.discardChangesTitle", "Discard changes?"),
            use_message(
                "@astryx.tokenizer.discardChangesDescription",
                "Unsaved changes to {label} will be lost.",
            ),
            use_message("@astryx.tokenizer.discardChanges", "Discard changes"),
            use_message("@astryx.tokenizer.keepEditing", "Keep editing"),
        ),
    };
    let description_id = use_hook(|| {
        format!(
            "astryx-tokenizer-confirmation-{}",
            dioxus::core::current_scope_id().0
        )
    });
    rsx! {
        Dialog { is_open: true, role: "alertdialog", label: title.clone(), "aria-describedby": description_id.clone(),
            on_open_change: move |is_open: bool| { if !is_open { on_cancel.call(()); } },
            div { class: "astryx-tokenizer__confirmation",
                h2 { "{title}" }
                p { id: description_id, {description.replace("{label}", &label)} }
                Button { label: action, size: ButtonSize::Large, variant: ButtonVariant::Destructive, onclick: move |_| on_confirm.call(()) }
                Button { label: cancel, size: ButtonSize::Large, variant: ButtonVariant::Secondary,
                    "data-autofocus": "true", onclick: move |_| on_cancel.call(()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BaseTypeaheadOption, Draft, TokenizerEdit};

    fn item(name: &str) -> BaseTypeaheadOption {
        BaseTypeaheadOption {
            id: name.into(),
            label: name.into(),
            description: None,
        }
    }

    #[test]
    fn undoing_a_toggle_leaves_no_net_edit() {
        let a = item("a");
        let b = item("b");
        let mut draft = Draft::new(vec![a.clone(), b]);
        draft.apply(TokenizerEdit::Remove(a.clone()));
        draft.apply(TokenizerEdit::Add(a));
        assert_eq!(draft.net_edit(), None);
    }

    #[test]
    fn clearing_a_draft_names_its_last_removed_item() {
        let a = item("a");
        let b = item("b");
        let mut draft = Draft::new(vec![a, b.clone()]);
        draft.clear();
        assert!(draft.items.is_empty());
        assert_eq!(draft.net_edit(), Some(TokenizerEdit::Remove(b)));
    }

    #[test]
    fn save_names_an_edit_that_still_holds_after_an_undo() {
        let a = item("a");
        let b = item("b");
        let mut draft = Draft::new(vec![a.clone()]);
        draft.apply(TokenizerEdit::Create(b.clone()));
        assert_eq!(draft.net_edit(), Some(TokenizerEdit::Create(b.clone())));
        draft.apply(TokenizerEdit::Remove(a.clone()));
        draft.apply(TokenizerEdit::Add(a));
        assert_eq!(draft.net_edit(), Some(TokenizerEdit::Add(b)));
    }
}
