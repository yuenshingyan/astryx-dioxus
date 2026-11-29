use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlInputElement};

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::FormLayoutContext;
use crate::hooks::use_announce::use_announce;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::{use_locale, use_message};
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::{
    ElementSize, EntryErrorBehavior, Field, FieldStatusInput, FieldStatusPlacement, Icon, IconSize,
    InputStatusType, SizeValue, Spinner, SpinnerSize, VisuallyHidden, use_size,
};

use super::locale::LocaleClock;
use super::typed_time::{Time, TimeInputEntryError, TimeInputHourFormat, read_draft};

/// Selects the time entry surface. `Popover` uses the same typed field as `TextInput`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeInputPresentation {
    TextInput,
    Popover,
    Native,
    #[default]
    AdaptiveNative,
}

/// Compatibility selector. Prefer `TimeInputPresentation` for new fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeInputNativePicker {
    #[default]
    Touch,
    Always,
    Never,
}

/// Runs after `on_change` with the same value, including `None` on clearing.
pub type TimeInputChangeAction = Callback<Option<String>, Pin<Box<dyn Future<Output = ()>>>>;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum NativeRejection {
    #[default]
    None,
    Held(Time),
    Shown(Time),
}

impl NativeRejection {
    fn time(self) -> Option<Time> {
        match self {
            Self::None => None,
            Self::Held(time) | Self::Shown(time) => Some(time),
        }
    }

    fn is_shown(self, policy: EntryErrorBehavior) -> bool {
        matches!(self, Self::Shown(_))
            || (policy == EntryErrorBehavior::Complete && matches!(self, Self::Held(_)))
    }
}

