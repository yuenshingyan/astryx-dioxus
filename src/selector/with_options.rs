use std::collections::HashSet;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::hooks::use_announce_rendered_text::use_announce_rendered_text;
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::popover::use_popover;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::utils::is_renderable::is_renderable;
use crate::{
    BottomSheet, ElementSize, Field, FieldStatusInput, FieldStatusPlacement, Icon, IconSize,
    InputStatusType, SizeValue, SpacingStep, Spinner, SpinnerSize, VisuallyHidden, use_size,
};

use super::navigation::{Typeahead, key_time, step};
use super::selector_row_layout_context::InlineSelectorValue;
use super::{
    SelectorEntry, SelectorIndicatorPosition, SelectorOption, SelectorOptionData,
    SelectorPresentation, SelectorStatusVariant, SelectorVariant,
};

/// A controlled, rich single-choice field with a listbox or bottom sheet.
/// Unlike the legacy native `Selector`, this field requests `None` on clear.
#[component]
pub fn SelectorWithOptions(
    label: String,
    options: Vec<SelectorEntry>,
    value: Option<String>,
    on_change: EventHandler<Option<String>>,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] variant: SelectorVariant,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: SelectorStatusVariant,
    #[props(default)] indicator_position: SelectorIndicatorPosition,
    #[props(default)] presentation: SelectorPresentation,
    #[props(default)] has_clear: bool,
    #[props(default)] has_search: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_loading: bool,
    #[props(default)] html_name: Option<String>,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] start_icon: Option<Element>,
    #[props(default, into)] render_option: Option<Callback<SelectorOptionData, Element>>,
    #[props(default, into)] render_value: Option<Callback<SelectorOptionData, Element>>,
    #[props(default = "Select...".into())] placeholder: String,
    #[props(default = "Search...".into())] search_placeholder: String,
    #[props(default)] empty_text: Option<Element>,
    #[props(default)] empty_search_text: Option<Element>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
) -> Element {
    let id = format!("astryx-rich-selector-{}", current_scope_id().0);
    let trigger_id = format!("{id}-trigger");
    let list_id = format!("{id}-list");
    let label_id = format!("{id}-label");
    let search_id = format!("{id}-search");
    let group = try_consume_context::<InputGroupInternalContext>();
    let is_grouped = group.is_some();
    let is_disabled = is_disabled || group.is_some_and(|group| (group.0)().is_disabled);
    let is_read_only = is_read_only && !is_disabled;
    let can_edit = !is_disabled && !is_read_only;
    let size = use_size(size).as_str();
    let mut compact = use_signal(|| false);
    let mut open_sheet = use_signal(|| None::<bool>);
    let mut query = use_signal(String::new);
    let mut highlighted = use_signal(|| None::<String>);
    let mut typeahead = use_signal(Typeahead::default);
    let mut trigger_node = use_signal(|| None::<MountedEvent>);
    let mut search_node = use_signal(|| None::<MountedEvent>);
    let is_open = can_edit && open_sheet().is_some();
    let prefers_sheet = match presentation {
        SelectorPresentation::Popover => false,
        SelectorPresentation::BottomSheet => true,
        SelectorPresentation::Adaptive => compact(),
    };
    let is_sheet = open_sheet().unwrap_or(prefers_sheet);
    let close = use_callback(move |()| {
        open_sheet.set(None);
        query.set(String::new());
        highlighted.set(None);
        typeahead.set(Typeahead::default());
    });
    use_effect(use_reactive((&can_edit,), move |(can_edit,)| {
        if !can_edit && open_sheet.peek().is_some() {
            close.call(());
        }
    }));
    let popover_close = use_callback(move |_: bool| close.call(()));
    let (_, _, popover_mount) = use_popover(id.clone(), Some(is_open), Some(popover_close));
    let mount = use_runtime(
        id.clone(),
        use_callback(move |message: String| match message.as_str() {
            "compact" => compact.set(true),
            "wide" => compact.set(false),
            "blur" => close.call(()),
            _ => (),
        }),
    );

    let options = filter_options(&options, "", &mut HashSet::new());
    let mut all = Vec::new();
    collect_options(&options, &mut all);
    let selected = all
        .iter()
        .copied()
        .find(|option| Some(&option.value) == value.as_ref());
    let current_query = query();
    let needle = current_query.trim().to_lowercase();
    let visible = filter_options(&options, &needle, &mut HashSet::new());
    let mut matches = Vec::new();
    collect_options(&visible, &mut matches);
    let enabled: Rc<[_]> = matches
        .iter()
        .copied()
        .filter(|option| !option.is_disabled)
        .cloned()
        .collect();
    let active = highlighted().filter(|value| enabled.iter().any(|option| &option.value == value));
    let active_id = active.as_ref().map(|value| option_id(&id, value));
    let selected_value = selected.map(|option| option.value.clone());
    let commit = use_callback(move |value: String| {
        if can_edit {
            close.call(());
            on_change.call(Some(value));
        }
    });
    let open = use_callback({
        let enabled = enabled.clone();
        let selected_value = selected_value.clone();
        move |key: Option<Key>| {
            let initial = if has_search && key.is_none() {
                None
            } else {
                selected_value
                    .as_ref()
                    .and_then(|value| enabled.iter().find(|option| &option.value == value))
                    .or_else(|| {
                        if key == Some(Key::ArrowUp) {
                            enabled.last()
                        } else {
                            enabled.first()
                        }
                    })
            };
            typeahead.set(Typeahead::default());
            highlighted.set(initial.map(|option| option.value.clone()));
            open_sheet.set(Some(prefers_sheet));
        }
    });
    let search_index: Vec<_> = all
        .into_iter()
        .filter(|option| !option.is_disabled)
        .map(|option| (option.label.to_lowercase(), option.value.clone()))
        .collect();
    let set_query = use_callback(move |next: String| {
        let needle = next.trim().to_lowercase();
        highlighted.set(
            search_index
                .iter()
                .find(|(label, _)| label.contains(&needle))
                .map(|(_, value)| value.clone()),
        );
        query.set(next);
    });
    let navigate = use_callback({
        let enabled = enabled.clone();
        move |key: Key| {
            let current = enabled
                .iter()
                .position(|option| Some(&option.value) == highlighted.peek().as_ref());
            if let Some(next) = step(current, enabled.len(), &key) {
                highlighted.set(Some(enabled[next].value.clone()));
            }
        }
    });
    let commit_highlight = use_callback({
        let active = active.clone();
        move |()| {
            if let Some(value) = active.clone() {
                commit.call(value);
            }
        }
    });
    let on_list_key = use_callback(move |event: KeyboardEvent| {
        if !can_edit || !is_open || event.is_composing() {
            return;
        }
        match event.key() {
            Key::ArrowDown | Key::ArrowUp => navigate.call(event.key()),
            Key::Home | Key::End if !has_search => navigate.call(event.key()),
            Key::Enter => commit_highlight.call(()),
            Key::Escape => close.call(()),
            _ => return,
        }
        event.prevent_default();
    });
    let on_trigger_key = use_callback(move |event: KeyboardEvent| {
        if !event.is_composing() {
            let key = event.key();
            if !can_edit && (key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ")) {
                event.prevent_default();
                return;
            }
            if can_edit {
                match &key {
                    Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End if !is_open => {
                        event.prevent_default();
                        open.call(Some(key));
                        return;
                    }
                    Key::Enter
                    | Key::Escape
                    | Key::ArrowDown
                    | Key::ArrowUp
                    | Key::Home
                    | Key::End
                        if is_open =>
                    {
                        on_list_key.call(event.clone());
                        if !event.default_action_enabled() {
                            return;
                        }
                    }
                    Key::Enter => {
                        event.prevent_default();
                        open.call(None);
                        return;
                    }
                    Key::Character(text)
                        if !event
                            .modifiers()
                            .intersects(Modifiers::CONTROL | Modifiers::META | Modifiers::ALT) =>
                    {
                        let time = key_time(&event);
                        if text == " " && (has_search || !typeahead.peek().has_prefix(time)) {
                            if is_open {
                                commit_highlight.call(());
                            } else {
                                open.call(None);
                            }
                        } else if has_search {
                            if !is_open {
                                open.call(None);
                            }
                            let mut next = query.peek().clone();
                            next.push_str(text);
                            set_query.call(next);
                        } else {
                            let from = if is_open {
                                highlighted.peek().clone()
                            } else {
                                selected_value.clone()
                            };
                            let current = enabled
                                .iter()
                                .position(|option| Some(&option.value) == from.as_ref());
                            let next = typeahead
                                .write()
                                .find(text, time, &enabled, current)
                                .map(|index| enabled[index].value.clone());
                            if let Some(next) = next {
                                if is_open {
                                    highlighted.set(Some(next));
                                } else {
                                    on_change.call(Some(next));
                                }
                            }
                        }
                        event.prevent_default();
                        return;
                    }
                    _ => (),
                }
            }
        }
        if let Some(handler) = onkeydown {
            handler.call(event);
        }
    });

    let status_placement = if variant == SelectorVariant::Input
        && matches!(
            status_variant,
            SelectorStatusVariant::Auto | SelectorStatusVariant::Attached
        ) {
        FieldStatusPlacement::Attached
    } else {
        FieldStatusPlacement::Detached
    };
    let severity = status.as_ref().map(|status| status.status_type);
    let status_tooltip = status_variant == SelectorStatusVariant::Tooltip || is_grouped;
    let status_indicator =
        severity.filter(|_| status_tooltip || status_placement == FieldStatusPlacement::Attached);
    let disabled_message =
        disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let tooltip = disabled_message.or_else(|| {
        status_tooltip
            .then(|| status.as_ref()?.message.clone())
            .flatten()
            .filter(|text| !text.trim().is_empty())
    });
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{trigger_id}-desc"));
    let status_id = (!status_tooltip)
        .then(|| {
            let status = status.as_ref()?;
            status
                .message
                .as_ref()
                .filter(|message| !message.is_empty())?;
            Some(
                status
                    .message_id
                    .clone()
                    .unwrap_or_else(|| format!("{trigger_id}-status")),
            )
        })
        .flatten();
    let tooltip_id = tooltip.as_ref().map(|_| format!("{trigger_id}-tooltip"));
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        tooltip_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let tooltip_mount = use_feedback_controller(
        PressFeedbackConfig {
            id: trigger_id.clone(),
            label: label.clone(),
            tooltip: tooltip.clone(),
            is_icon_only: false,
            is_loading: false,
            is_disabled: false,
        },
        false,
        tooltip.is_some(),
    );
    let start_icon = start_icon.filter(is_renderable);
    let selected_content = if let Some(option) = selected {
        if let Some(renderer) = render_value {
            renderer.call(option.clone())
        } else {
            default_option(option, start_icon.is_none(), false)
        }
    } else {
        rsx! { span { class: "astryx-rich-selector__placeholder", "{placeholder}" } }
    };
    let has_value_clear = can_edit && has_clear && value.is_some();
    let clear_label = format!("Clear {label} selection");
    let search_empty = !needle.is_empty();
    let empty = if matches.is_empty() && !is_loading {
        Some(if search_empty {
            empty_search_text.unwrap_or_else(|| rsx! { "No results found" })
        } else {
            empty_text.unwrap_or_else(|| rsx! { "No options" })
        })
    } else {
        None
    };
    let empty_id = format!("{id}-empty");
    let announce_empty = use_announce_rendered_text(
        format!("#{empty_id}"),
        is_open && empty.is_some(),
        String::new(),
    );
    let count = matches.len();
    let count_text = (is_open && has_search && count != 0).then(|| {
        if count == 1 {
            "1 result".to_owned()
        } else {
            format!("{count} results")
        }
    });
    let list_key = use_callback(move |event: KeyboardEvent| {
        if has_search {
            on_list_key.call(event);
        } else {
            on_trigger_key.call(event);
        }
    });
    let row_state = RowState {
        id: &id,
        selected,
        active: active.as_deref(),
        indicator_position,
        render_option,
        commit,
        highlighted,
    };
    let rows = render_rows(&visible, &row_state);
    let list_active = (is_sheet && !has_search)
        .then_some(active_id.clone())
        .flatten();
    let search_active = has_search.then_some(active_id.clone()).flatten();
    let trigger_active = (!has_search && !is_sheet).then_some(active_id).flatten();
    let panel = rsx! {
        div { class: "astryx-rich-selector__panel",
            if has_search {
                div { class: "astryx-rich-selector__search",
                    Icon { size: IconSize::Small, icon: glyph("M10.5 18a7.5 7.5 0 1 1 0-15 7.5 7.5 0 0 1 0 15ZM16 16l5 5") }
                    input { id: search_id, r#type: "text", role: "combobox", autocomplete: "off", value: current_query.clone(),
                        "data-autofocus": "selector-search", "aria-required": (is_required && !is_optional).then_some("true"),
                        placeholder: search_placeholder.clone(), "aria-label": search_placeholder,
                        "aria-expanded": is_open.to_string(), "aria-controls": list_id.clone(), "aria-autocomplete": "list",
                        "aria-activedescendant": search_active,
                        onmounted: move |event| search_node.set(Some(event)),
                        oninput: move |event| set_query.call(event.value()), onkeydown: on_list_key,
                    }
                    if !current_query.is_empty() {
                        InputClearButton { label: "Clear search", onclick: move |_| {
                            focus_node(search_node);
                            set_query.call(String::new());
                        } }
                    }
                }
            }
            div { id: list_id.clone(), class: "astryx-rich-selector__list", role: "listbox", "aria-label": label.clone(),
                tabindex: (is_sheet && !has_search).then_some(-1), "aria-activedescendant": list_active,
                "aria-busy": is_loading.then_some("true"), onkeydown: list_key,
                {rows}
            }
            if let Some(empty) = empty {
                div { id: empty_id, class: "astryx-rich-selector__empty", onmounted: announce_empty, {empty} }
            }
        }
    };
    let group_style = is_grouped
        .then(|| {
            width
                .as_ref()
                .and_then(|width| width.as_css().ok())
                .map(|width| format!("inline-size:{width}"))
        })
        .flatten();
    let sheet_label = label.clone();
    let value_id = format!("{id}-value");
    let search_labelled_by = format!("{label_id} {value_id}");
    let sheet_close = use_callback(move |open: bool| {
        if !open {
            close.call(());
        }
    });
    let control = rsx! {
        div { id: format!("{id}-root"), class: "astryx-rich-selector", style: group_style, onmounted: mount,
            "data-variant": variant.as_str(), "data-size": size, "data-status": severity.map(InputStatusType::as_str),
            "data-open": is_open.to_string(), "data-sheet": is_sheet.to_string(),
            "data-grouped": is_grouped.then_some("true"), "data-has-clear": has_value_clear.then_some("true"),
            if is_grouped {
                VisuallyHidden { id: label_id.clone(), "{label}" }
                if let Some(text) = description.clone() { VisuallyHidden { id: description_id.clone(), "{text}" } }
            }
            button { id: trigger_id.clone(), class: "astryx-rich-selector__trigger", r#type: "button",
                role: (!has_search || is_read_only).then_some("combobox"),
                "aria-labelledby": if has_search && !is_read_only { search_labelled_by } else { label_id.clone() }, "aria-expanded": is_open.to_string(),
                "aria-haspopup": (!is_read_only).then_some(if is_sheet { "dialog" } else { "listbox" }),
                "aria-controls": (!is_read_only).then_some(list_id), "aria-activedescendant": trigger_active,
                "aria-readonly": is_read_only.then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                "aria-required": (is_required && !is_optional && (!has_search || is_read_only)).then_some("true"),
                "aria-busy": is_loading.then_some("true"),
                "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                "data-astryx-feedback-id": trigger_id.clone(),
                onmounted: move |event: MountedEvent| { trigger_node.set(Some(event.clone())); tooltip_mount.call(event); },
                onclick: move |event: MouseEvent| {
                    if !can_edit {
                        event.prevent_default();
                        return;
                    }
                    if let Some(handler) = onclick { handler.call(event); }
                    if is_open { close.call(()); } else { open.call(None); }
                },
                onfocus: move |event: FocusEvent| {
                    if let Some(handler) = onfocus { handler.call(event); }
                    typeahead.set(Typeahead::default());
                },
                onkeydown: on_trigger_key,
                {start_icon}
                span { id: value_id, class: "astryx-rich-selector__value",
                    if is_grouped {
                        InlineSelectorValue { {selected_content} }
                    } else {
                        {selected_content}
                    }
                }
                if is_loading { Spinner { size: SpinnerSize::Small, is_decorative: true } }
                if let Some(severity) = status_indicator {
                    Icon { size: IconSize::Small, color: "var(--_selector-status)", icon: status_icon(severity) }
                } else if !is_read_only {
                    Icon { size: IconSize::Small, class: "astryx-rich-selector__chevron", icon: glyph("m6 9 6 6 6-6") }
                }
            }
            if has_value_clear {
                span { class: "astryx-rich-selector__clear",
                    InputClearButton { label: clear_label, onclick: move |_| {
                        focus_node(trigger_node);
                        close.call(());
                        on_change.call(None);
                    } }
                }
            }
            if let Some(name) = html_name.filter(|_| !is_disabled) {
                input { r#type: "hidden", name, value: value.unwrap_or_default() }
            }
            {tooltip_element(&trigger_id, tooltip.as_deref())}
            if !is_read_only {
                if is_sheet {
                    BottomSheet { label: sheet_label, is_open, on_open_change: sheet_close, padding: SpacingStep::Zero, {panel} }
                } else {
                    div { id: id.clone(), class: "astryx-popover astryx-rich-selector__popover", popover: "manual", tabindex: -1,
                        "data-open": is_open.to_string(), "data-placement": "below", "data-popover-focus": has_search.to_string(),
                        style: "position-anchor:--{id}", onmounted: popover_mount,
                        {panel}
                    }
                }
            }
            VisuallyHidden { role: "status", "aria-live": "polite", "aria-atomic": "true", {count_text} }
        }
    };
    if is_grouped {
        return control;
    }
    rsx! {
        Field { class: "astryx-rich-selector-field", label, input_id: trigger_id, label_id, description, description_id,
            width, status: if status_tooltip { None } else { status }, status_variant: status_placement,
            is_label_hidden, is_optional, is_required, is_disabled, {control}
        }
    }
}

fn use_runtime(id: String, receive: EventHandler<String>) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    EventHandler::new(move |_| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
        let mut eval = document::eval(include_str!("selector_runtime.js"));
        let _ = eval.send(id.clone());
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(message) = eval.recv::<String>().await {
                receive.call(message);
            }
        });
    })
}

