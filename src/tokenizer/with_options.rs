use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use crate::field::input_clear_button::InputClearButton;
use crate::hooks::use_announce::{ANNOUNCE_CONTROLLER, use_announce};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::input_group::input_group_internal_context::{
    InputGroupInternalContext, use_input_group_internal,
};
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{
    BaseTypeaheadOption, ElementSize, Field, FieldStatusInput, FieldStatusPlacement, InfoTip,
    InputStatusType, SelectorPresentation, SizeValue, Token, TokenSize, TypeaheadItem,
    TypeaheadItemContent, use_size,
};

use super::bottom_sheet::TokenizerBottomSheet;
use super::search::{
    TokenizerSearchSource, create_candidate, local_matches, unique, use_tokenizer_search,
};

/// Metadata from the configurable field. The original `TokenizerChange` remains unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenizerEdit {
    /// A search result was selected.
    Add(BaseTypeaheadOption),
    /// Typed text was committed as a new token.
    Create(BaseTypeaheadOption),
    /// A token was removed. Clear all names the last removed token.
    Remove(BaseTypeaheadOption),
    /// An existing token was moved to a new position.
    Reorder(BaseTypeaheadOption),
}

/// Placement of validation feedback on the configurable field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenizerStatusVariant {
    /// Place the message against the field.
    #[default]
    Attached,
    /// Place the message below the field with spacing.
    Detached,
    /// Use a separate information button in the field.
    Tooltip,
}

/// How the inline field handles its tokens while focus is outside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenizerOverflowBehavior {
    /// Always wrap tokens in flow.
    #[default]
    None,
    /// Collapse to one line; expand in flow on focus.
    UnfocusedInline,
    /// Collapse to one line; expand above surrounding content on focus.
    UnfocusedLayer,
}

/// Arguments for a caller-rendered token.
#[derive(Clone)]
pub struct TokenizerTokenRenderProps {
    /// The selected item.
    pub item: BaseTypeaheadOption,
    /// Remove this item. Absent when the field is disabled.
    pub on_remove: Option<EventHandler<MouseEvent>>,
}

/// Arguments for a wrapper around the results list.
#[derive(Clone)]
pub struct TokenizerListboxRenderProps {
    /// The listbox, including result and Create options.
    pub listbox: Element,
    /// The current input text.
    pub query: String,
    /// Whether a search is pending.
    pub is_busy: bool,
    /// Whether a completed typed search has no matches.
    pub is_empty_search: bool,
    /// Close the menu and return focus to the field.
    pub close: EventHandler<()>,
}

/// Inline menu semantics. The default menu displays a result listbox.
#[derive(Clone, Default, PartialEq)]
pub enum TokenizerMenu {
    /// Show standard results with no custom wrapper.
    #[default]
    Results,
    /// Render content around the supplied result listbox.
    Listbox(Callback<TokenizerListboxRenderProps, Element>),
    /// Take focus and display caller-owned content instead of results.
    Dialog(Callback<EventHandler<()>, Element>),
}

/// Imperative commands for the configurable field.
#[derive(Clone, Copy, PartialEq)]
pub struct TokenizerHandle {
    /// Focus the input or the sheet trigger.
    pub focus: EventHandler<()>,
    /// Blur any focused control within the field.
    pub blur: EventHandler<()>,
    /// Request the inline results menu. Ignored in sheet mode.
    pub open: EventHandler<()>,
    /// Dismiss the inline results menu. Ignored in sheet mode.
    pub close: EventHandler<()>,
}

fn describe<const N: usize>(ids: [Option<&str>; N]) -> Option<String> {
    let joined = ids.into_iter().flatten().collect::<Vec<_>>().join(" ");
    (!joined.is_empty()).then_some(joined)
}

pub(super) fn focus_control(id: &str) {
    let eval = document::eval(
        "document.getElementById(await dioxus.recv())?.focus({preventScroll:true});",
    );
    let _ = eval.send(id);
}