/// Controlled local time field. Values and bounds use `HH:MM` or `HH:MM:SS`.
#[component]
pub fn TimeInput(
    label: String,
    #[props(default)] value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<Option<String>>>,
    #[props(default)] min: Option<String>,
    #[props(default)] max: Option<String>,
    #[props(default)] has_seconds: bool,
    #[props(default)] description: Option<String>,
    /// Caller-owned feedback.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Placement of the inline validation message.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    /// Reveal the validation message in a tooltip instead of rendering it inline.
    /// Overrides `status_variant` without changing the shared Field placement API.
    #[props(default)]
    has_status_tooltip: bool,
    #[props(default)] html_name: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    /// Show progress for caller-owned work.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] has_clear: bool,
    /// Accessible clear button name. Defaults to `Clear {label}`.
    #[props(default)]
    clear_label: Option<String>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] id: Option<String>,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] presentation: Option<TimeInputPresentation>,
    /// Deprecated picker selector; ignored when `presentation` is set.
    #[props(default)]
    native_picker: Option<TimeInputNativePicker>,
    #[props(default)] hour_format: Option<TimeInputHourFormat>,
    /// Whole minutes per typed arrow step. Fractional values do not step.
    #[props(default = 1.0)]
    increment: f64,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] entry_error_behavior: Option<EntryErrorBehavior>,
    #[props(default)] on_entry_error_change: Option<EventHandler<Option<TimeInputEntryError>>>,
    #[props(default)] change_action: Option<TimeInputChangeAction>,
    /// Receives the semantic control for the current presentation.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(default)] onchange: Option<EventHandler<FormEvent>>,
    #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = input, extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let owner = use_hook(|| format!("astryx-time-input-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| owner.clone());
    let group = try_consume_context::<InputGroupInternalContext>();
    let is_disabled = is_disabled || group.is_some_and(|context| (context.0)().is_disabled);
    let is_grouped = group.is_some();
    let is_effectively_required = use_resolved_required(is_required, is_optional);
    let policy = entry_error_behavior
        .or_else(|| {
            try_consume_context::<FormLayoutContext>()
                .and_then(|context| context().default_entry_error_behavior)
        })
        .unwrap_or(EntryErrorBehavior::Complete);
    let size = use_size(size).as_str();

    let mut coarse = use_signal(|| false);
    let mut media = use_signal(|| None::<document::Eval>);
    let mut now = use_signal(|| Time(0));
    let mut mounted = use_signal(|| None::<MountedEvent>);
    let mut is_focused = use_signal(|| false);
    let locale = use_locale();
    let clock = LocaleClock::new(locale.clone(), mounted.read().is_some());
    let is_twelve_hour = clock.is_twelve_hour(hour_format);
    let presentation = presentation.unwrap_or_else(|| match native_picker.unwrap_or_default() {
        TimeInputNativePicker::Touch => TimeInputPresentation::AdaptiveNative,
        TimeInputNativePicker::Always => TimeInputPresentation::Native,
        TimeInputNativePicker::Never => TimeInputPresentation::TextInput,
    });
    let is_native = presentation == TimeInputPresentation::Native
        || (presentation == TimeInputPresentation::AdaptiveNative
            && coarse()
            && !has_seconds
            && increment == 1.0);
    let mut optimistic = use_signal(|| None::<Option<String>>);
    let is_busy = is_loading || optimistic().is_some();
    let shown_value = optimistic().unwrap_or_else(|| value.clone());
    let mut draft = use_signal(|| None::<String>);
    let mut last_emitted = use_signal(|| None::<Option<String>>);
    let mut is_draft_committed = use_signal(|| false);
    let mut rejection = use_signal(|| None::<TimeInputEntryError>);
    let mut native_rejection = use_signal(NativeRejection::default);
    let mut reported = use_signal(|| None::<TimeInputEntryError>);
    let mut previous = use_signal(|| (value.clone(), is_native));
    let report = use_callback(move |next: Option<TimeInputEntryError>| {
        if *reported.peek() != next {
            reported.set(next.clone());
            if let Some(handler) = on_entry_error_change {
                handler.call(next);
            }
        }
    });
    let clear_report = use_callback(move |()| {
        if reported.peek().is_some()
            && let Some(handler) = on_entry_error_change
        {
            handler.call(None);
        }
    });
    use_drop(move || {
        if let Some(eval) = *media.peek() {
            let _ = eval.send(());
        }
        clear_report.call(());
    });

    let min_time = min.as_deref().and_then(Time::iso);
    let max_time = max.as_deref().and_then(Time::iso);
    let read = use_callback({
        let clock = clock.clone();
        move |text: String| {
            read_draft(
                &text,
                &clock.normalize(&text),
                is_twelve_hour,
                has_seconds,
                min_time,
                max_time,
            )
        }
    });
    let reveal = use_callback(move |(text, is_commit): (String, bool)| {
        let reading = read.call(text);
        match reading.result {
            Ok(_) => rejection.set(None),
            Err(error)
                if is_commit || (policy == EntryErrorBehavior::Complete && reading.is_complete) =>
            {
                if rejection.peek().as_ref() != Some(&error) {
                    rejection.set(Some(error));
                }
            }
            Err(_) => {}
        }
    });
    let reset = use_callback(move |()| {
        draft.set(None);
        rejection.set(None);
        is_draft_committed.set(false);
        last_emitted.set(None);
    });
    let emit = use_callback({
        let shown_value = shown_value.clone();
        move |next: Option<String>| {
            if is_disabled
                || optimistic.peek().is_some()
                || next == shown_value
                || last_emitted.peek().as_ref() == Some(&next)
            {
                return;
            }
            last_emitted.set(Some(next.clone()));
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
    let change_native = use_callback(move |text: String| {
        if is_disabled {
            return;
        }
        match read_native(&text, has_seconds, min_time, max_time) {
            Ok(next) => {
                native_rejection.set(NativeRejection::None);
                emit.call(next);
            }
            Err(NativeReadError::OutOfRange(time)) => {
                let was_shown = native_rejection.peek().is_shown(policy);
                let next = if policy == EntryErrorBehavior::Complete || was_shown {
                    NativeRejection::Shown(time)
                } else {
                    NativeRejection::Held(time)
                };
                if *native_rejection.peek() != next {
                    native_rejection.set(next);
                    last_emitted.set(None);
                }
            }
            Err(NativeReadError::Unreadable) => {}
        }
    });
    let commit_native = use_callback(move |()| {
        let pending = *native_rejection.peek();
        if !is_disabled && let NativeRejection::Held(time) = pending {
            native_rejection.set(NativeRejection::Shown(time));
        }
    });
    let edit = use_callback(move |text: String| {
        if is_disabled || optimistic.peek().is_some() {
            return;
        }
        draft.set(Some(text.clone()));
        is_draft_committed.set(false);
        reveal.call((text.clone(), false));
        match read.call(text).result {
            Ok(next) => emit.call(next),
            Err(_) => last_emitted.set(None),
        }
    });
    let commit = use_callback(move |is_blur: bool| {
        if is_disabled {
            return;
        }
        let Some(text) = draft.peek().clone() else {
            return;
        };
        match read.call(text.clone()).result {
            Ok(next) => {
                emit.call(next);
                if is_blur {
                    reset.call(());
                }
            }
            Err(_) => {
                is_draft_committed.set(true);
                reveal.call((text, true));
            }
        }
    });
    use_effect(use_reactive(
        &(
            value.clone(),
            is_native,
            is_disabled,
            min_time,
            max_time,
            has_seconds,
            is_twelve_hour,
            policy,
            locale,
        ),
        move |(value, is_native, is_disabled, min, max, has_seconds, _, _, _)| {
            let (previous_value, was_native) = previous.peek().clone();
            if was_native != is_native || is_disabled || previous_value != value {
                previous.set((value.clone(), is_native));
                native_rejection.set(NativeRejection::None);
                if was_native != is_native
                    || is_disabled
                    || last_emitted.peek().as_ref() != Some(&value)
                {
                    reset.call(());
                }
            }
            let rejected_time = native_rejection.peek().time();
            if is_native && rejected_time.is_some_and(|time| time.is_in_range(min, max)) {
                native_rejection.set(NativeRejection::None);
                // Relaxing a bound dismisses the error, but doesn't commit an old edit.
                let committed = value
                    .as_deref()
                    .and_then(Time::iso)
                    .map(|time| time.format(has_seconds))
                    .unwrap_or_default();
                restore_native(mounted, &committed);
            }
            if !is_native && let Some(text) = draft.peek().clone() {
                reveal.call((text, *is_draft_committed.peek()));
            }
        },
    ));

    let is_current_surface = previous.read().1 == is_native;
    let typed_error = (!is_native && is_current_surface && !is_disabled && !is_busy)
        .then(|| rejection())
        .flatten();
    let is_rejected = typed_error.is_some()
        || (is_native && is_current_surface && !is_disabled && native_rejection().is_shown(policy));
    use_effect(use_reactive(&typed_error, move |next| report.call(next)));

    let has_caller_error = status.as_ref().is_some_and(|feedback| {
        feedback.status_type == InputStatusType::Error
            && feedback
                .message
                .as_ref()
                .is_some_and(|text| !text.is_empty())
    });
    let rejection_message = use_message("@astryx.timeInput.invalidTime", "Enter a valid time.");
    let status = if is_rejected && !has_caller_error {
        Some(FieldStatusInput {
            status_type: InputStatusType::Error,
            message: Some(rejection_message.clone()),
            message_id: None,
        })
    } else {
        status
    };
    let severity = status.as_ref().map(|feedback| feedback.status_type);
    let status_message = status
        .as_ref()
        .and_then(|feedback| feedback.message.as_ref())
        .filter(|text| !text.is_empty())
        .cloned();
    let status_id = status_message.as_ref().map(|_| {
        status
            .as_ref()
            .and_then(|feedback| feedback.message_id.clone())
            .unwrap_or_else(|| format!("{id}-status"))
    });
    let announce = use_announce(&id);
    let loading = use_message("@astryx.spinner.loading", "Loading");
    let extra_rejection = (is_rejected && has_caller_error).then_some(rejection_message);
    let separate_status = (is_grouped || has_status_tooltip)
        .then_some(status_message.clone())
        .flatten();
    use_effect(use_reactive(&extra_rejection, move |message| {
        if let Some(message) = message {
            announce.call(message);
        }
    }));
    use_effect(use_reactive(&separate_status, move |message| {
        if let Some(message) = message {
            announce.call(message);
        }
    }));
    use_effect(use_reactive(
        &(is_busy, loading),
        move |(is_busy, loading)| {
            if is_busy {
                announce.call(loading);
            }
        },
    ));

    if [&value, &min, &max]
        .into_iter()
        .flatten()
        .any(|text| Time::iso(text).is_none())
    {
        return VNode::empty();
    }
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-description"));
    let label_id = format!("{id}-label");
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{owner}-disabled"));
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
        attr_text(&attributes, "aria-describedby"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let labelled_by = attr_text(&attributes, "aria-labelledby")
        .map(|ids| format!("{label_id} {ids}"))
        .or_else(|| is_grouped.then(|| label_id.clone()));
    let html_name = html_name.or_else(|| attr_text(&attributes, "name").map(str::to_owned));
    let form = attr_text(&attributes, "form").map(str::to_owned);
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "id" | "type"
                    | "name"
                    | "form"
                    | "value"
                    | "defaultvalue"
                    | "step"
                    | "min"
                    | "max"
                    | "placeholder"
                    | "required"
                    | "disabled"
                    | "readonly"
                    | "aria-busy"
                    | "aria-disabled"
                    | "aria-required"
                    | "aria-invalid"
                    | "aria-describedby"
                    | "aria-labelledby"
                    | "data-status"
            )
        })
        .collect::<Vec<_>>();
    let should_show_clear = has_clear && shown_value.is_some() && !is_disabled;
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| {
            use_message("@astryx.timeInput.clearLabel", "Clear {label}").replace("{label}", &label)
        });
    let picker_label = use_message("@astryx.timeInput.openPicker", "Open {label} picker")
        .replace("{label}", &label);
    let placeholder = placeholder
        .unwrap_or_else(|| use_message("@astryx.timeInput.placeholder", "Select a time"));
    let shown_time = shown_value.as_deref().and_then(Time::iso);
    let display = shown_time.map(|time| clock.format(time, is_twelve_hour, has_seconds));
    let native_value = shown_time
        .map(|time| time.format(has_seconds))
        .unwrap_or_default();
    let restore_value = native_value.clone();
    let text = if is_native {
        native_value
    } else {
        draft()
            .filter(|_| !is_disabled && is_current_surface)
            .or_else(|| display.clone())
            .unwrap_or_default()
    };
    let hint = match (is_twelve_hour, has_seconds) {
        (true, true) => use_message("@astryx.timeInput.timeHint12hSeconds", "h:mm:ss AM/PM"),
        (true, false) => use_message("@astryx.dateTimeInput.timeHint12h", "h:mm AM/PM"),
        (false, true) => use_message("@astryx.timeInput.timeHint24hSeconds", "hh:mm:ss"),
        (false, false) => use_message("@astryx.dateTimeInput.timeHint24h", "hh:mm"),
    };
    let typed_placeholder = if !is_disabled && is_focused() && text.is_empty() {
        hint
    } else {
        placeholder.clone()
    };
    let overlay = display.unwrap_or(placeholder);
    let (native_name, typed_name) = if is_disabled {
        (None, None)
    } else if is_native {
        (html_name, None)
    } else {
        (None, html_name)
    };
    let clock_icon = rsx! { Icon { size: IconSize::Small, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 7v5l3 2" }
        }
    } } };
    let entry = rsx! {
        div { class: "astryx-time-input__entry", "data-size": size, "data-status": severity.map(InputStatusType::as_str),
            "data-disabled": is_disabled.then_some("true"), "data-has-clear": should_show_clear.then_some("true"), "data-loading": is_busy.then_some("true"),
            if is_grouped {
                VisuallyHidden { id: label_id.clone(), "{label}" }
                if let Some(description) = description.as_ref() { VisuallyHidden { id: description_id.clone(), "{description}" } }
                if !has_status_tooltip && let Some(message) = status_message.as_ref() { VisuallyHidden { id: status_id.clone(), "{message}" } }
            }
            if is_native {
                button { class: "astryx-time-input__picker", r#type: "button", tabindex: -1,
                    "aria-label": picker_label, "aria-disabled": is_disabled.then_some("true"),
                    onclick: move |_| { if !is_disabled { open_native(mounted); } },
                    {clock_icon}
                }
            } else { span { class: "astryx-time-input__clock", {clock_icon} } }
            span { class: "astryx-time-input__slot",
                input { class: "astryx-time-input__control", id: id.clone(), r#type: if is_native { "time" } else { "text" },
                    name: native_name, form, value: text,
                    min: if is_native { min } else { None }, max: if is_native { max } else { None },
                    step: is_native.then_some(if has_seconds { "1" } else { "60" }),
                    placeholder: (!is_native).then_some(typed_placeholder), required: is_required && !is_optional && !is_disabled,
                    readonly: is_disabled, "aria-disabled": is_disabled.then_some("true"),
                    "aria-required": is_effectively_required.then_some("true"), "aria-busy": is_busy.then_some("true"),
                    "aria-describedby": (!described_by.is_empty()).then_some(described_by), "aria-labelledby": labelled_by,
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "data-status": severity.map(InputStatusType::as_str),
                    onmounted: move |event: MountedEvent| {
                        mounted.set(Some(event.clone()));
                        if media.peek().is_none() {
                            let mut eval = document::eval(include_str!("pointer.js"));
                            media.set(Some(eval));
                            spawn(async move {
                                while let Ok(matches) = eval.recv::<bool>().await { coarse.set(matches); }
                            });
                        }
                        if let Some(handler) = onmounted { handler.call(event); }
                    },
                    oninput: move |event: FormEvent| {
                        if is_native { change_native.call(event.value()); } else { edit.call(event.value()); }
                        if let Some(handler) = oninput { handler.call(event); }
                    },
                    onchange: move |event: FormEvent| {
                        if is_native { change_native.call(event.value()); }
                        if let Some(handler) = onchange { handler.call(event); }
                    },
                    onfocus: move |event: FocusEvent| {
                        if !is_disabled {
                            is_focused.set(true);
                            if !is_native {
                                let eval = document::eval(include_str!("../date_time_input/local_time.js"));
                                spawn(async move {
                                    if let Ok(time) = eval.join::<String>().await && let Some(time) = Time::iso(&time) { now.set(time); }
                                });
                            }
                        }
                        if let Some(handler) = onfocus { handler.call(event); }
                    },
                    onblur: move |event: FocusEvent| {
                        is_focused.set(false);
                        if is_native {
                            commit_native.call(());
                            if native_rejection.peek().time().is_some() { restore_native(mounted, &restore_value); }
                            last_emitted.set(None);
                        } else { commit.call(true); }
                        if let Some(handler) = onblur { handler.call(event); }
                    },
                    onclick: move |event: MouseEvent| {
                        if is_disabled { event.prevent_default(); }
                        if let Some(handler) = onclick { handler.call(event); }
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if !event.is_composing() {
                            match event.key() {
                                Key::Enter if is_disabled => event.prevent_default(),
                                Key::Enter if is_native => commit_native.call(()),
                                Key::Enter => commit.call(false),
                                key @ (Key::ArrowUp | Key::ArrowDown) if !is_native && !is_disabled => {
                                    event.prevent_default();
                                    let current = shown_time.unwrap_or_else(|| *now.peek()).with_precision(has_seconds);
                                    let delta = if key == Key::ArrowUp { increment } else { -increment };
                                    if optimistic.peek().is_none() && let Some(time) = current.shift(delta).filter(|time| time.is_in_range(min_time, max_time)) {
                                        reset.call(());
                                        emit.call(Some(time.format(has_seconds)));
                                        announce.call(clock.format(time, is_twelve_hour, has_seconds));
                                    }
                                }
                                _ => {}
                            }
                        }
                        if let Some(handler) = onkeydown { handler.call(event); }
                    },
                    ..attributes,
                }
                if is_native { span { class: "astryx-time-input__overlay", "data-empty": shown_time.is_none().then_some("true"), "aria-hidden": "true", "{overlay}" } }
                if is_busy { Spinner { size: SpinnerSize::Small, is_decorative: true } }
            }
            if let Some(name) = typed_name {
                input { r#type: "hidden", name, form: form.clone(), value: shown_value.unwrap_or_default() }
            }
            if should_show_clear {
                InputClearButton { label: clear_label, onclick: move |_| {
                    if optimistic.peek().is_some() { return; }
                    reset.call(());
                    native_rejection.set(NativeRejection::None);
                    emit.call(None);
                    if !is_native { focus_input(mounted); }
                } }
            }
            if let Some(severity) = severity {
                if has_status_tooltip && let Some(message) = status_message {
                    StatusTooltip { severity, message, id: status_id }
                } else {
                    Icon { class: "astryx-time-input__status-icon", size: IconSize::Small, icon: status_icon(severity) }
                }
            }
            if let Some(message) = disabled_message {
                span { id: disabled_id, role: "tooltip", class: "astryx-time-input__disabled-tip", "{message}" }
            }
        }
    };
    if is_grouped {
        return entry;
    }
    rsx! {
        Field { class: "astryx-time-input", label, input_id: id, label_id,
            is_label_hidden, is_disabled, is_required, is_optional, label_tooltip,
            width, description, description_id,
            status: if has_status_tooltip { None } else { status },
            status_variant: if has_status_tooltip { FieldStatusPlacement::Detached } else { status_variant },
            {entry}
        }
    }
}