fn focus_node(node: Signal<Option<MountedEvent>>) {
    if let Some(node) = node.peek().clone() {
        spawn(async move {
            let _ = node.data().set_focus(true).await;
        });
    }
}

fn filter_options(
    options: &[SelectorEntry],
    needle: &str,
    seen: &mut HashSet<String>,
) -> Vec<SelectorEntry> {
    let mut result = Vec::new();
    let mut needs_divider = false;
    for entry in options {
        let next = match entry {
            SelectorEntry::Option(option)
                if !option.value.is_empty()
                    && seen.insert(option.value.clone())
                    && option.label.to_lowercase().contains(needle) =>
            {
                entry.clone()
            }
            SelectorEntry::Section { title, options } => {
                let options = filter_options(options, needle, seen);
                if options.is_empty() {
                    continue;
                }
                SelectorEntry::Section {
                    title: title.clone(),
                    options,
                }
            }
            SelectorEntry::Divider => {
                needs_divider = !result.is_empty();
                continue;
            }
            _ => continue,
        };
        if needs_divider {
            result.push(SelectorEntry::Divider);
            needs_divider = false;
        }
        result.push(next);
    }
    result
}

fn collect_options<'a>(entries: &'a [SelectorEntry], options: &mut Vec<&'a SelectorOptionData>) {
    for entry in entries {
        match entry {
            SelectorEntry::Option(option) => options.push(option),
            SelectorEntry::Section {
                options: children, ..
            } => collect_options(children, options),
            SelectorEntry::Divider => (),
        }
    }
}

