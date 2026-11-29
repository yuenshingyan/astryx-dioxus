use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::base_typeahead::search::{SearchPhase, use_search_state};
use super::{
    BaseTypeaheadOption, TypeaheadDialogRenderProps, TypeaheadHandle, TypeaheadItem,
    TypeaheadItemContent, TypeaheadListboxRenderProps, TypeaheadMenu, TypeaheadOption,
    TypeaheadSearchSource, TypeaheadStatusPlacement,
};
use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};
use crate::hooks::use_announce_rendered_text::use_announce_rendered_text;
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{
    ElementSize, Field, FieldStatusInput, FieldStatusPlacement, InfoTip, InputStatusType,
    SizeValue, Spinner, SpinnerSize, Token, TokenSize, VisuallyHidden, use_size,
};

/// A labeled single-selection field with local typeahead results.
/// Clearing an enabled selection requests `on_change(None)`.
#[component]
pub fn Typeahead(
    label: String,
    options: Vec<BaseTypeaheadOption>,
    value: Option<BaseTypeaheadOption>,
    on_change: EventHandler<Option<BaseTypeaheadOption>>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] has_entries_on_focus: bool,
) -> Element {
    rsx! {
        TypeaheadWithOptions {
            label, value: value.map(TypeaheadOption::from),
            search_source: TypeaheadSearchSource::Local(options.into_iter().map(TypeaheadOption::from).collect()),
            on_change: move |item: Option<TypeaheadOption>| on_change.call(item.map(BaseTypeaheadOption::from)),
            placeholder, description, status, status_variant: TypeaheadStatusPlacement::from(status_variant),
            label_tooltip, width, is_label_hidden, is_disabled, has_entries_on_focus,
        }
    }
}

