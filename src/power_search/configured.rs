use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::config::{
    PowerSearchChange, PowerSearchChangeType, PowerSearchClause, PowerSearchConfig, describe_filter,
};
use super::date_zone::PowerSearchDateContext;
use super::field_picker::{FieldPicker, FieldSelection};
use super::filter_editor::{EditTarget, FilterEditor};
use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::i18n::use_locale;
use crate::{
    AlertDialog, BottomSheet, ElementSize, Field, FieldStatusInput, FieldStatusPlacement,
    InputStatusType, Popover, PopoverTriggerRenderProps, Token, TokenSize,
    TokenizerOverflowBehavior, get_extended_icon,
};

/// How the configured search field opens its editors.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PowerSearchPresentation {
    Popover,
    BottomSheet,
    #[default]
    Adaptive,
}

/// Optional search field artwork.
#[derive(Clone, PartialEq)]
pub enum PowerSearchStartIcon {
    Name(String),
    Node(Element),
    Render(Callback<(), Element>),
}

/// The search result summary rendered next to the field.
#[derive(Clone, PartialEq, Eq)]
pub enum PowerSearchResultCount {
    Count(usize),
    Text(String),
}

/// Imperative access to the primary control. The handle follows presentation changes.
#[derive(Clone, Copy, PartialEq)]
pub struct PowerSearchHandle(Signal<Option<MountedEvent>>);

