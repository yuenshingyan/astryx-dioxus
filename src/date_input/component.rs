use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};
use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::i18n::{use_locale, use_message};
use crate::icon::{Icon, IconSize};
use crate::{
    BottomSheet, Calendar, ElementSize, EntryErrorBehavior, Field, FieldStatusInput,
    FieldStatusPlacement, InputStatusType, Popover, SizeValue, Spinner, SpinnerSize, use_size,
};

use super::native_date::is_partial_entry;
use super::typed_date::{format_date, parse};

/// Requested picker presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateInputPresentation {
    Popover,
    BottomSheet,
    Native,
    AdaptiveBottomSheet,
    #[default]
    AdaptiveNative,
}

/// Compatibility mapping used only when `presentation` is not supplied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateInputNativePicker {
    #[default]
    Touch,
    Always,
    Never,
}

impl From<DateInputNativePicker> for DateInputPresentation {
    fn from(picker: DateInputNativePicker) -> Self {
        match picker {
            DateInputNativePicker::Touch => Self::AdaptiveNative,
            DateInputNativePicker::Always => Self::Native,
            DateInputNativePicker::Never => Self::AdaptiveBottomSheet,
        }
    }
}

/// Display format of a committed value on an Astryx surface.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DateInputFormat {
    Date,
    #[default]
    DateLong,
    DateWeekday,
    SystemDate,
    /// Receives a Gregorian ISO date. Output must be readable to recommit it.
    Custom(Callback<String, String>),
}

/// An async action invoked after `on_change` with the same ISO value.
pub type DateInputChangeAction = Callback<Option<String>, Pin<Box<dyn Future<Output = ()>>>>;
/// A Gregorian ISO date predicate; return false to make that day unavailable.
pub type DateInputConstraint = Callback<String, bool>;

/// Reason a date entry could not be accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateInputEntryErrorKind {
    Unreadable,
    Incomplete,
    Nonexistent,
    OutOfRange,
    Unavailable,
}

/// Rejected typed text and, for range or availability errors, its ISO date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateInputEntryError {
    pub kind: DateInputEntryErrorKind,
    pub text: String,
    pub date: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Native,
    Popover,
    Sheet,
}

impl Surface {
    fn resolve(presentation: DateInputPresentation, coarse: bool, needs_calendar: bool) -> Self {
        let surface = match presentation {
            DateInputPresentation::Native => Self::Native,
            DateInputPresentation::BottomSheet => Self::Sheet,
            DateInputPresentation::AdaptiveNative if coarse => Self::Native,
            DateInputPresentation::AdaptiveBottomSheet if coarse => Self::Sheet,
            _ => Self::Popover,
        };
        if surface == Self::Native && needs_calendar {
            if coarse { Self::Sheet } else { Self::Popover }
        } else {
            surface
        }
    }
}