/// Single-selection Typeahead with configurable search, field, and menu behavior.
#[component]
pub fn TypeaheadWithOptions(
    /// Accessible field name.
    label: String,
    /// Synchronous or asynchronous provider of results.
    search_source: TypeaheadSearchSource,
    /// Controlled selection; `None` means unselected.
    value: Option<TypeaheadOption>,
    /// Requests a replacement selection or a clear.
    on_change: EventHandler<Option<TypeaheadOption>>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: TypeaheadStatusPlacement,
    #[props(default)] size: Option<ElementSize>,
    /// Width of the label, control, and status together.
    #[props(default)]
    width: Option<SizeValue>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] has_auto_focus: bool,
    #[props(default = true)] has_clear: bool,
    #[props(default)] has_entries_on_focus: bool,
    /// Leading artwork: use `Icon` for semantic sizing, or supply a custom node.
    #[props(default)]
    start_icon: Option<Element>,
    /// Delay after typing. Zero runs synchronous sources inline.
    #[props(default = 150)]
    debounce_ms: u32,
    #[props(default = 1)] min_query_length: usize,
    #[props(default = 10)] max_menu_items: usize,
    /// Called when the draft query changes.
    #[props(default)]
    on_change_query: Option<EventHandler<String>>,
    /// Replacement result contents; the option wrapper is still owned by Typeahead.
    #[props(default)]
    render_item: Option<Callback<TypeaheadOption, Element>>,
    /// Rendered and announced when a typed query settles without matches.
    #[props(default)]
    empty_search_text: Option<Element>,
    #[props(default)] menu: TypeaheadMenu,
    /// Receives notifications about actual visibility, not requests to change it.
    #[props(default)]
    on_open_change: Option<EventHandler<bool>>,
    /// An optional caller-owned slot, filled while this field is mounted.
    #[props(default)]
    handle_ref: Option<Signal<Option<TypeaheadHandle>>>,
) -> Element {
    let id = use_hook(|| format!("astryx-typeahead-input-{}", current_scope_id().0));
    let root_id = format!("{id}-control");
    let popup_id = format!("{id}-menu");
    let empty_id = format!("{id}-empty");
    let group = try_consume_context::<InputGroupInternalContext>();
    let is_grouped = group.is_some();
    let is_disabled = is_disabled || group.is_some_and(|context| (context.0)().is_disabled);
    let size = use_size(size);
    let is_effectively_required = !is_optional
        && (is_required
            || try_consume_context::<FormLayoutContext>().is_some_and(|context| {
                context().default_optionality == Some(FormOptionality::Required)
            }));
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let status_type = status.as_ref().map(|status| status.status_type);
    let status_message = status
        .as_ref()
        .and_then(|status| status.message.as_ref())
        .filter(|text| !text.is_empty());
    let is_status_tip = status_variant == TypeaheadStatusPlacement::Tooltip;
    let description_id = (!is_grouped && description.as_ref().is_some_and(|text| !text.is_empty()))
        .then(|| format!("{id}-desc"));
    let status_id = status_message
        .filter(|_| !is_grouped || is_status_tip)
        .map(|_| {
            status
                .as_ref()
                .and_then(|status| status.message_id.clone())
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let disabled_id = disabled_message.as_ref().map(|_| format!("{id}-tooltip"));
    let descriptions = [
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let tooltip_mounted = use_feedback_controller(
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

    let search = use_search_state();
    let mut draft = use_signal(|| None::<String>);
    let mut should_open = use_signal(|| false);
    let mut should_load = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let mut bridge = use_signal(|| None::<document::Eval>);
    use_drop(move || send_to_bridge(bridge, "dispose"));

    let query = draft().unwrap_or_default();
    let display = draft().unwrap_or_else(|| {
        value
            .as_ref()
            .map(|item| item.label.clone())
            .unwrap_or_default()
    });
    let show_token = draft.read().is_none() && value.is_some();
    let has_token_action = show_token && !is_disabled;
    let is_dialog = menu.is_dialog();
    let answer = (search.answer)();
    let is_busy = !is_disabled && !is_dialog && answer.phase == SearchPhase::Busy;
    let is_empty_search =
        !query.is_empty() && answer.phase == SearchPhase::Settled && answer.items.is_empty();
    let is_open = !is_disabled
        && should_open()
        && (is_dialog
            || ((query.is_empty() || query.chars().count() >= min_query_length)
                && (is_empty_search || !answer.items.is_empty())));
    let is_dialog_open = is_open && is_dialog;
    let active_index = active()
        .filter(|index| *index < answer.items.len())
        .or_else(|| next_enabled(&answer.items, None, true));
    let active_id = active_index
        .filter(|_| is_open && !is_dialog)
        .map(|index| format!("{popup_id}-{index}"));

    let run = use_callback(move |(query, delay): (Option<String>, u32)| {
        let source = search_source.clone();
        let query = query.filter(|query| !query.is_empty());
        if query.as_ref().map_or(!has_entries_on_focus, |query| {
            query.chars().count() < min_query_length
        }) {
            search.cancel();
            should_open.set(false);
        } else {
            should_open.set(true);
            search.start(source, query, delay, max_menu_items);
        }
        active.set(None);
    });
    let close = use_callback(move |()| {
        let was_dialog = is_dialog && *should_open.peek();
        should_open.set(false);
        should_load.set(false);
        active.set(None);
        search.cancel();
        if was_dialog {
            send_to_bridge(bridge, "restore");
        }
    });
    let open = use_callback(move |()| {
        if !is_disabled && !*should_open.peek() {
            send_to_bridge(bridge, "capture");
            should_open.set(true);
            should_load.set(true);
        }
    });
    let reopen_listbox = use_callback(move |()| {
        if !is_disabled && !is_dialog && !*should_open.peek() && !show_token {
            open.call(());
        }
    });
    let on_outside = use_callback(move |()| {
        let keep_draft = is_dialog && *should_open.peek();
        if *should_open.peek() {
            close.call(());
        }
        if !keep_draft {
            draft.set(None);
        }
    });
    let on_focus = use_callback(move |()| {
        if !is_disabled
            && !is_dialog
            && has_entries_on_focus
            && !show_token
            && !*should_open.peek()
            && draft.peek().is_none()
        {
            open.call(());
        }
    });
    let handle = TypeaheadHandle { open, close };
    let mut installed_ref = use_signal(|| None::<Signal<Option<TypeaheadHandle>>>);
    use_effect(use_reactive(&handle_ref, move |handle_ref| {
        clear_handle(*installed_ref.peek(), handle);
        if let Some(mut slot) = handle_ref {
            slot.set(Some(handle));
        }
        installed_ref.set(handle_ref);
    }));
    use_drop(move || clear_handle(*installed_ref.peek(), handle));
    // React to the role after a caller changes it and calls open() in on_change.
    let mut previous_role = use_signal(|| is_dialog);
    use_effect(use_reactive(
        &(is_dialog, is_disabled),
        move |(is_dialog, is_disabled)| {
            let was_dialog = *previous_role.peek();
            previous_role.set(is_dialog);
            if is_disabled {
                close.call(());
                draft.set(None);
                if was_dialog && !is_dialog {
                    send_to_bridge(bridge, "restore");
                }
                return;
            }
            let was_requested = should_load();
            if was_requested {
                should_load.set(false);
            }
            if was_dialog != is_dialog {
                if was_dialog {
                    send_to_bridge(bridge, "restore");
                }
                search.cancel();
                active.set(None);
            }
            if !is_dialog && *should_open.peek() && (was_requested || was_dialog != is_dialog) {
                let query = draft.peek().clone().filter(|query| !query.is_empty());
                run.call((query, 0));
            }
        },
    ));
    let mut reported = use_signal(|| false);
    use_effect(use_reactive(&is_open, move |is_open| {
        if *reported.peek() != is_open {
            reported.set(is_open);
            if let Some(callback) = on_open_change {
                callback.call(is_open);
            }
        }
    }));

    let announcement_mounted = use_announce_rendered_text(
        format!("#{empty_id}"),
        is_open && !is_dialog && is_empty_search,
        String::new(),
    );
    let edit = use_callback(move |next: String| {
        draft.set(Some(next.clone()));
        if let Some(callback) = on_change_query {
            callback.call(next.clone());
        }
        if is_dialog {
            active.set(None);
        } else {
            run.call((Some(next), debounce_ms));
        }
    });
    let committed_label = value.as_ref().map(|item| item.label.clone());
    let start_edit = use_callback(move |()| {
        if !is_disabled
            && draft.peek().is_none()
            && let Some(label) = &committed_label
        {
            edit.call(label.clone());
            send_to_bridge(bridge, "select");
        }
    });
    let select = use_callback(move |item: TypeaheadOption| {
        if is_disabled || item.is_disabled || !*should_open.peek() {
            return;
        }
        close.call(());
        draft.set(None);
        on_change.call(Some(item));
        send_to_bridge(bridge, "primary");
    });
    let clear = use_callback(move |()| {
        if is_disabled {
            return;
        }
        close.call(());
        let had_query = draft.take().is_some_and(|query| !query.is_empty());
        if had_query && let Some(callback) = on_change_query {
            callback.call(String::new());
        }
        on_change.call(None);
        send_to_bridge(bridge, "primary");
    });
    let should_show_clear = value.is_some() && has_clear && !is_disabled;
    let descriptions = (!descriptions.is_empty()).then_some(descriptions);
    let token_size = match size {
        ElementSize::Small => TokenSize::Small,
        ElementSize::Medium => TokenSize::Medium,
        ElementSize::Large => TokenSize::Large,
    };
    let current_item = value.as_ref().map(|item| item.id.as_str());
    let popup = if is_open {
        match menu {
            TypeaheadMenu::Dialog(render) => render.call(TypeaheadDialogRenderProps {
                query: query.clone(),
                close,
            }),
            _ => {
                let rows = render_rows(
                    &answer.items,
                    current_item,
                    active_index,
                    &popup_id,
                    render_item,
                    select,
                    active,
                );
                let listbox = rsx! {
                    div { id: popup_id.clone(), role: "listbox", "aria-label": label.clone(), "aria-busy": is_busy.then_some("true"), {rows} }
                };
                let wrapped = match menu {
                    TypeaheadMenu::CustomListbox(render) => {
                        render.call(TypeaheadListboxRenderProps {
                            listbox,
                            query: query.clone(),
                            is_busy,
                            is_empty_search,
                            close,
                        })
                    }
                    _ => listbox,
                };
                rsx! {
                    {wrapped}
                    if is_empty_search {
                        div { id: empty_id, class: "astryx-typeahead__empty", onmounted: announcement_mounted,
                            {empty_search_text.unwrap_or_else(|| rsx! { "No results found" })}
                        }
                    }
                }
            }
        }
    } else {
        VNode::empty()
    };
    let field_id = id.clone();
    let clear_label = format!("Clear {label} selection");
    let control = rsx! {
        div { id: root_id.clone(), class: "astryx-typeahead__control", "data-size": size.as_str(),
            "data-astryx-input-group-item": is_grouped.then_some(""),
            "data-status": status_type.map(InputStatusType::as_str), "data-disabled": is_disabled.then_some("true"),
            "data-menu": is_open.then_some(if is_dialog { "dialog" } else { "listbox" }),
            onmounted: move |_| {
                let mut eval = document::eval(include_str!("base_typeahead/menu_bridge.js"));
                let _ = eval.send(root_id.clone());
                bridge.set(Some(eval));
                spawn(async move {
                    while let Ok(command) = eval.recv::<String>().await {
                        match command.as_str() {
                            "outside" => on_outside.call(()),
                            "focus" => on_focus.call(()),
                            _ => {},
                        }
                    }
                });
            },
            onkeydown: move |event: KeyboardEvent| {
                if is_open && event.key() == Key::Escape && !event.is_composing() && event.default_action_enabled() {
                    event.prevent_default();
                    event.stop_propagation();
                    close.call(());
                }
            },
            if let Some(icon) = start_icon {
                span { class: "astryx-typeahead__icon", {icon} }
            }
            div { class: "astryx-typeahead__value", "data-token": show_token.then_some("true"),
                onclick: move |_| { if show_token { start_edit.call(()); } },
                if show_token && let Some(item) = &value {
                    if has_token_action {
                        div { class: "astryx-typeahead__token", "data-actionable": "true",
                            onkeydown: move |event: KeyboardEvent| {
                                if matches!(event.key(), Key::Backspace | Key::Delete)
                                    && !event.is_composing() && event.default_action_enabled()
                                {
                                    event.prevent_default();
                                    if has_clear { clear.call(()); }
                                    else { start_edit.call(()); }
                                }
                            },
                            Token { size: token_size, label: item.label.clone(),
                                "aria-label": format!("{label}: {}", item.label), "aria-describedby": descriptions.clone(),
                                on_click: move |_| start_edit.call(()),
                            }
                        }
                    } else {
                        div { class: "astryx-typeahead__token", "aria-hidden": "true",
                            Token { size: token_size, label: item.label.clone(), is_disabled: true }
                        }
                    }
                }
                input {
                    id: id.clone(), r#type: "text", role: "combobox", "aria-label": label.clone(), autocomplete: "off",
                    "aria-autocomplete": (!is_dialog).then_some("list"), "aria-haspopup": is_dialog.then_some("dialog"),
                    "aria-expanded": is_open.to_string(), "aria-controls": is_open.then_some(popup_id.clone()),
                    "aria-activedescendant": active_id, "aria-disabled": is_disabled.then_some("true"),
                    "aria-required": is_effectively_required.then_some("true"),
                    "aria-invalid": (status_type == Some(InputStatusType::Error)).then_some("true"),
                    "aria-describedby": descriptions, "aria-busy": is_busy.then_some("true"),
                    tabindex: has_token_action.then_some("-1"),
                    "data-astryx-feedback-id": id.clone(), onmounted: tooltip_mounted,
                    "data-typeahead-autofocus": has_auto_focus.then_some("true"),
                    readonly: is_disabled, placeholder, value: display,
                    onclick: move |_| {
                        if !show_token && has_entries_on_focus { reopen_listbox.call(()); }
                    },
                    oninput: move |event| {
                        if !is_disabled { edit.call(event.value()); }
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if is_disabled || event.is_composing() || !event.default_action_enabled() { return; }
                        match event.key() {
                            Key::Escape if is_open => close.call(()),
                            Key::Escape if draft.peek().is_some() => {
                                close.call(());
                                draft.set(None);
                                send_to_bridge(bridge, "primary");
                            },
                            Key::Escape if *should_open.peek() => close.call(()),
                            Key::Enter if show_token && !is_open => start_edit.call(()),
                            Key::ArrowDown | Key::ArrowUp if !is_open && is_dialog => open.call(()),
                            Key::ArrowDown | Key::ArrowUp if !is_open => reopen_listbox.call(()),
                            Key::ArrowDown | Key::ArrowUp if !is_dialog => {
                                if let Some(next) = next_enabled(&answer.items, active_index, event.key() == Key::ArrowDown) {
                                    active.set(Some(next));
                                    send_to_bridge(bridge, "scroll");
                                }
                            }
                            Key::Enter if is_open && !is_dialog => {
                                let Some(item) = active_index.and_then(|index| answer.items.get(index)) else { return; };
                                select.call(item.clone());
                            }
                            _ => return,
                        }
                        event.prevent_default();
                        if is_dialog_open { event.stop_propagation(); }
                    },
                }
            }
            if is_busy { Spinner { size: SpinnerSize::Small, role: "img", accessible_label: "Searching" } }
            if should_show_clear {
                InputClearButton { label: clear_label, onclick: move |_| clear.call(()) }
            }
            if is_status_tip && let Some(message) = status_message {
                InfoTip { content: message.clone(), label: "Validation message" }
                VisuallyHidden { id: status_id, "{message}" }
            } else if let Some(severity) = status_type {
                span { class: "astryx-typeahead__status", "aria-hidden": "true", {status_icon(severity)} }
            }
            if is_dialog_open {
                div { id: popup_id.clone(), key: "{popup_id}-dialog", class: "astryx-typeahead__popup", role: "dialog", tabindex: "-1",
                    "aria-label": label.clone(), "data-astryx-typeahead-dialog": "true", onmounted: move |_| send_to_bridge(bridge, "dialog"),
                    {popup}
                }
            } else if is_open {
                div { key: "{popup_id}-listbox", class: "astryx-typeahead__popup", {popup} }
            }
        }
        {tooltip_element(&id, disabled_message.as_deref())}
    };
    if is_grouped {
        return control;
    }
    let status_variant = match status_variant {
        TypeaheadStatusPlacement::Attached => FieldStatusPlacement::Attached,
        TypeaheadStatusPlacement::Detached | TypeaheadStatusPlacement::Tooltip => {
            FieldStatusPlacement::Detached
        }
    };
    rsx! {
        Field { label, input_id: field_id, description, description_id,
            status: if is_status_tip { None } else { status }, status_variant, label_tooltip, width,
            is_label_hidden, is_disabled, is_required, is_optional, {control}
        }
    }
}

fn clear_handle(slot: Option<Signal<Option<TypeaheadHandle>>>, handle: TypeaheadHandle) {
    if let Some(mut slot) = slot
        && let Ok(mut value) = slot.try_write()
        && *value == Some(handle)
    {
        *value = None;
    }
}

fn send_to_bridge(bridge: Signal<Option<document::Eval>>, command: &str) {
    if let Some(eval) = *bridge.peek() {
        let _ = eval.send(command);
    }
}

fn next_enabled(items: &[TypeaheadOption], active: Option<usize>, forward: bool) -> Option<usize> {
    let count = items.len();
    (0..count)
        .map(|offset| match (active, forward) {
            (Some(index), true) => (index + 1 + offset) % count,
            (Some(index), false) => (index + count - 1 - offset) % count,
            (None, true) => offset,
            (None, false) => count - 1 - offset,
        })
        .find(|&index| !items[index].is_disabled)
}

fn render_rows(
    items: &[TypeaheadOption],
    selected: Option<&str>,
    highlighted: Option<usize>,
    popup_id: &str,
    render_item: Option<Callback<TypeaheadOption, Element>>,
    select: EventHandler<TypeaheadOption>,
    mut active: Signal<Option<usize>>,
) -> Element {
    let mut position = 0;
    let sections = items.chunk_by(|a, b| a.group == b.group).map(|section| {
        let start = position;
        position += section.len();
        let heading = section.first().and_then(|item| item.group.as_ref()).filter(|label| !label.is_empty());
        let heading_id = format!("{popup_id}-group-{start}");
        let rows = section.iter().enumerate().map(|(offset, item)| {
            let index = start + offset;
            let id = format!("{popup_id}-{index}");
            let is_selected = selected == Some(item.id.as_str());
            let is_disabled = item.is_disabled;
            let choice = item.clone();
            let content = item.element.clone().or_else(|| render_item.map(|render| render.call(item.clone()))).unwrap_or_else(|| rsx! {
                TypeaheadItem {
                    item: TypeaheadItemContent { label: item.label.clone(), element: None },
                    description: item.description.clone(), is_disabled,
                }
            });
            rsx! {
                div { key: "{item.id}", id, class: "astryx-typeahead__option", role: "option",
                    "aria-selected": is_selected.to_string(), "aria-disabled": is_disabled.then_some("true"),
                    "data-highlighted": (highlighted == Some(index)).then_some("true"),
                    onmousedown: move |event| event.prevent_default(),
                    onmousemove: move |_| { if !is_disabled { active.set(Some(index)); } },
                    onclick: move |_| select.call(choice.clone()),
                    div { class: "astryx-typeahead__option-content", {content} }
                    if is_selected { span { "aria-hidden": "true", "✓" } }
                }
            }
        });
        if let Some(heading) = heading {
            rsx! {
                div { key: "{start}", role: "group", "aria-labelledby": heading_id.clone(),
                    div { id: heading_id, class: "astryx-typeahead__heading", "{heading}" }
                    {rows}
                }
            }
        } else {
            rsx! { div { key: "{start}", role: "presentation", {rows} } }
        }
    });
    rsx! { {sections} }
}