fn blur_control(root_id: &str) {
    let eval = document::eval(
        "const root = document.getElementById(await dioxus.recv()); if (root?.contains(root.ownerDocument.activeElement)) root.ownerDocument.activeElement.blur();",
    );
    let _ = eval.send(root_id);
}

/// A controlled Tokenizer with inline suggestions or a staged touch sheet.
/// This additive component preserves direct construction of the original `TokenizerProps`.
#[component]
pub fn TokenizerWithOptions(
    /// Accessible field label.
    label: String,
    /// Controlled selected items, ordered by their display order.
    value: Vec<BaseTypeaheadOption>,
    /// Receives the next selection and the affected item.
    on_change: EventHandler<(Vec<BaseTypeaheadOption>, TokenizerEdit)>,
    /// Choose an inline popover, a bottom sheet, or adapt to compact touch screens.
    #[props(default = SelectorPresentation::Adaptive)]
    presentation: SelectorPresentation,
    /// Local options, used when no search source is supplied.
    #[props(default)]
    options: Vec<BaseTypeaheadOption>,
    /// Optional source replacing local filtering.
    #[props(default)]
    search_source: Option<TokenizerSearchSource>,
    /// Delay in milliseconds for typed asynchronous requests.
    #[props(default = 150)]
    debounce_ms: u32,
    /// Minimum trimmed query length in characters.
    #[props(default = 1)]
    min_query_length: usize,
    /// Maximum number of matched rows, excluding Create.
    #[props(default = 10)]
    max_menu_items: usize,
    /// Hide the search input when this selection cap is reached.
    #[props(default)]
    max_entries: Option<usize>,
    /// Minimum popup width, in pixels. The popup never shrinks below the field width.
    #[props(default)]
    menu_width: Option<u32>,
    /// Rich empty-state content. Omit for localized default text.
    #[props(default)]
    empty_search_text: Option<Element>,
    /// Show typed text as a Create action.
    #[props(default)]
    has_create: bool,
    /// Show the Clear all action.
    #[props(default)]
    has_clear: bool,
    /// Request bootstrap results when the empty input is focused.
    #[props(default)]
    has_entries_on_focus: bool,
    /// Focus the input when mounted.
    #[props(default)]
    has_auto_focus: bool,
    /// Inline token wrapping and focus expansion.
    #[props(default)]
    token_overflow_behavior: TokenizerOverflowBehavior,
    /// Prevent edits while retaining keyboard access to the field.
    #[props(default)]
    is_disabled: bool,
    /// Explanation shown on hover and focus while disabled.
    #[props(default)]
    disabled_message: Option<String>,
    /// Keep the label accessible without displaying it.
    #[props(default)]
    is_label_hidden: bool,
    /// Mark the selection as required.
    #[props(default)]
    is_required: bool,
    /// Override a required FormLayout default.
    #[props(default)]
    is_optional: bool,
    /// Width of the whole field.
    #[props(default)]
    width: Option<SizeValue>,
    /// Control size, overridden inside an InputGroup.
    #[props(default)]
    size: Option<ElementSize>,
    /// Hint displayed only with no selected tokens.
    #[props(default)]
    placeholder: Option<String>,
    /// Help text associated with the control.
    #[props(default)]
    description: Option<String>,
    /// Help shown from an info button next to the label.
    #[props(default)]
    label_tooltip: Option<String>,
    /// Caller-owned validation status and message.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// How to present the validation message.
    #[props(default)]
    status_variant: TokenizerStatusVariant,
    /// Form name repeated once per selected item ID.
    #[props(default)]
    html_name: Option<String>,
    /// Decorative leading icon or arbitrary content.
    #[props(default)]
    start_icon: Option<Element>,
    /// Trailing content, including independently interactive controls.
    #[props(default)]
    end_content: Option<Element>,
    /// Replace the standard token.
    #[props(default)]
    render_token: Option<Callback<TokenizerTokenRenderProps, Element>>,
    /// Replace the contents of a search result without replacing its option behavior.
    #[props(default)]
    render_item: Option<Callback<BaseTypeaheadOption, Element>>,
    /// Result-list or custom-dialog presentation.
    #[props(default)]
    menu: TokenizerMenu,
    /// Observe changes to actual menu visibility.
    #[props(default)]
    on_open_change: Option<EventHandler<bool>>,
    /// Receives commands for this mounted field.
    #[props(default)]
    on_handle: Option<EventHandler<TokenizerHandle>>,
    /// Obtain a mounted reference to the input or sheet trigger button.
    #[props(default)]
    on_control_mounted: Option<EventHandler<MountedEvent>>,
    /// Native control attributes, including `id`, `aria-*`, and `data-*`.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let owner = use_hook(|| format!("astryx-tokenizer-options-{}", current_scope_id().0));
    let attr_text = |name| {
        attributes.iter().find_map(|attr| match &attr.value {
            AttributeValue::Text(text) if attr.name == name && !text.trim().is_empty() => {
                Some(text.clone())
            }
            _ => None,
        })
    };
    let id = attr_text("id").unwrap_or_else(|| owner.clone());
    let aria_label = attr_text("aria-label").unwrap_or_else(|| label.clone());
    let aria_described_by = attr_text("aria-describedby");
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "id" | "class"
                    | "type"
                    | "role"
                    | "value"
                    | "name"
                    | "placeholder"
                    | "disabled"
                    | "readonly"
                    | "onmounted"
                    | "oninput"
                    | "onkeydown"
                    | "onclick"
                    | "aria-label"
                    | "aria-describedby"
                    | "aria-required"
                    | "aria-invalid"
                    | "aria-disabled"
                    | "aria-haspopup"
                    | "aria-expanded"
                    | "aria-controls"
                    | "aria-autocomplete"
                    | "aria-activedescendant"
                    | "data-astryx-feedback-id"
                    | "data-tokenizer-control"
                    | "data-has-tokens"
            )
        })
        .collect();
    let root_id = format!("{owner}-root");
    let is_adaptive = presentation == SelectorPresentation::Adaptive;
    let mut compact_touch = use_signal(|| false);
    let mut sheet_presented = use_signal(|| false);
    let mut sheet_open = use_signal(|| false);
    let is_sheet = sheet_presented()
        || presentation == SelectorPresentation::BottomSheet
        || (is_adaptive && compact_touch());
    let list_id = format!("{id}-list");
    let empty_id = format!("{id}-empty");
    let has_group = try_consume_context::<InputGroupInternalContext>().is_some();
    let is_disabled = is_disabled || use_input_group_internal().is_disabled;
    let size = use_size(if has_group { None } else { size });
    let token_size = match size {
        ElementSize::Small => TokenSize::Small,
        ElementSize::Medium => TokenSize::Medium,
        ElementSize::Large => TokenSize::Large,
    };
    let is_required_in_context = use_resolved_required(is_required, is_optional);
    let value = unique(value);
    let is_at_cap = max_entries.is_some_and(|limit| value.len() >= limit);
    let mut text = use_signal(String::new);
    let mut requested = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let query = text();
    let trimmed = query.trim();
    let has_typed_query = !trimmed.is_empty();
    let can_search = !has_typed_query || trimmed.chars().count() >= min_query_length;
    let can_open = !is_sheet && !is_disabled && !is_at_cap && requested();
    let is_dialog = matches!(&menu, TokenizerMenu::Dialog(_));
    let search_query = (can_open && can_search && !is_dialog).then(|| {
        if has_typed_query {
            query.clone()
        } else {
            String::new()
        }
    });
    let (remote, is_busy) =
        use_tokenizer_search(search_source.clone(), search_query.clone(), debounce_ms);
    let matches = if search_source.is_some() {
        remote
    } else if search_query.is_some() {
        local_matches(&options, trimmed)
    } else {
        Vec::new()
    };
    let create = (can_open && !is_dialog && has_create && !is_busy)
        .then(|| create_candidate(trimmed, matches.iter().chain(&value)))
        .flatten();
    let is_selected =
        |item: &BaseTypeaheadOption| value.iter().any(|selected| selected.id == item.id);
    let matches: Vec<_> = matches
        .into_iter()
        .filter(|item| !is_selected(item))
        .take(max_menu_items)
        .collect();

    let count = matches.len() + usize::from(create.is_some());
    let is_empty_search = has_typed_query && search_query.is_some() && count == 0 && !is_busy;
    let shown = can_open && (is_dialog || count > 0 || is_empty_search || is_busy);
    let index = active().filter(|index| *index < count);
    let active_id = shown
        .then_some(index)
        .flatten()
        .map(|index| format!("{list_id}-{index}"));
    let default_empty = use_message("@astryx.typeahead.noResults", "No results found");
    let empty_content = empty_search_text.unwrap_or_else(|| rsx! { "{default_empty}" });
    let announce = use_announce(&root_id);
    let added_message = use_message("@astryx.tokenizer.tokenAdded", "Added {label}");
    let removed_message = use_message("@astryx.tokenizer.tokenRemoved", "Removed {label}");
    let clear_message = use_message("@astryx.tokenizer.allRemoved", "All items removed");
    let clear_label = use_message("@astryx.tokenizer.clearAll", "Clear all");
    let create_label = use_message("@astryx.tokenizer.create", "Create “{label}”");
    let close = use_callback(move |()| {
        requested.set(false);
        active.set(None);
    });
    let open = use_callback(move |()| {
        if !is_sheet && !is_disabled && !is_at_cap {
            requested.set(true);
        }
    });
    let bootstrap = use_callback(move |()| {
        if has_entries_on_focus {
            open.call(());
        }
    });
    let focus = use_callback({
        let id = id.clone();
        move |()| focus_control(&id)
    });
    let blur = use_callback({
        let root_id = root_id.clone();
        move |()| {
            close.call(());
            text.set(String::new());
            blur_control(&root_id);
        }
    });
    let handle_close = use_callback(move |()| {
        if !is_sheet {
            close.call(());
        }
    });
    use_effect(use_reactive((&on_handle,), move |(on_handle,)| {
        if let Some(handler) = on_handle {
            handler.call(TokenizerHandle {
                focus,
                blur,
                open,
                close: handle_close,
            });
        }
    }));
    let mut prior_open = use_signal(|| false);
    use_effect(use_reactive(
        (&shown, &is_sheet, &on_open_change),
        move |(shown, is_sheet, on_open_change)| {
            if *prior_open.peek() != shown {
                prior_open.set(shown);
                if !is_sheet && let Some(handler) = on_open_change {
                    handler.call(shown);
                }
            }
        },
    ));
    use_effect(use_reactive(
        (&is_disabled, &is_at_cap, &is_sheet),
        move |(disabled, capped, is_sheet)| {
            if disabled || capped || is_sheet {
                close.call(());
            }
            if disabled {
                sheet_open.set(false);
            }
        },
    ));
    let ignored_in_sheet = (is_sheet && cfg!(debug_assertions)).then(|| {
        [
            (render_item.is_some(), "renderItem"),
            (has_clear, "hasClear"),
            (has_entries_on_focus, "hasEntriesOnFocus"),
            (menu_width.is_some(), "menuWidth"),
            (!matches!(&menu, TokenizerMenu::Results), "menu"),
            (on_open_change.is_some(), "onOpenChange"),
            (
                token_overflow_behavior != TokenizerOverflowBehavior::None,
                "tokenOverflowBehavior",
            ),
            (has_auto_focus, "hasAutoFocus"),
        ]
        .into_iter()
        .filter_map(|(is_set, name)| is_set.then_some(name))
        .collect::<Vec<_>>()
        .join(", ")
    });
    let open_sheet = use_callback(move |()| {
        if is_sheet && !is_disabled && !*sheet_presented.peek() {
            sheet_presented.set(true);
            sheet_open.set(true);
        }
    });
    let close_sheet = use_callback(move |()| {
        sheet_open.set(false);
        text.set(String::new());
    });
    let update_text = use_callback(move |next: String| text.set(next));
    let commit_sheet = use_callback(move |change| {
        if !is_disabled {
            on_change.call(change);
        }
    });
    let choose = use_callback({
        let value = value.clone();
        let matches = matches.clone();
        move |(item, should_create): (BaseTypeaheadOption, bool)| {
            if is_disabled || is_at_cap || value.iter().any(|previous| previous.id == item.id) {
                return;
            }
            let mut next = value.clone();
            next.push(item.clone());
            text.set(String::new());
            let keep_bootstrap = has_entries_on_focus && !has_typed_query;
            let next_index = keep_bootstrap
                .then(|| {
                    let position = matches.iter().position(|row| row.id == item.id)?;
                    matches.len().checked_sub(2).map(|last| position.min(last))
                })
                .flatten();
            active.set(next_index);
            requested.set(keep_bootstrap);
            announce.call(added_message.replace("{label}", &item.label));
            let edit = if should_create {
                TokenizerEdit::Create(item)
            } else {
                TokenizerEdit::Add(item)
            };
            on_change.call((next, edit));
        }
    });
    let remove = use_callback({
        let value = value.clone();
        move |item: BaseTypeaheadOption| {
            if is_disabled || !value.iter().any(|previous| previous.id == item.id) {
                return;
            }
            let next = value
                .iter()
                .filter(|previous| previous.id != item.id)
                .cloned()
                .collect();
            announce.call(removed_message.replace("{label}", &item.label));
            on_change.call((next, TokenizerEdit::Remove(item)));
            if !is_sheet {
                focus.call(());
            }
        }
    });
    let clear = use_callback({
        let last = value.last().cloned();
        move |()| {
            if !is_disabled && let Some(item) = &last {
                on_change.call((Vec::new(), TokenizerEdit::Remove(item.clone())));
                announce.call(clear_message.clone());
                focus.call(());
            }
        }
    });
    let reorder = use_callback({
        let value = value.clone();
        move |(from, to): (usize, usize)| {
            if is_disabled || from >= value.len() || to >= value.len() || from == to {
                return;
            }
            let mut next = value.clone();
            let item = next.remove(from);
            next.insert(to, item.clone());
            on_change.call((next, TokenizerEdit::Reorder(item)));
        }
    });
    let mut runtime = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *runtime.peek() {
            let _ = eval.send(false);
        }
    });
    let mount_root = {
        let root_id = root_id.clone();
        move |_: MountedEvent| {
            if let Some(eval) = *runtime.peek() {
                let _ = eval.send(false);
            }
            let mut eval = document::eval(&format!(
                "{ANNOUNCE_CONTROLLER}\n{}",
                include_str!("inline.js")
            ));
            let _ = eval.send(root_id.clone());
            runtime.set(Some(eval));
            spawn(async move {
                while let Ok(event) = eval.recv::<String>().await {
                    match event.as_str() {
                        "focus" => bootstrap.call(()),
                        "compact" => compact_touch.set(true),
                        "wide" => compact_touch.set(false),
                        "sheet-closed" => sheet_presented.set(false),
                        "dismiss" => {
                            close.call(());
                            text.set(String::new());
                        }
                        _ => {}
                    }
                }
            });
        }
    };
    let status_name = status.as_ref().map(|status| match status.status_type {
        InputStatusType::Error => "error",
        InputStatusType::Warning => "warning",
        InputStatusType::Success => "success",
    });
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{id}-desc"));
    let status_id = status
        .as_ref()
        .filter(|status| {
            status
                .message
                .as_ref()
                .is_some_and(|message| !message.is_empty())
        })
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let disabled_message =
        disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let overflow = match (is_sheet, token_overflow_behavior) {
        (true, _) | (_, TokenizerOverflowBehavior::None) => None,
        (_, TokenizerOverflowBehavior::UnfocusedInline) => Some("inline"),
        (_, TokenizerOverflowBehavior::UnfocusedLayer) => Some("layer"),
    };
    let is_native_disabled = is_disabled && overflow == Some("layer") && disabled_message.is_none();
    let disabled_id = disabled_message.as_ref().map(|_| format!("{id}-tooltip"));
    let is_status_tip = status_variant == TokenizerStatusVariant::Tooltip;
    let token_summary_id = (is_sheet && !value.is_empty()).then(|| format!("{id}-selected"));
    let described_by = describe([
        aria_described_by.as_deref(),
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
        token_summary_id.as_deref(),
    ]);
    let status_tip = is_status_tip
        .then(|| status.as_ref().and_then(|status| status.message.clone()))
        .flatten()
        .filter(|message| !message.trim().is_empty());
    let field_status = if is_status_tip { None } else { status };
    let placement = match status_variant {
        TokenizerStatusVariant::Attached => FieldStatusPlacement::Attached,
        _ => FieldStatusPlacement::Detached,
    };
    let mounted = use_feedback_controller(
        PressFeedbackConfig {
            id: id.clone(),
            label: label.clone(),
            tooltip: disabled_message.clone(),
            is_icon_only: false,
            is_loading: false,
            is_disabled: false,
        },
        false,
        disabled_message.is_some(),
    );
    let status_tip_label = use_message("@astryx.tokenizer.validationMessage", "Validation message");
    let token_summary = token_summary_id.as_ref().map(|_| {
        let labels = value
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        use_message(
            "@astryx.tokenizer.selectedItems",
            "{count} selected: {labels}",
        )
        .replace("{count}", &value.len().to_string())
        .replace("{labels}", &labels)
    });
    let empty_query = query.clone();
    let keyboard_matches = matches.clone();
    let keyboard_create = create.clone();
    let last_item = value.last().cloned();
    let menu_style = menu_width.map(|px| format!("--_tokenizer-menu-width:{px}px"));
    let listbox = rsx! {
        div { id: list_id.clone(), role: "listbox", "aria-label": label.clone(), "aria-busy": is_busy.then_some("true"),
            for (position, item) in matches.into_iter().enumerate() {
                {
                    let selection = item.clone();
                    let content = if let Some(render) = render_item { render.call(item.clone()) } else {
                        rsx! { TypeaheadItem { item: TypeaheadItemContent { label: item.label.clone(), element: None }, description: item.description } }
                    };
                    rsx! {
                        div { key: "{item.id}", id: "{list_id}-{position}", role: "option", "aria-selected": (index == Some(position)).to_string(),
                            onmousedown: move |event| event.prevent_default(),
                            onclick: move |_| choose.call((selection.clone(), false)), {content}
                        }
                    }
                }
            }
            if let Some(item) = create {
                div { id: format!("{list_id}-{}", count - 1), role: "option", "aria-selected": (index == Some(count - 1)).to_string(),
                    onmousedown: move |event| event.prevent_default(),
                    onclick: { let item = item.clone(); move |_| choose.call((item.clone(), true)) },
                    TypeaheadItem { item: TypeaheadItemContent { label: create_label.replace("{label}", &item.label), element: None } }
                }
            }
        }
    };
    let dialog_id = format!("{id}-dialog");
    let controls_id = if is_dialog {
        dialog_id.clone()
    } else {
        list_id.clone()
    };
    let dialog_label = label.clone();
    let focus_and_close = use_callback(move |()| {
        focus.call(());
        close.call(());
    });
    let menu = shown.then(|| match menu {
        TokenizerMenu::Results => listbox,
        TokenizerMenu::Listbox(render) => render.call(TokenizerListboxRenderProps {
            listbox, query: query.clone(), is_busy, is_empty_search, close: focus_and_close,
        }),
        TokenizerMenu::Dialog(render) => rsx! {
            div { id: dialog_id, role: "dialog", "aria-label": dialog_label, tabindex: -1, "data-tokenizer-dialog": "true",
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape && event.default_action_enabled() && !event.is_composing() {
                        event.prevent_default();
                        close.call(());
                    }
                },
                {render.call(close)}
            }
        },
    });
    rsx! {
        Field { label: label.clone(), input_id: id.clone(), width, description, description_id, label_tooltip,
            status: field_status, status_variant: placement, is_disabled, is_label_hidden, is_required, is_optional,
            div { id: root_id, class: "astryx-tokenizer astryx-tokenizer--configured", "data-open": shown.to_string(),
                "data-requested": can_open.to_string(), "data-size": size.as_str(), "data-status": status_name,
                "data-disabled": is_disabled.then_some("true"), "data-overflow": overflow,
                "data-presentation": if is_sheet { "bottom-sheet" } else { "popover" },
                "data-tokenizer-adaptive": is_adaptive.to_string(), "data-tokenizer-sheet-warning": ignored_in_sheet,
                "data-tokenizer-sheet-closing": (sheet_presented() && !sheet_open()).then_some("true"),
                onmounted: mount_root,
                div { class: "astryx-tokenizer__entry",
                    if let Some(icon) = start_icon { span { class: "astryx-tokenizer__start", {icon} } }
                    div { class: "astryx-tokenizer__values",
                        if is_sheet {
                            button { id: id.clone(), class: "astryx-tokenizer__trigger", r#type: "button",
                                "data-tokenizer-control": "true", "data-astryx-feedback-id": id.clone(),
                                "data-has-tokens": (!value.is_empty()).then_some("true"),
                                "aria-label": aria_label.clone(), "aria-haspopup": "dialog", "aria-expanded": sheet_open().to_string(),
                                "aria-controls": sheet_open().then(|| format!("{id}-sheet-body")), "aria-describedby": described_by.clone(), "aria-invalid": (status_name == Some("error")).then_some("true"),
                                "aria-disabled": is_disabled.then_some("true"),
                                onclick: move |_| open_sheet.call(()),
                                onmounted: move |event: MountedEvent| {
                                    mounted.call(event.clone());
                                    if let Some(handler) = on_control_mounted { handler.call(event); }
                                },
                                ..attributes.clone(),
                                if value.is_empty() { span { class: "astryx-tokenizer__placeholder", {placeholder.clone()} } }
                            }
                            if let Some(summary_id) = token_summary_id {
                                span { id: summary_id, class: "astryx-tokenizer__sr-only", {token_summary} }
                            }
                        }
                        for (position, item) in value.iter().enumerate() {
                            {
                                let item_to_remove = item.clone();
                                let on_remove = (!is_disabled).then(|| Callback::new(move |_: MouseEvent| remove.call(item_to_remove.clone())));
                                let content = if let Some(render) = render_token { render.call(TokenizerTokenRenderProps { item: item.clone(), on_remove }) }
                                    else { rsx! { Token { label: item.label.clone(), size: token_size, is_disabled, on_remove: if is_sheet { None } else { on_remove } } } };
                                rsx! { span { key: "{item.id}", class: "astryx-tokenizer__token", onkeydown: move |event: KeyboardEvent| {
                                    if is_sheet || is_disabled || event.is_composing() || !event.modifiers().alt() { return; }
                                    let to = match event.key() { Key::ArrowLeft => position.checked_sub(1), Key::ArrowRight => Some(position + 1), _ => None };
                                    if let Some(to) = to { event.prevent_default(); reorder.call((position, to)); }
                                }, {content} } }
                            }
                        }
                        if overflow.is_some() && !value.is_empty() {
                            span { class: "astryx-tokenizer__overflow", hidden: true }
                        }
                        if !is_sheet && !is_at_cap {
                            input { id: id.clone(), class: "astryx-tokenizer__input", r#type: "text", role: "combobox", autocomplete: "off",
                                "data-tokenizer-control": "true", "data-astryx-feedback-id": id.clone(), "aria-label": aria_label, "aria-autocomplete": (!is_dialog).then_some("list"),
                                "aria-haspopup": is_dialog.then_some("dialog"), "aria-expanded": shown.to_string(),
                                "aria-controls": shown.then_some(controls_id), "aria-activedescendant": active_id,
                                "aria-describedby": described_by, "aria-required": is_required_in_context.then_some("true"),
                                "aria-invalid": (status_name == Some("error")).then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                                disabled: is_native_disabled, readonly: is_disabled,
                                placeholder: value.is_empty().then_some(placeholder).flatten(), value: query,
                                onmounted: move |event: MountedEvent| {
                                    mounted.call(event.clone());
                                    if let Some(handler) = on_control_mounted { handler.call(event); }
                                    if has_auto_focus { focus.call(()); }
                                },
                                oninput: move |event| { if !is_disabled { let next = event.value(); requested.set(!next.trim().is_empty() || has_entries_on_focus); text.set(next); active.set(None); } },
                                onkeydown: move |event: KeyboardEvent| {
                                    if is_disabled || event.is_composing() || !event.default_action_enabled() { return; }
                                    match event.key() {
                                        Key::Escape if shown => close.call(()),
                                        Key::ArrowDown | Key::ArrowUp => {
                                            if count == 0 { open.call(()); } else {
                                                let down = event.key() == Key::ArrowDown;
                                                active.set(Some(index.map_or(if down { 0 } else { count - 1 }, |index| if down { (index + 1) % count } else { (index + count - 1) % count })));
                                            }
                                        }
                                        Key::Enter if shown => {
                                            if let Some(item) = index.and_then(|index| keyboard_matches.get(index)) { choose.call((item.clone(), false)); }
                                            else if let Some(item) = &keyboard_create { choose.call((item.clone(), true)); }
                                            else { return; }
                                        }
                                        Key::Backspace if !has_typed_query && text.peek().is_empty() => {
                                            if let Some(item) = &last_item { remove.call(item.clone()); } else { return; }
                                        }
                                        _ => return,
                                    }
                                    event.prevent_default();
                                },
                                ..attributes,
                            }
                        }
                    }
                    if !is_sheet && has_clear && !is_disabled && !value.is_empty() {
                        InputClearButton { label: clear_label, onclick: move |_| clear.call(()) }
                    }
                    if let Some(message) = status_tip {
                        if let Some(id) = status_id { span { id, class: "astryx-tokenizer__sr-only", "{message}" } }
                        InfoTip { content: message, label: status_tip_label }
                    }
                    if let Some(content) = end_content { div { class: "astryx-tokenizer__end", {content} } }
                }
                {tooltip_element(&id, disabled_message.as_deref())}
                if let Some(menu) = menu {
                    div { class: "astryx-base-typeahead__popup astryx-tokenizer__menu", style: menu_style,
                        {menu}
                        if is_empty_search {
                            div { id: empty_id, class: "astryx-base-typeahead__empty", "data-tokenizer-empty": "true", "data-tokenizer-empty-query": empty_query, {empty_content.clone()} }
                        }
                    }
                }
                if sheet_presented() {
                    TokenizerBottomSheet {
                        label, trigger_id: id, is_open: sheet_open(), value: value.clone(),
                        options, search_source, debounce_ms, min_query_length, max_menu_items, max_entries,
                        empty_content, has_create, initial_query: text.peek().clone(),
                        on_query_change: update_text, on_commit: commit_sheet, on_close: close_sheet,
                    }
                }
                if !is_disabled && let Some(name) = html_name {
                    for item in value { input { key: "{item.id}", r#type: "hidden", name: name.clone(), value: item.id } }
                }
            }
        }
    }
}