/// Controlled Gregorian ISO date field with typed, calendar and native entry.
#[component]
pub fn DateInput(
    label: String,
    #[props(default)] value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<Option<String>>>,
    #[props(default)] min: Option<String>,
    #[props(default)] max: Option<String>,
    #[props(default)] description: Option<String>,
    /// IDs of additional elements that describe the control.
    #[props(default)]
    described_by: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    #[props(default)] html_name: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_loading: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] has_clear: bool,
    /// Accessible clear button name. Defaults to `Clear {label}`.
    #[props(default)]
    clear_label: Option<String>,
    #[props(default)] is_label_hidden: bool,
    /// Receives the mounted input of the current presentation.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] id: Option<String>,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] presentation: Option<DateInputPresentation>,
    /// Deprecated picker selector; `presentation` takes precedence.
    #[props(default)]
    native_picker: Option<DateInputNativePicker>,
    #[props(default)] format: DateInputFormat,
    #[props(default)] entry_error_behavior: Option<EntryErrorBehavior>,
    #[props(default)] change_action: Option<DateInputChangeAction>,
    #[props(default)] on_entry_error_change: Option<EventHandler<Option<DateInputEntryError>>>,
    #[props(default)] date_constraints: Vec<DateInputConstraint>,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] control_class: String,
    #[props(default)] control_style: String,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(default)] onchange: Option<EventHandler<FormEvent>>,
    #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = input, extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let owner = use_hook(|| format!("astryx-date-input-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| owner.clone());
    let picker_id = format!("{owner}-picker");
    let mut coarse = use_signal(|| false);
    let mut today = use_signal(|| None::<String>);
    let mut open = use_signal(|| false);
    let mut draft = use_signal(|| None::<String>);
    let mut last_typed = use_signal(|| None::<String>);
    let mut committed_rejection = use_signal(|| false);
    let mut rejection = use_signal(|| None::<DateInputEntryError>);
    let mut reported = use_signal(|| None::<DateInputEntryError>);
    let mut rejection_revision = use_signal(|| 0_u64);
    let mut optimistic = use_signal(|| None::<Option<String>>);
    let mut input_node = use_signal(|| None::<MountedEvent>);
    let mut previous = use_signal(|| None::<(Option<String>, Surface, String)>);
    let mut should_focus_picker = use_signal(|| false);
    let mut media = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *media.peek() {
            let _ = eval.send(());
        }
    });
    let layout = try_consume_context::<FormLayoutContext>().map(|context| context());
    let policy = entry_error_behavior
        .or_else(|| layout.and_then(|settings| settings.default_entry_error_behavior))
        .unwrap_or(EntryErrorBehavior::Complete);
    let is_required = is_required
        || (!is_optional
            && layout.is_some_and(|settings| {
                settings.default_optionality == Some(FormOptionality::Required)
            }));
    let is_optional = is_optional && !is_required;
    let size = use_size(size).as_str();
    let surface = Surface::resolve(
        presentation.unwrap_or_else(|| native_picker.unwrap_or_default().into()),
        coarse(),
        !date_constraints.is_empty(),
    );
    let is_native = surface == Surface::Native;
    let locale = use_locale();
    let is_locked = is_disabled || is_loading || optimistic().is_some();
    let is_busy = is_loading || optimistic().is_some();
    let displayed = optimistic().unwrap_or_else(|| value.clone());

    let notify = use_callback(move |next: Option<DateInputEntryError>| {
        if let Some(handler) = on_entry_error_change {
            handler.call(next);
        }
    });
    use_drop(move || {
        if reported.peek().is_some() {
            notify.call(None);
        }
    });
    let report = use_callback(move |next: Option<DateInputEntryError>| {
        if *rejection.peek() != next {
            rejection.set(next.clone());
            let revision = *rejection_revision.peek();
            rejection_revision.set(revision.wrapping_add(1));
        }
        let next = if surface == Surface::Popover {
            next
        } else {
            None
        };
        if *reported.peek() != next {
            reported.set(next.clone());
            notify.call(next);
        }
    });
    let reset = use_callback(move |()| {
        draft.set(None);
        last_typed.set(None);
        committed_rejection.set(false);
        report.call(None);
    });
    let validate = use_callback({
        let (min, max, constraints) = (min.clone(), max.clone(), date_constraints.clone());
        move |date: String| reject_date(&date, min.as_deref(), max.as_deref(), &constraints)
    });
    let emit = use_callback({
        let value = value.clone();
        move |next: Option<String>| {
            if is_disabled || is_loading || optimistic.peek().is_some() || next == value {
                return;
            }
            if let Some(handler) = on_change {
                handler.call(next.clone());
            }
            if let Some(action) = change_action {
                optimistic.set(Some(next.clone()));
                spawn(async move {
                    action.call(next).await;
                    optimistic.set(None);
                });
            }
        }
    });
    let evaluate = use_callback({
        let locale = locale.clone();
        move |(text, is_commit): (String, bool)| {
            let date = if is_native {
                Ok(text.clone())
            } else {
                parse(&text, is_commit, &locale)
            };
            let date = date.map_err(|kind| DateInputEntryError {
                kind,
                text: text.clone(),
                date: None,
            })?;
            if let Some(kind) = validate.call(date.clone()) {
                let date = matches!(
                    kind,
                    DateInputEntryErrorKind::OutOfRange | DateInputEntryErrorKind::Unavailable
                )
                .then_some(date);
                return Err(DateInputEntryError { kind, text, date });
            }
            Ok(date)
        }
    });
    let edit = use_callback(move |text: String| {
        if is_locked || optimistic.peek().is_some() {
            return;
        }
        // Native pickers may dispatch both input and change for one edit.
        if is_native && draft.peek().as_ref() == Some(&text) {
            return;
        }
        draft.set(Some(text.clone()));
        committed_rejection.set(false);
        if text.trim().is_empty() {
            report.call(None);
            last_typed.set(None);
            if is_native {
                emit.call(None);
            }
            return;
        }
        match evaluate.call((text, false)) {
            Ok(date) => {
                report.call(None);
                if last_typed.peek().as_ref() != Some(&date) {
                    last_typed.set(Some(date.clone()));
                    emit.call(Some(date));
                }
            }
            Err(error) => {
                last_typed.set(None);
                if !is_native
                    && policy == EntryErrorBehavior::Complete
                    && is_complete_error(error.kind)
                {
                    report.call(Some(error));
                }
            }
        }
    });
    let commit = use_callback(move |()| {
        if is_locked || optimistic.peek().is_some() {
            return;
        }
        let Some(text) = draft.peek().clone() else {
            return;
        };
        if text.trim().is_empty() {
            reset.call(());
            if !is_native {
                emit.call(None);
            }
        } else {
            match evaluate.call((text, true)) {
                Ok(date) => {
                    let should_emit = last_typed.peek().as_ref() != Some(&date);
                    reset.call(());
                    if should_emit {
                        emit.call(Some(date));
                    }
                }
                Err(error) => {
                    committed_rejection.set(true);
                    report.call(Some(error));
                }
            }
        }
    });
    use_effect(use_reactive(
        (
            &value,
            &surface,
            &is_locked,
            &min,
            &max,
            &date_constraints,
            &policy,
            &locale,
        ),
        move |(value, surface, is_locked, _, _, _, policy, locale)| {
            let old = previous.peek().clone();
            let has_surface_changed = old.as_ref().is_some_and(|(_, prior, _)| *prior != surface);
            let has_locale_changed = old.as_ref().is_some_and(|(_, _, prior)| *prior != locale);
            let has_external_value = old.as_ref().is_some_and(|(prior, _, _)| *prior != value)
                && (surface != Surface::Popover || value != *last_typed.peek());
            let current = (value, surface, locale);
            if old.as_ref() != Some(&current) {
                previous.set(Some(current));
            }
            if has_surface_changed || is_locked {
                open.set(false);
            }
            if has_surface_changed || has_locale_changed || has_external_value || is_locked {
                reset.call(());
            } else if let Some(text) = draft.peek().clone().filter(|text| !text.trim().is_empty()) {
                let has_committed = *committed_rejection.peek();
                match evaluate.call((text, has_committed)) {
                    Ok(_) => report.call(None),
                    Err(error)
                        if has_committed
                            || (surface == Surface::Popover
                                && policy == EntryErrorBehavior::Complete
                                && is_complete_error(error.kind)) =>
                    {
                        report.call(Some(error));
                    }
                    Err(_) => {}
                }
            }
        },
    ));

    if [&value, &min, &max]
        .into_iter()
        .flatten()
        .any(|date| !is_valid_date(date))
        || min
            .as_ref()
            .zip(max.as_ref())
            .is_some_and(|(min, max)| min > max)
    {
        return VNode::empty();
    }
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{id}-description"));
    let is_current_surface = previous
        .peek()
        .as_ref()
        .is_none_or(|(_, prior, _)| *prior == surface);
    let shown = rejection().filter(|_| !is_locked && is_current_surface);
    let has_caller_error = on_entry_error_change.is_some()
        && status.as_ref().is_some_and(|status| {
            status.status_type == InputStatusType::Error
                && status
                    .message
                    .as_ref()
                    .is_some_and(|message| !message.is_empty())
        });
    let status = if let Some(error) = &shown
        && !has_caller_error
    {
        Some(FieldStatusInput {
            status_type: InputStatusType::Error,
            message: Some(error_message(error.kind)),
            message_id: None,
        })
    } else {
        status
    };
    let severity = status.as_ref().map(|status| status.status_type);
    let caller_message = if has_caller_error {
        status.as_ref().and_then(|status| status.message.clone())
    } else {
        None
    };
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
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{owner}-disabled"));
    let input_attribute = |name| {
        attributes.iter().find_map(|attr| match &attr.value {
            AttributeValue::Text(text) if attr.name == name => Some(text.clone()),
            _ => None,
        })
    };
    let native_described_by = input_attribute("aria-describedby");
    let html_name = html_name.or_else(|| input_attribute("name"));
    let html_form = input_attribute("form");
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
        described_by.as_deref(),
        native_described_by.as_deref(),
    ]
    .into_iter()
    .flatten()
    .flat_map(str::split_ascii_whitespace)
    .collect::<Vec<_>>()
    .join(" ");
    let should_show_clear = has_clear && displayed.is_some() && !is_locked;
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| {
            use_message("@astryx.dateInput.clear", "Clear {label}").replace("{label}", &label)
        });
    let open_label = use_message("@astryx.dateInput.openCalendar", "Open calendar");
    let placeholder = placeholder
        .unwrap_or_else(|| use_message("@astryx.dateInput.placeholder", "Select a date"));
    let native_display = is_native
        .then(|| {
            displayed.as_ref().map_or_else(
                || placeholder.clone(),
                |date| format_date(date, format, &locale),
            )
        })
        .filter(|text| !text.is_empty());
    let current_draft = draft()
        .filter(|_| !is_locked && is_current_surface && !(is_native && committed_rejection()));
    let text = current_draft.unwrap_or_else(|| {
        displayed.as_ref().map_or_else(String::new, |date| {
            if is_native {
                date.clone()
            } else {
                format_date(date, format, &locale)
            }
        })
    });
    let is_open = open() && !is_locked && !is_native && is_current_surface;
    let default_focused_date = displayed.clone().or_else(&*today).or_else(|| min.clone());
    let default_focused_date = default_focused_date.map_or_else(String::new, |date| {
        if let Some(min) = &min
            && date < *min
        {
            min.clone()
        } else if let Some(max) = &max
            && date > *max
        {
            max.clone()
        } else {
            date
        }
    });
    let calendar = rsx! {
        div { id: picker_id.clone(),
            onkeydown: move |event: KeyboardEvent| {
                if surface == Surface::Popover && event.key() == Key::Escape && !event.is_composing() {
                    event.prevent_default();
                    event.stop_propagation();
                    open.set(false);
                    focus_input(input_node);
                }
            },
            if is_open {
                Calendar { default_focused_date, value: displayed.clone(), min: min.clone(), max: max.clone(), on_change: move |date: String| {
                    if !is_locked && validate.call(date.clone()).is_none() {
                        open.set(false);
                        reset.call(());
                        emit.call(Some(date));
                        focus_input(input_node);
                    }
                } }
            }
        }
    };
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "id" | "type"
                    | "name"
                    | "value"
                    | "defaultvalue"
                    | "min"
                    | "max"
                    | "required"
                    | "disabled"
                    | "readonly"
                    | "role"
                    | "aria-busy"
                    | "aria-disabled"
                    | "aria-invalid"
                    | "aria-describedby"
                    | "aria-haspopup"
                    | "aria-expanded"
                    | "aria-controls"
                    | "aria-autocomplete"
            )
        })
        .collect();
    let media_owner = owner.clone();
    rsx! {
        Field { class: format!("astryx-date-input {class}"), style, label, input_id: id.clone(),
            is_label_hidden, is_disabled, is_required, is_optional, label_tooltip,
            width, description, description_id, status, status_variant,
            div { class: "astryx-date-input__entry", "data-size": size,
                "data-status": severity.map(InputStatusType::as_str), "data-disabled": is_disabled.then_some("true"),
                div { class: "astryx-date-input__slot", "data-formatted-native": native_display.is_some().then_some("true"),
                input { class: format!("astryx-date-input__control {control_class}"), style: control_style,
                    id: id.clone(), r#type: if is_native { "date" } else { "text" },
                    name: if is_native && !is_disabled { html_name.as_deref() } else { None },
                    value: text, min: if is_native { min } else { None }, max: if is_native { max } else { None },
                    placeholder: (!is_native).then_some(placeholder), required: is_required,
                    readonly: is_locked || surface == Surface::Sheet,
                    role: (surface == Surface::Popover).then_some("combobox"),
                    "aria-haspopup": (!is_native).then_some("dialog"),
                    "aria-expanded": (!is_native).then(|| is_open.to_string()),
                    "aria-controls": (!is_native).then_some(picker_id.clone()),
                    "aria-busy": is_busy.then_some("true"), "aria-disabled": is_locked.then_some("true"),
                    "aria-autocomplete": (surface == Surface::Popover).then_some("none"),
                    "aria-required": is_required.then_some("true"),
                    "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "data-date-input-owner": owner, "data-date-input-caller-error": caller_message,
                    "data-date-input-rejection": shown.is_some().then(|| rejection_revision().to_string()),
                    onmounted: move |event: MountedEvent| {
                        input_node.set(Some(event.clone()));
                        if media.peek().is_none() {
                            let mut eval = document::eval(&format!("{}\n{}", ANNOUNCE_CONTROLLER, include_str!("media.js")));
                            let _ = eval.send(&media_owner);
                            media.set(Some(eval));
                            spawn(async move {
                                if let Ok(date) = eval.recv::<String>().await { today.set(Some(date)); }
                                while let Ok(matches) = eval.recv::<bool>().await { coarse.set(matches); }
                            });
                        }
                        if let Some(handler) = onmounted { handler.call(event); }
                    },
                    oninput: move |event: FormEvent| {
                        if surface != Surface::Sheet && !(is_native && is_partial_entry(&event)) {
                            edit.call(event.value());
                        }
                        if let Some(handler) = oninput { handler.call(event); }
                    },
                    onchange: move |event: FormEvent| {
                        if is_native && !is_partial_entry(&event) { edit.call(event.value()); }
                        if let Some(handler) = onchange { handler.call(event); }
                    },
                    onfocus: move |event| { if let Some(handler) = onfocus { handler.call(event); } },
                    onblur: move |event| {
                        if !*open.peek() { commit.call(()); }
                        if let Some(handler) = onblur { handler.call(event); }
                    },
                    onclick: move |event: MouseEvent| {
                        if is_locked { event.prevent_default(); }
                        else if surface != Surface::Native && !*open.peek() {
                            should_focus_picker.set(surface == Surface::Sheet);
                            open.set(true);
                        }
                        if let Some(handler) = onclick { handler.call(event); }
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if !event.is_composing() {
                            match event.key() {
                                Key::Escape if *open.peek() => { event.prevent_default(); open.set(false); focus_input(input_node); }
                                Key::ArrowDown if surface == Surface::Popover && !is_locked
                                    && !event.modifiers().intersects(Modifiers::SHIFT | Modifiers::CONTROL | Modifiers::META) => {
                                    event.prevent_default();
                                    if !*open.peek() {
                                        should_focus_picker.set(false);
                                        open.set(true);
                                    }
                                }
                                Key::Enter if !is_locked => {
                                    if surface == Surface::Sheet { event.prevent_default(); open.set(true); }
                                    else if draft.peek().is_some() { event.prevent_default(); commit.call(()); }
                                }
                                Key::Enter | Key::ArrowDown | Key::ArrowUp | Key::Character(_) if is_locked => event.prevent_default(),
                                _ => {}
                            }
                        }
                        if let Some(handler) = onkeydown { handler.call(event); }
                    },
                    ..attributes,
                }
                if let Some(ref text) = native_display {
                    span { class: "astryx-date-input__native-display", "aria-hidden": "true",
                        "data-placeholder": displayed.is_none().then_some("true"), "{text}" }
                }
                }
                if !is_native && !is_disabled && html_name.is_some() {
                    input { r#type: "hidden", name: html_name.as_deref(), form: html_form, value: displayed.unwrap_or_default() }
                }
                if is_busy { Spinner { size: SpinnerSize::Small, is_decorative: true } }
                if !is_native && !is_busy {
                    button { class: "astryx-date-input__picker", r#type: "button", tabindex: -1,
                        "aria-label": open_label, "aria-controls": picker_id.clone(), "aria-haspopup": "dialog",
                        "aria-expanded": is_open.to_string(), disabled: is_disabled,
                        onmousedown: move |event: MouseEvent| event.prevent_default(),
                        onclick: move |_| {
                            if !is_locked {
                                focus_input(input_node);
                                should_focus_picker.set(true);
                                open.set(!is_open);
                            }
                        },
                        svg { width: "16", height: "16", view_box: "0 0 16 16", "aria-hidden": "true",
                            rect { x: "2.5", y: "3.5", width: "11", height: "10", rx: "2", fill: "none", stroke: "currentColor" }
                            path { d: "M5 2v3m6-3v3M3 7h10", stroke: "currentColor" }
                        }
                    }
                }
                if let Some(severity) = severity {
                    Icon { class: "astryx-date-input__status-icon", size: IconSize::Small, icon: status_icon(severity) }
                }
                if should_show_clear {
                    InputClearButton { label: clear_label, onclick: move |_| {
                        reset.call(());
                        emit.call(None);
                        focus_input(input_node);
                    } }
                }
                if let Some(message) = disabled_message {
                    span { id: disabled_id, role: "tooltip", class: "astryx-date-input__disabled-tip", "{message}" }
                }
            }
            if surface == Surface::Popover {
                Popover { anchor_ref: id.clone(), content: calendar, label: "Choose a date", is_open: Some(is_open),
                    has_auto_focus: should_focus_picker(), has_close_button: false,
                    on_open_change: move |next: bool| {
                        open.set(next && !is_locked);
                        if !next { commit.call(()); }
                    } }
            } else if surface == Surface::Sheet {
                BottomSheet { label: "Choose a date", is_open, on_open_change: move |next: bool| {
                    open.set(next && !is_locked);
                    if !next { focus_input(input_node); }
                }, {calendar} }
            }
        }
    }
}