#[component]
fn StatusTooltip(severity: InputStatusType, message: String, id: Option<String>) -> Element {
    let mut is_pinned = use_signal(|| false);
    rsx! {
        span { class: "astryx-time-input__status-tip", "data-pinned": is_pinned().then_some("true"),
            button { class: "astryx-time-input__picker astryx-time-input__status-icon", r#type: "button",
                "aria-label": severity.as_str(), "aria-describedby": id.clone(),
                onclick: move |_| is_pinned.toggle(), onblur: move |_| is_pinned.set(false),
                onkeydown: move |event| { if event.key() == Key::Escape { is_pinned.set(false); } },
                Icon { size: IconSize::Small, icon: status_icon(severity) }
            }
            span { id, role: "tooltip", class: "astryx-time-input__tip-content", "{message}" }
        }
    }
}

fn attr_text<'a>(attributes: &'a [Attribute], name: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find_map(|attr| match (attr.name == name, &attr.value) {
            (true, AttributeValue::Text(text)) => Some(text.as_str()),
            _ => None,
        })
}

fn focus_input(mounted: Signal<Option<MountedEvent>>) {
    if let Some(event) = mounted.peek().clone() {
        spawn(async move {
            let _ = event.data().set_focus(true).await;
        });
    }
}

fn open_native(mounted: Signal<Option<MountedEvent>>) {
    #[cfg(target_arch = "wasm32")]
    if let Some(event) = mounted.peek().as_ref()
        && let Some(input) = event
            .data()
            .downcast::<DomElement>()
            .and_then(|element| element.dyn_ref::<HtmlInputElement>())
    {
        let _ = input.focus();
        let _ = input.show_picker();
        return;
    }
    focus_input(mounted);
}