impl PowerSearchHandle {
    /// Focus the combobox, or the Filters trigger in the sheet presentation.
    pub fn focus_typeahead(self) {
        self.set_focus(true);
    }
    /// Remove focus from the primary control.
    pub fn blur_typeahead(self) {
        self.set_focus(false);
    }
    fn set_focus(self, focus: bool) {
        if let Ok(node) = self.0.try_peek()
            && let Some(node) = node.clone()
        {
            spawn(async move {
                let _ = node.data().set_focus(focus).await;
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Confirmation {
    Clear,
    Discard,
}

#[derive(Clone, PartialEq)]
struct Draft {
    baseline: Vec<PowerSearchClause>,
    edits: Vec<PowerSearchChange>,
}

impl Draft {
    fn filters(&self) -> &[PowerSearchClause] {
        self.edits
            .last()
            .map_or(&self.baseline, |edit| &edit.filters)
    }
}

/// Configured Power Search. Applications own the filter state and consume ordered changes.
/// The original `PowerSearch` remains available for simple text/enum filter forms.
#[component]
pub fn PowerSearchWithConfig(
    config: PowerSearchConfig,
    filters: Vec<PowerSearchClause>,
    on_change: EventHandler<PowerSearchChange>,
    #[props(default)] presentation: PowerSearchPresentation,
    #[props(default)] size: ElementSize,
    #[props(default = "Search".to_owned())] label: String,
    #[props(default = "Search...".to_owned())] placeholder: String,
    #[props(default = "Apply".to_owned())] popover_save_button_label: String,
    #[props(default = true)] is_label_hidden: bool,
    #[props(default)] has_auto_focus: bool,
    #[props(default = true)] has_clear: bool,
    #[props(default)] is_read_only: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    #[props(default)] start_icon: Option<PowerSearchStartIcon>,
    #[props(default)] end_content: Option<Element>,
    #[props(default)] result_count: Option<PowerSearchResultCount>,
    /// Time zone used for date wall times; an unset day picker uses UTC.
    #[props(default)]
    timezone_id: Option<String>,
    #[props(default)] menu_width: Option<u32>,
    /// Token wrapping for the popover field. Unset keeps tokens wrapped in flow.
    #[props(default)]
    token_overflow_behavior: Option<TokenizerOverflowBehavior>,
    #[props(default = 40)] max_token_length: usize,
    #[props(default = 10)] max_operator_menu_items: usize,
    #[props(default = 10)] max_search_results: usize,
    #[props(default)] on_handle: Option<EventHandler<PowerSearchHandle>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| format!("astryx-power-search-config-{}", current_scope_id().0));
    let mut compact = use_signal(|| false);
    let mut has_mounted = use_signal(|| false);
    let mut node = use_signal(|| None::<MountedEvent>);
    let mut draft = use_signal(|| None::<Draft>);
    let mut is_adding = use_signal(|| false);
    let mut edit = use_signal(|| None::<EditTarget>);
    let mut confirmation = use_signal(|| None::<Confirmation>);
    let is_sheet = has_mounted()
        && (draft.read().is_some()
            || match presentation {
                PowerSearchPresentation::Popover => false,
                PowerSearchPresentation::BottomSheet => true,
                PowerSearchPresentation::Adaptive => compact() && edit.read().is_none(),
            });
    let date_context = PowerSearchDateContext {
        timezone_id,
        locale: use_locale(),
        has_mounted: has_mounted(),
    };
    let is_blocked = is_disabled || is_read_only;
    let visible_filters = draft
        .read()
        .as_ref()
        .map_or_else(|| filters.clone(), |draft| draft.filters().to_vec());
    let can_clear =
        has_clear && !is_blocked && visible_filters.iter().any(|filter| !filter.is_read_only);
    let severity = status.as_ref().map(|status| status.status_type);
    let is_invalid = severity == Some(InputStatusType::Error);
    let field_status = severity.map(InputStatusType::as_str);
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
    let disabled_message = disabled_message.filter(|message| is_disabled && !message.is_empty());
    let disabled_id = disabled_message.as_ref().map(|_| format!("{id}-disabled"));
    let described_by = match (&status_id, &disabled_id) {
        (Some(status), Some(reason)) => Some(format!("{status} {reason}")),
        _ => disabled_id.clone().or(status_id),
    };
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attribute| attribute.name.starts_with("data-"))
        .collect();
    let overflow = match token_overflow_behavior.unwrap_or_default() {
        TokenizerOverflowBehavior::None => None,
        TokenizerOverflowBehavior::UnfocusedInline => Some("inline"),
        TokenizerOverflowBehavior::UnfocusedLayer => Some("layer"),
    };
    let has_unusable_width = is_sheet && menu_width.is_some();
    let has_unusable_overflow = is_sheet && token_overflow_behavior.is_some();
    use_effect(use_reactive(
        (&has_unusable_width, &has_unusable_overflow),
        move |(has_unusable_width, has_unusable_overflow)| {
            if has_unusable_width && cfg!(debug_assertions) {
                document::eval(
                    "console.warn('PowerSearch: menu_width has no surface in the bottom-sheet presentation.');",
                );
            }
            if has_unusable_overflow && cfg!(debug_assertions) {
                document::eval(
                    "console.warn('PowerSearch: token_overflow_behavior has no surface in the bottom-sheet presentation.');",
                );
            }
        },
    ));
    let has_disabled_message = disabled_message.is_some();
    let register_node = use_callback(move |event: MountedEvent| {
        node.set(Some(event));
        has_mounted.set(true);
        if has_auto_focus && (!is_disabled || has_disabled_message) {
            PowerSearchHandle(node).focus_typeahead();
        }
        if let Some(on_handle) = on_handle {
            on_handle.call(PowerSearchHandle(node));
        }
    });
    let start_filters = filters.clone();
    let open_flow = move |event: MouseEvent| {
        if is_disabled {
            event.prevent_default();
        } else {
            draft.set(Some(Draft {
                baseline: start_filters.clone(),
                edits: Vec::new(),
            }));
        }
    };
    let close_flow = use_callback(move |()| {
        confirmation.set(None);
        edit.set(None);
        is_adding.set(false);
        draft.set(None);
    });
    let request_close = use_callback(move |()| {
        if draft
            .read()
            .as_ref()
            .is_some_and(|draft| draft.filters() != draft.baseline)
        {
            confirmation.set(Some(Confirmation::Discard));
        } else {
            close_flow.call(());
        }
    });
    let current = visible_filters.clone();
    let baseline = filters.clone();
    let apply = use_callback(move |change: PowerSearchChange| {
        if is_blocked {
            return;
        }
        if draft.peek().is_some() {
            if let Some(draft) = draft.write().as_mut()
                && draft.baseline == baseline
            {
                draft.edits.push(change);
            }
        } else {
            on_change.call(change);
        }
    });
    let save = use_callback(move |filter: PowerSearchClause| {
        if is_blocked {
            return;
        }
        let mut next = current.clone();
        let target = edit();
        let (change_type, index) =
            if let Some(target) = target.filter(|target| target.index.is_some()) {
                let Some(index) = target.index else {
                    return;
                };
                if next.get(index) != target.initial.as_ref() || next[index].is_read_only {
                    edit.set(None);
                    return;
                }
                if next[index] == filter {
                    edit.set(None);
                    return;
                }
                next[index] = filter;
                (PowerSearchChangeType::Edit, index)
            } else {
                if next.contains(&filter) {
                    return;
                }
                let index = next.len();
                next.push(filter);
                (PowerSearchChangeType::Add, index)
            };
        apply.call(PowerSearchChange {
            filters: next,
            change_type,
            index,
        });
        edit.set(None);
        is_adding.set(false);
    });
    let pick = use_callback(move |selection| {
        if is_blocked {
            return;
        }
        match selection {
            FieldSelection::Field(field) => edit.set(Some(EditTarget {
                index: None,
                field,
                initial: None,
            })),
            FieldSelection::Content(filter) => {
                edit.set(None);
                save.call(filter);
            }
        }
    });
    let current = visible_filters.clone();
    let remove = use_callback(move |index: usize| {
        if is_blocked || current.get(index).is_none_or(|filter| filter.is_read_only) {
            return;
        }
        let mut next = current.clone();
        next.remove(index);
        apply.call(PowerSearchChange {
            filters: next,
            change_type: PowerSearchChangeType::Remove,
            index,
        });
    });
    let current = visible_filters.clone();
    let clear = use_callback(move |()| {
        if can_clear && let Some(index) = current.iter().position(|filter| !filter.is_read_only) {
            let kept = current
                .iter()
                .filter(|filter| filter.is_read_only)
                .cloned()
                .collect();
            apply.call(PowerSearchChange {
                filters: kept,
                change_type: PowerSearchChangeType::Remove,
                index,
            });
        }
        confirmation.set(None);
    });
    let mut edit_signal = edit;
    let editor = edit().and_then(|target| {
        let field = config.fields.iter().find(|field| field.key == target.field)?.clone();
        let key = format!("{}:{:?}", target.field, target.index);
        Some(rsx! { FilterEditor { key: "{key}", field, initial: target.initial, is_staged: is_sheet, limit: max_operator_menu_items,
            config: config.clone(), date_context: date_context.clone(), save_label: popover_save_button_label,
            on_save: save, on_cancel: move |()| edit_signal.set(None),
        } })
    });
    let is_editing = editor.is_some() && !is_blocked;
    let show_confirm = confirmation();
    let token_size = match size {
        ElementSize::Small => TokenSize::Small,
        ElementSize::Medium => TokenSize::Medium,
        ElementSize::Large => TokenSize::Large,
    };
    // The trigger is a view of the committed filters, even while a sheet draft is open.
    let tokens = filters.iter().enumerate().map(|(index, filter)| {
        let summary = describe_filter(filter, &config, max_token_length, &date_context);
        let can_edit = !is_sheet && !is_blocked && !filter.is_read_only;
        let target = EditTarget { index: Some(index), field: filter.field.clone(), initial: Some(filter.clone()) };
        let token = rsx! { Token { label: summary, size: token_size,
            on_click: can_edit.then(|| Callback::new(move |_: MouseEvent| edit.set(Some(target.clone())))),
            on_remove: can_edit.then(|| Callback::new(move |_: MouseEvent| remove.call(index))),
        } };
        rsx! { span { key: "{index}", class: (!is_sheet && overflow.is_some()).then_some("astryx-tokenizer__token"), {token} } }
    }).collect::<Vec<_>>();
    let rows = visible_filters.iter().enumerate().map(|(index, filter)| {
        let summary = describe_filter(filter, &config, max_token_length, &date_context);
        let is_locked = is_blocked || filter.is_read_only;
        let target = EditTarget { index: Some(index), field: filter.field.clone(), initial: Some(filter.clone()) };
        rsx! { li { key: "{index}", class: "astryx-power-search__row",
            if is_locked { span { "{summary}" } }
            else {
                button { r#type: "button", onclick: move |_| edit.set(Some(target.clone())), "{summary}" }
                button { r#type: "button", "aria-label": "Remove {summary}", onclick: move |_| remove.call(index), "Remove" }
            }
        } }
    }).collect::<Vec<_>>();
    let icon = start_icon.and_then(|icon| {
        match icon {
            PowerSearchStartIcon::Name(name) => get_extended_icon(&name, rsx! {}),
            PowerSearchStartIcon::Node(node) => node,
            PowerSearchStartIcon::Render(render) => render.call(()),
        }
        .ok()
    });
    let results = result_count.map(|count| match count {
        PowerSearchResultCount::Count(count) => format!("{count} results"),
        PowerSearchResultCount::Text(text) => text,
    });
    let commit = move |_| {
        // Indices refer to the opening snapshot. Do not replay against a changed caller state.
        if !is_blocked
            && let Some(draft) = draft()
            && draft.baseline == filters
        {
            for change in draft.edits {
                on_change.call(change);
            }
        }
        close_flow.call(());
    };
    let add_id = format!("{id}-add");
    let add_button_id = format!("{id}-add-button");
    let is_open = draft.read().is_some();
    let show_add = is_adding() && !is_blocked;
    let trailing = rsx! {
        span { class: "astryx-power-search__result-count", role: "status", "aria-live": "polite", "aria-atomic": "true", {results} }
        {end_content}
    };
    let control = if is_sheet {
        rsx! { div { class: "astryx-power-search__field", "data-size": size.as_str(), "data-status": field_status,
            button { class: "astryx-power-search__trigger", id: id.clone(), r#type: "button", "aria-label": label.clone(), "aria-haspopup": "dialog",
                "aria-expanded": is_open.to_string(), "aria-describedby": described_by, "aria-disabled": is_disabled.then_some("true"), "aria-invalid": is_invalid.then_some("true"),
                disabled: is_disabled && !has_disabled_message, onmounted: move |event| register_node.call(event), onclick: open_flow, ..attributes,
                span { "aria-hidden": "true", {icon} }
                if tokens.is_empty() { span { "{placeholder}" } }
                for token in tokens { {token} }
            }
            {trailing}
        } }
    } else {
        let has_overflow = overflow.is_some();
        let has_tokens = !tokens.is_empty();
        let picker = rsx! { FieldPicker { id: id.clone(), label: label.clone(), placeholder, config: config.clone(), on_select: pick, limit: max_search_results,
            is_disabled, is_read_only, described_by, is_invalid, has_disabled_message, menu_width, on_mount: register_node, attributes,
        } };
        let field = rsx! { div { class: if has_overflow { "astryx-power-search__field astryx-tokenizer__entry" } else { "astryx-power-search__field" },
            "data-size": size.as_str(), "data-status": field_status,
            span { "aria-hidden": "true", {icon} }
            if has_overflow {
                div { class: "astryx-tokenizer__values",
                    for token in tokens { {token} }
                    if has_tokens { span { class: "astryx-tokenizer__overflow", hidden: true } }
                    {picker}
                }
            } else {
                for token in tokens { {token} }
                {picker}
            }
            if can_clear { button { r#type: "button", onclick: move |_| clear.call(()), "Clear all" } }
            {trailing}
        } };
        let field = if let Some(overflow) = overflow {
            rsx! { OverflowField { id: id.clone(), overflow, size, {field} } }
        } else {
            field
        };
        rsx! { Popover { label: "Filter editor", is_open: is_editing, content: editor.clone().unwrap_or_else(|| rsx! {}),
            on_open_change: move |open: bool| { if !open { edit.set(None); } },
            trigger: move |props: PopoverTriggerRenderProps| rsx! { div { id: props.anchor_id, tabindex: -1, {field.clone()} } },
        } }
    };
    rsx! {
        if presentation == PowerSearchPresentation::Adaptive {
            CompactTouchObserver { on_change: move |value| compact.set(value) }
        }
        Field { class: "astryx-power-search-config", label, input_id: id.clone(), is_label_hidden, is_disabled, status, status_variant,
            {control}
            if let Some(message) = disabled_message {
                span { id: disabled_id, class: "astryx-power-search__disabled-reason", "{message}" }
            }
        }
        if is_sheet {
            BottomSheet { label: "Filters", is_open, final_focus_ref: id,
                on_open_change: move |open: bool| { if !open { request_close.call(()); } },
                h2 { "Filters" }
                ul { class: "astryx-power-search__rows", for row in rows { {row} } }
                div { class: "astryx-power-search__actions",
                    button { id: add_button_id.clone(), r#type: "button", disabled: is_blocked, onclick: move |_| is_adding.set(true), "Add filter" }
                    if can_clear {
                        button { r#type: "button", onclick: move |_| confirmation.set(Some(Confirmation::Clear)), "Clear all" }
                    }
                    button { r#type: "button", onclick: commit, "Done" }
                }
            }
            BottomSheet { label: "Add filter", is_open: show_add, final_focus_ref: add_button_id,
                on_open_change: move |open: bool| { if !open { is_adding.set(false); } },
                h2 { "Add filter" }
                if show_add {
                    FieldPicker { id: add_id, label: "Search filters", placeholder: "Search...", config, on_select: pick,
                        limit: max_search_results, is_disabled, is_read_only, is_inline: true,
                    }
                }
                button { r#type: "button", onclick: move |_| is_adding.set(false), "Back" }
            }
            BottomSheet { label: "Filter value", is_open: is_editing,
                on_open_change: move |open: bool| { if !open { edit.set(None); } },
                h2 { "Filter value" }
                {editor}
            }
            AlertDialog { is_open: show_confirm.is_some(),
                title: if show_confirm == Some(Confirmation::Clear) { "Clear all filters?" } else { "Discard filter changes?" },
                description: if show_confirm == Some(Confirmation::Clear) { "Read-only filters will be kept." } else { "Your draft changes will not be applied." },
                action_label: if show_confirm == Some(Confirmation::Clear) { "Clear all" } else { "Discard" },
                on_open_change: move |open: bool| { if !open { confirmation.set(None); } },
                on_action: move |()| match show_confirm {
                    Some(Confirmation::Clear) => clear.call(()),
                    Some(Confirmation::Discard) => close_flow.call(()),
                    None => {},
                },
            }
        }
    }
}

// PowerSearch supplies its own picker; reuse Tokenizer's measurement and focus layout.
#[component]
fn OverflowField(
    id: String,
    overflow: &'static str,
    size: ElementSize,
    children: Element,
) -> Element {
    let root = format!("{id}-overflow");
    let mount_root = root.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id: root, class: "astryx-tokenizer--configured", "data-overflow": overflow, "data-size": size.as_str(),
            onmounted: move |_| {
                let script = format!("{ANNOUNCE_CONTROLLER}\n{}", include_str!("../tokenizer/inline.js"));
                let mut eval = document::eval(&script);
                let _ = eval.send((&mount_root, &id));
                controller.set(Some(eval));
                spawn(async move { while eval.recv::<String>().await.is_ok() {} });
            },
            {children}
        }
    }
}

#[component]
fn CompactTouchObserver(on_change: EventHandler<bool>) -> Element {
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! { span { hidden: true, onmounted: move |_| {
        let mut eval = document::eval(include_str!("compact_touch.js"));
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(matches) = eval.recv::<bool>().await { on_change.call(matches); }
        });
    } } }
}