fn focus_input(node: Signal<Option<MountedEvent>>) {
    if let Some(input) = node.peek().clone() {
        spawn(async move {
            let _ = input.data().set_focus(true).await;
        });
    }
}

fn reject_date(
    date: &str,
    min: Option<&str>,
    max: Option<&str>,
    constraints: &[DateInputConstraint],
) -> Option<DateInputEntryErrorKind> {
    if !is_valid_date(date) {
        Some(DateInputEntryErrorKind::Nonexistent)
    } else if min.is_some_and(|min| date < min) || max.is_some_and(|max| date > max) {
        Some(DateInputEntryErrorKind::OutOfRange)
    } else if constraints
        .iter()
        .any(|constraint| !constraint.call(date.to_owned()))
    {
        Some(DateInputEntryErrorKind::Unavailable)
    } else {
        None
    }
}

fn is_complete_error(kind: DateInputEntryErrorKind) -> bool {
    !matches!(
        kind,
        DateInputEntryErrorKind::Unreadable | DateInputEntryErrorKind::Incomplete
    )
}

fn error_message(kind: DateInputEntryErrorKind) -> String {
    match kind {
        DateInputEntryErrorKind::Unreadable => {
            use_message("@astryx.dateInput.unreadable", "Enter a readable date.")
        }
        DateInputEntryErrorKind::Incomplete => {
            use_message("@astryx.dateInput.incomplete", "Enter a complete date.")
        }
        DateInputEntryErrorKind::Nonexistent => {
            use_message("@astryx.dateInput.nonexistent", "Enter a date that exists.")
        }
        DateInputEntryErrorKind::OutOfRange => use_message(
            "@astryx.dateInput.outOfRange",
            "Enter a date within the allowed range.",
        ),
        DateInputEntryErrorKind::Unavailable => {
            use_message("@astryx.dateInput.unavailable", "This date is unavailable.")
        }
    }
}