fn option_id(id: &str, value: &str) -> String {
    let suffix = value
        .chars()
        .map(|ch| format!("-{:x}", u32::from(ch)))
        .collect::<String>();
    format!("{id}-option{suffix}")
}

fn glyph(path: &'static str) -> Element {
    rsx! { svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75",
        stroke_linecap: "round", stroke_linejoin: "round", path { d: path }
    } }
}

fn default_option(
    option: &SelectorOptionData,
    shows_icon: bool,
    shows_description: bool,
) -> Element {
    rsx! {
        SelectorOption { label: option.label.clone(), description: if shows_description { option.description.clone().map(Into::into) } else { None },
            icon: if shows_icon { option.icon.clone() } else { None },
        }
    }
}

struct RowState<'a> {
    id: &'a str,
    selected: Option<&'a SelectorOptionData>,
    active: Option<&'a str>,
    indicator_position: SelectorIndicatorPosition,
    render_option: Option<Callback<SelectorOptionData, Element>>,
    commit: EventHandler<String>,
    highlighted: Signal<Option<String>>,
}

fn render_rows(entries: &[SelectorEntry], state: &RowState<'_>) -> Element {
    let rows = entries.iter().enumerate().map(|(index, entry)| {
        match entry {
            SelectorEntry::Divider => rsx! { div { key: "divider-{index}", class: "astryx-rich-selector__divider", role: "separator" } },
            SelectorEntry::Section { title, options } => rsx! {
                div { key: "section-{index}", role: "group", "aria-label": title.clone(),
                    div { class: "astryx-rich-selector__section", "aria-hidden": "true", "{title}" }
                    {render_rows(options, state)}
                }
            },
            SelectorEntry::Option(option) => {
                let id = option_id(state.id, &option.value);
                let is_selected = state.selected.is_some_and(|selected| selected.value == option.value);
                let is_highlighted = state.active == Some(option.value.as_str());
                let is_disabled = option.is_disabled;
                let value = option.value.clone();
                let hover_value = value.clone();
                let commit = state.commit;
                let mut highlighted = state.highlighted;
                let content = state.render_option.map_or_else(|| default_option(option, true, true), |render| render.call(option.clone()));
                let indicator = is_selected.then(|| rsx! { Icon { size: IconSize::Small, color: "var(--color-icon-secondary)", icon: glyph("m5 12 4 4L19 6") } });
                let at_start = state.indicator_position == SelectorIndicatorPosition::Start;
                let (start, end) = if at_start { (indicator, None) } else { (None, indicator) };
                rsx! {
                    div { key: "{id}", id, class: "astryx-rich-selector__row", role: "option",
                        "aria-selected": is_selected.to_string(), "aria-disabled": is_disabled.then_some("true"),
                        "data-highlighted": is_highlighted.then_some("true"),
                        onmouseenter: move |_| { if !is_disabled { highlighted.set(Some(hover_value.clone())); } },
                        onmousedown: move |event| event.prevent_default(),
                        onclick: move |_| { if !is_disabled { commit.call(value.clone()); } },
                        {start}
                        div { class: "astryx-rich-selector__row-content", {content} }
                        {end}
                    }
                }
            }
        }
    });
    rsx! { {rows} }
}