fn restore_native(mounted: Signal<Option<MountedEvent>>, value: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(event) = mounted.peek().as_ref()
        && let Some(input) = event
            .data()
            .downcast::<DomElement>()
            .and_then(|element| element.dyn_ref::<HtmlInputElement>())
        && input.value() != value
    {
        input.set_value(value);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (mounted, value);
}

enum NativeReadError {
    Unreadable,
    OutOfRange(Time),
}

fn read_native(
    text: &str,
    has_seconds: bool,
    min: Option<Time>,
    max: Option<Time>,
) -> Result<Option<String>, NativeReadError> {
    if text.is_empty() {
        return Ok(None);
    }
    let time = Time::iso(text).ok_or(NativeReadError::Unreadable)?;
    if !time.is_in_range(min, max) {
        return Err(NativeReadError::OutOfRange(time));
    }
    if !has_seconds && text.len() != 5 {
        return Err(NativeReadError::Unreadable);
    }
    Ok(Some(time.format(has_seconds)))
}

pub(crate) fn is_valid_time(value: &str, has_seconds: bool) -> bool {
    (has_seconds || value.len() == 5) && Time::iso(value).is_some()
}

#[cfg(test)]
mod tests {
    use super::{Time, read_native};

    fn assert_changes(
        min: Option<&str>,
        max: Option<&str>,
        has_seconds: bool,
        cases: &[(&str, &[Option<&str>])],
    ) {
        for &(time, expected) in cases {
            let change = read_native(
                time,
                has_seconds,
                min.and_then(Time::iso),
                max.and_then(Time::iso),
            );
            let actual = change.iter().map(Option::as_deref).collect::<Vec<_>>();
            assert_eq!(actual, expected, "native edit {time:?}, {min:?}..={max:?}");
        }
    }

    #[test]
    fn native_changes_commit_only_within_inclusive_bounds() {
        assert_changes(
            Some("09:00"),
            Some("17:00"),
            false,
            &[
                ("08:59", &[]),
                ("09:00", &[Some("09:00")]),
                ("17:00", &[Some("17:00")]),
                ("17:01", &[]),
                ("", &[None]),
            ],
        );
    }

    #[test]
    fn native_changes_compare_mixed_precision_with_one_sided_bounds() {
        assert_changes(
            Some("09:00:30"),
            None,
            true,
            &[
                ("09:00", &[]),
                ("09:00:30", &[Some("09:00:30")]),
                ("09:01", &[Some("09:01:00")]),
            ],
        );
        assert_changes(
            None,
            Some("17:00"),
            true,
            &[("17:00:00", &[Some("17:00:00")]), ("17:00:01", &[])],
        );
    }

    #[test]
    fn native_changes_preserve_overnight_ranges() {
        assert_changes(
            Some("23:00"),
            Some("02:00"),
            false,
            &[
                ("22:59", &[]),
                ("23:00", &[Some("23:00")]),
                ("00:00", &[Some("00:00")]),
                ("02:00", &[Some("02:00")]),
                ("02:01", &[]),
            ],
        );
    }
}