pub(crate) fn is_valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes.iter().enumerate().any(|(index, &byte)| {
            if index == 4 || index == 7 {
                byte != b'-'
            } else {
                !byte.is_ascii_digit()
            }
        })
    {
        return false;
    }
    let Ok(year) = value[..4].parse::<u16>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u8>() else {
        return false;
    };
    let Ok(day) = value[8..].parse::<u8>() else {
        return false;
    };
    let month_end = match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year != 0 && (1..=month_end).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::{
        DateInputNativePicker, DateInputPresentation, Surface, is_valid_date, reject_date,
    };

    #[test]
    fn picker_policies_resolve_for_both_pointer_types() {
        for (policy, fine, coarse) in [
            (
                DateInputPresentation::Popover,
                Surface::Popover,
                Surface::Popover,
            ),
            (
                DateInputPresentation::BottomSheet,
                Surface::Sheet,
                Surface::Sheet,
            ),
            (
                DateInputPresentation::Native,
                Surface::Native,
                Surface::Native,
            ),
            (
                DateInputPresentation::AdaptiveBottomSheet,
                Surface::Popover,
                Surface::Sheet,
            ),
            (
                DateInputPresentation::AdaptiveNative,
                Surface::Popover,
                Surface::Native,
            ),
        ] {
            assert!(Surface::resolve(policy, false, false) == fine);
            assert!(Surface::resolve(policy, true, false) == coarse);
        }
        assert_eq!(
            DateInputPresentation::default(),
            DateInputPresentation::AdaptiveNative
        );
        assert_eq!(
            DateInputNativePicker::default(),
            DateInputNativePicker::Touch
        );
        for (legacy, expected) in [
            (
                DateInputNativePicker::Touch,
                DateInputPresentation::AdaptiveNative,
            ),
            (DateInputNativePicker::Always, DateInputPresentation::Native),
            (
                DateInputNativePicker::Never,
                DateInputPresentation::AdaptiveBottomSheet,
            ),
        ] {
            assert_eq!(DateInputPresentation::from(legacy), expected);
        }
    }

    #[test]
    fn predicates_substitute_native_surfaces_for_each_pointer() {
        for policy in [
            DateInputPresentation::Native,
            DateInputPresentation::AdaptiveNative,
        ] {
            assert!(Surface::resolve(policy, false, true) == Surface::Popover);
            assert!(Surface::resolve(policy, true, true) == Surface::Sheet);
        }
        assert!(Surface::resolve(DateInputPresentation::Popover, true, true) == Surface::Popover);
        assert!(
            Surface::resolve(DateInputPresentation::BottomSheet, false, true) == Surface::Sheet
        );
    }

    #[test]
    fn native_edits_must_respect_inclusive_date_bounds() {
        let min = Some("2024-01-01");
        let max = Some("2024-12-31");
        let is_selectable_date = |date, min, max| reject_date(date, min, max, &[]).is_none();

        for date in ["2024-01-01", "2024-02-29", "2024-12-31"] {
            assert!(is_selectable_date(date, min, max), "{date}");
        }
        assert!(!is_selectable_date("2023-12-31", min, None));
        assert!(!is_selectable_date("2025-01-01", None, max));
        assert!(is_selectable_date("2023-12-31", None, max));
        assert!(is_selectable_date("2025-01-01", min, None));
        assert!(is_selectable_date("2024-02-29", None, None));
        assert!(!is_selectable_date("2024-04-31", min, max));
    }

    #[test]
    fn accepts_only_real_four_digit_gregorian_dates() {
        for date in ["0001-01-01", "2000-02-29", "2024-02-29", "9999-12-31"] {
            assert!(is_valid_date(date), "{date}");
        }
        for date in [
            "0000-01-01",
            "1900-02-29",
            "2024-04-31",
            "2024-00-01",
            "2024-01-00",
            "2024-1-01",
            "2024-01-0é",
        ] {
            assert!(!is_valid_date(date), "{date}");
        }
    }
}
