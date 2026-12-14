use std::future::Future;
use std::pin::Pin;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::field_status::status_icon;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::popover::use_popover;
use crate::tooltip::use_tooltip::{TOOLTIP_CONTROLLER, tooltip_element};
use crate::utils::disabled_interaction::{cancel_disabled_click, cancel_disabled_key};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{
    ElementSize, Field, FieldStatusInput, FieldStatusPlacement, Icon, IconSize, InputStatusType,
    LayerPlacement, PopoverAlignment, SizeValue, Spinner, SpinnerSize, VisuallyHidden,
    get_extended_icon, layer::layer_inset_style,
};
use use_popover::use_popover_runtime;

/// Bindings for caller-rendered selector content.
#[derive(Clone, PartialEq)]
pub struct ComplexSelectorContent<T: Clone + PartialEq + 'static> {
    /// The controlled value, or the latest optimistic value while an action runs.
    pub value: T,
    /// Whether the popup is open.
    pub is_open: bool,
    /// Request a value change without dismissing the popup.
    pub on_change: EventHandler<T>,
    /// Dismiss the popup and restore focus from its content.
    pub close: EventHandler<()>,
}

/// Additional render state for the popup.
#[derive(Clone, PartialEq, Eq)]
pub struct ComplexSelectorRenderState {
    /// Whether the selector surface is open.
    pub is_open: bool,
    /// Whether explicit loading or a change action is pending.
    pub is_busy: bool,
    /// DOM ID of the focusable trigger.
    pub trigger_id: String,
    /// DOM ID of the dialog surface.
    pub content_id: String,
}

/// Async work started after the caller is notified of a commit.
pub type ComplexSelectorChangeAction<T> = Callback<T, Pin<Box<dyn Future<Output = ()>>>>;

/// Render callback taking the content bindings and current render state.
pub type ComplexSelectorRenderContent<T> =
    Callback<(ComplexSelectorContent<T>, ComplexSelectorRenderState), Element>;

/// Appearance of the built-in trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComplexSelectorVariant {
    /// Bordered field.
    #[default]
    Input,
    /// Neutral filled button.
    Secondary,
    /// Transparent button.
    Ghost,
}

impl ComplexSelectorVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
        }
    }
}

/// Artwork at the start of the built-in trigger.
#[derive(Clone, PartialEq)]
pub enum ComplexSelectorStartIcon {
    /// A semantic key registered with the global Icon registry.
    Name(String),
    /// Caller-provided, noninteractive artwork.
    Custom(Element),
}

/// Imperative access to the selector's internally owned visibility.
#[derive(Clone, Copy, PartialEq)]
pub struct ComplexSelectorHandle {
    state: Signal<bool>,
    request: EventHandler<bool>,
}

impl ComplexSelectorHandle {
    /// Request opening; ignored while disabled or after unmount.
    pub fn open(self) {
        if self.state.try_peek().is_ok() {
            self.request.call(true);
        }
    }

    /// Dismiss the popup; ignored after unmount.
    pub fn close(self) {
        if self.state.try_peek().is_ok() {
            self.request.call(false);
        }
    }

    /// Open a closed popup or dismiss an open popup.
    pub fn toggle(self) {
        if self.is_open() {
            self.close();
        } else {
            self.open();
        }
    }

    /// Read the current requested visibility, including between renders.
    pub fn is_open(self) -> bool {
        self.state.try_peek().is_ok_and(|open| *open)
    }
}

/// Bindings to place on the actual, focusable custom opener.
/// Spread `attributes()` and forward all three event bindings. Use a native
/// button (without native `disabled`), or supply equivalent activation and
/// keyboard semantics. Omit the custom control's own tooltip while disabled.
#[derive(Clone, PartialEq)]
pub struct ComplexSelectorTriggerProps {
    /// DOM ID used to anchor the popup and return focus.
    pub id: String,
    /// Accessible combobox name.
    pub label: String,
    /// DOM ID of the dialog this control opens.
    pub controls: String,
    /// Accessible description IDs.
    pub described_by: Option<String>,
    /// Whether the popup is open.
    pub is_open: bool,
    /// Whether the trigger is busy.
    pub is_busy: bool,
    /// Whether the trigger is disabled but still focusable.
    pub is_disabled: bool,
    /// Toggle the popup, then notify the caller.
    pub onclick: EventHandler<MouseEvent>,
    /// Handle ArrowDown before notifying the caller of uncanceled keys.
    pub onkeydown: EventHandler<KeyboardEvent>,
    /// Mounted-element binding for the disabled reason tooltip.
    pub onmounted: EventHandler<MountedEvent>,
}

impl ComplexSelectorTriggerProps {
    /// DOM attributes for the same element that receives the event bindings.
    pub fn attributes(&self) -> Vec<Attribute> {
        let mut attributes = [
            ("id", self.id.clone()),
            ("role", "combobox".into()),
            ("aria-label", self.label.clone()),
            ("aria-haspopup", "dialog".into()),
        ]
        .into_iter()
        .map(|(name, value)| Attribute::new(name, value, None, false))
        .collect::<Vec<_>>();
        if let Some(description) = self.described_by.as_deref() {
            attributes.push(Attribute::new("aria-describedby", description, None, false));
        }
        attributes.extend(self.state_attributes());
        attributes
    }

    fn state_attributes(&self) -> Vec<Attribute> {
        [
            (
                "aria-expanded",
                Some(if self.is_open { "true" } else { "false" }),
            ),
            ("aria-controls", Some(self.controls.as_str())),
            ("aria-busy", self.is_busy.then_some("true")),
            ("aria-disabled", self.is_disabled.then_some("true")),
            (
                "data-astryx-rendered-tooltip",
                self.is_disabled.then_some(""),
            ),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some(Attribute::new(name, value?, None, false)))
        .collect()
    }
}

fn use_trigger_bridge(
    id: &str,
    control_box: Option<&str>,
    tooltip: Option<&str>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    let mut mount_revision = use_signal(|| 0_u64);
    let mut controller = use_signal(|| None::<document::Eval>);
    let config = (
        id.to_owned(),
        control_box.map(str::to_owned),
        tooltip.map(str::to_owned),
        is_status,
    );
    use_effect(use_reactive(&config, move |config| {
        let revision = mount_revision();
        if let Some(previous) = controller.write().take() {
            let _ = previous.send(());
        }
        if revision != 0 && (config.1.is_some() || config.2.is_some()) {
            let eval = document::eval(&format!(
                "{INPUT_STREAM_CONTROLLER}\n{TOOLTIP_CONTROLLER}\n{}",
                include_str!("trigger.js"),
            ));
            let _ = eval.send(config);
            controller.set(Some(eval));
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    use_callback(move |_| mount_revision += 1)
}

#[component]
fn StatusTip(id: String, severity: InputStatusType, message: String) -> Element {
    let (key, fallback) = match severity {
        InputStatusType::Error => ("@astryx.input.statusButton.error", "Error"),
        InputStatusType::Warning => ("@astryx.input.statusButton.warning", "Warning"),
        InputStatusType::Success => ("@astryx.input.statusButton.success", "Success"),
    };
    let label = use_message(key, fallback);
    let mount = use_trigger_bridge(&id, None, Some(&message), true);
    rsx! {
        button { id: id.clone(), r#type: "button", class: "astryx-complex-selector__status-tip",
            "aria-label": label, "aria-describedby": "{id}-tooltip", "data-astryx-rendered-tooltip": "",
            onmounted: mount, onclick: move |event| event.stop_propagation(),
            Icon { icon: status_icon(severity), size: IconSize::Small }
        }
        {tooltip_element(&id, Some(&message))}
    }
}

fn empty_content<T: Clone + PartialEq + 'static>(_: ComplexSelectorContent<T>) -> Element {
    VNode::empty()
}

/// A labeled selector for a caller-defined value and accessible popup layout.
#[component]
pub fn ComplexSelector<T: Clone + PartialEq + 'static>(
    label: String,
    value: T,
    /// Caller-rendered content. Use `render_content` to also receive render state.
    #[props(default = Callback::new(empty_content::<T>))]
    content: Callback<ComplexSelectorContent<T>, Element>,
    on_change: EventHandler<T>,
    #[props(default)] trigger_label: Option<Element>,
    #[props(default = "Select...".to_owned())] placeholder: String,
    #[props(default)] description: Option<String>,
    /// Caller-owned validation feedback for the selection.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Inline status placement. Attached resolves to detached on button variants.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_disabled: bool,
    /// Show caller-owned progress without disabling selection.
    #[props(default)]
    is_loading: bool,
    #[props(default = LayerPlacement::Below)] placement: LayerPlacement,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default)] variant: ComplexSelectorVariant,
    #[props(default)] size: ElementSize,
    #[props(default)] alignment: PopoverAlignment,
    /// Display status on a separate info tip instead of inline feedback.
    #[props(default)]
    has_status_tooltip: bool,
    /// Optional work performed after notifying `on_change`.
    #[props(default)]
    change_action: Option<ComplexSelectorChangeAction<T>>,
    /// Receives the handle after mounting. State stays owned by the selector.
    #[props(default)]
    handle_ref: Option<EventHandler<ComplexSelectorHandle>>,
    /// Reason shown on hover or focus while the trigger is disabled.
    #[props(default)]
    disabled_message: Option<String>,
    /// Replaces the built-in field and button; the dialog still uses `label`.
    #[props(default)]
    render_trigger: Option<Callback<ComplexSelectorTriggerProps, Element>>,
    /// Renders popup content with the current bindings and full render state.
    #[props(default)]
    render_content: Option<ComplexSelectorRenderContent<T>>,
    #[props(default)] start_icon: Option<ComplexSelectorStartIcon>,
    /// Caller click handler. Before toggle for built-in, after for custom.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Caller keyboard handler, invoked after built-in key handling.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Additional classes and inline styles for the field container.
    #[props(default)]
    container_class: String,
    #[props(default)] container_style: String,
    /// Additional classes and inline styles for the control box.
    #[props(default)]
    control_class: String,
    #[props(default)] control_style: String,
    /// Additional classes and inline styles for the popup content.
    #[props(default)]
    content_class: String,
    #[props(default)] content_style: String,
) -> Element {
    let has_custom_trigger = render_trigger.is_some();
    let id = use_hook(|| format!("astryx-complex-selector-{}", current_scope_id().0));
    let trigger_id = format!("{id}-trigger");
    let is_effectively_required = use_resolved_required(false, false);
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty() && !has_custom_trigger)
        .map(|_| format!("{trigger_id}-desc"));
    let anchor_id = if has_custom_trigger {
        trigger_id.clone()
    } else {
        format!("{id}-control")
    };
    let mut open = use_signal(|| false);
    let request = use_callback(move |next| {
        if (is_disabled && next) || *open.peek() == next {
            return;
        }
        open.set(next);
        if let Some(notify) = on_open_change {
            notify.call(next);
        }
    });
    let handle = ComplexSelectorHandle {
        state: open,
        request,
    };
    let is_open = open() && !is_disabled;
    let (_, _, mount_popup) = use_popover_runtime(id.clone(), Some(is_open), Some(request), true);
    use_effect(use_reactive((&handle_ref,), move |(handle_ref,)| {
        if let Some(receive_handle) = handle_ref {
            receive_handle.call(handle);
        }
    }));
    use_effect(use_reactive((&is_disabled,), move |(disabled,)| {
        if disabled {
            handle.close();
        }
    }));
    let close = use_callback(move |()| handle.close());
    let mut pending = use_signal(|| None::<(T, usize)>);
    let change = use_callback(move |next: T| {
        if is_disabled {
            return;
        }
        on_change.call(next.clone());
        if let Some(action) = change_action {
            let count = pending.peek().as_ref().map_or(1, |(_, count)| count + 1);
            pending.set(Some((next.clone(), count)));
            let work = action.call(next);
            spawn(async move {
                work.await;
                let mut pending = pending.write();
                if let Some((_, count)) = pending.as_mut() {
                    *count -= 1;
                    if *count == 0 {
                        *pending = None;
                    }
                }
            });
        }
    });
    let optimistic = pending();
    let is_busy = is_loading || optimistic.is_some();
    let bindings = ComplexSelectorContent {
        value: optimistic.map_or(value, |(value, _)| value),
        is_open,
        on_change: change,
        close,
    };
    let panel = if let Some(render) = render_content {
        render.call((
            bindings,
            ComplexSelectorRenderState {
                is_open,
                is_busy,
                trigger_id: trigger_id.clone(),
                content_id: id.clone(),
            },
        ))
    } else {
        content.call(bindings)
    };
    let inset = layer_inset_style();
    let panel_style = format!(
        "position-anchor:--{id};{}",
        inset.as_deref().unwrap_or_default()
    );
    let popup = rsx! {
        div { id: id.clone(), class: "astryx-popover astryx-popover--component astryx-complex-selector__popup",
            role: "dialog", "aria-label": label.clone(), popover: "manual", tabindex: -1,
            "data-open": is_open.to_string(), "data-placement": placement.as_str(), "data-alignment": alignment.as_str(),
            "data-auto-width": "true", "data-layer-inset": inset.is_some().then_some("true"),
            "data-popover-anchor": anchor_id.clone(), "data-popover-trigger-mode": "explicit",
            "data-popover-autofocus": "true", "data-popover-light-dismiss": "true", "data-popover-escape-dismiss": "true",
            "data-popover-focus-return": trigger_id.clone(), "data-popover-restore-always": has_custom_trigger.then_some("true"),
            style: panel_style, onmounted: mount_popup,
            div { class: "astryx-complex-selector__content {content_class}", style: content_style, {panel} }
        }
    };
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let mount_trigger = use_trigger_bridge(
        &trigger_id,
        (!has_custom_trigger).then_some(anchor_id.as_str()),
        disabled_message.as_deref(),
        false,
    );
    let status_trigger_id = format!("{trigger_id}-status-button");
    let status_message = status
        .as_ref()
        .and_then(|status| status.message.as_deref())
        .filter(|text| !text.is_empty());
    let supplied_status_id = status.as_ref().and_then(|status| status.message_id.clone());
    let status_id = (!has_custom_trigger && status_message.is_some()).then(|| {
        supplied_status_id.clone().unwrap_or_else(|| {
            if has_status_tooltip {
                format!("{status_trigger_id}-tooltip")
            } else {
                format!("{trigger_id}-status")
            }
        })
    });
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{trigger_id}-tooltip"));
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let trigger = ComplexSelectorTriggerProps {
        id: trigger_id.clone(),
        label: label.clone(),
        controls: id,
        described_by: (!described_by.is_empty()).then_some(described_by),
        is_open,
        is_busy,
        is_disabled,
        onclick: use_callback(move |event: MouseEvent| {
            if is_disabled {
                cancel_disabled_click(&event);
                return;
            }
            if !has_custom_trigger && let Some(notify) = onclick {
                notify.call(event.clone());
            }
            if event.default_action_enabled() {
                handle.toggle();
                if has_custom_trigger && let Some(notify) = onclick {
                    notify.call(event);
                }
            }
        }),
        onkeydown: use_callback(move |event: KeyboardEvent| {
            if is_disabled {
                cancel_disabled_key(&event);
                return;
            }
            if !handle.is_open() && !event.is_composing() && event.key() == Key::ArrowDown {
                event.prevent_default();
                handle.open();
            }
            if (!has_custom_trigger || event.default_action_enabled())
                && let Some(notify) = onkeydown
            {
                notify.call(event);
            }
        }),
        onmounted: mount_trigger,
    };
    let disabled_tip = tooltip_element(&trigger_id, disabled_message.as_deref());
    if let Some(render_trigger) = render_trigger {
        return rsx! { {render_trigger.call(trigger)} {popup} {disabled_tip} };
    }
    let severity = status.as_ref().map(|status| status.status_type);
    let status_variant = if variant == ComplexSelectorVariant::Input && !has_status_tooltip {
        status_variant
    } else {
        FieldStatusPlacement::Detached
    };
    let status_tip = severity.zip(status_message).filter(|_| has_status_tooltip);
    let status_tip = status_tip.map(|(severity, message)| (severity, message.to_owned()));
    let indicator_status = severity.filter(|_| status_variant == FieldStatusPlacement::Attached);
    let status = if has_status_tooltip { None } else { status };
    let container_class = format!("astryx-complex-selector__field {container_class}");
    let is_placeholder = trigger_label.is_none();
    let trigger_content = trigger_label.unwrap_or_else(|| rsx! { "{placeholder}" });
    let start_icon = start_icon.map(|icon| match icon {
        ComplexSelectorStartIcon::Name(name) => get_extended_icon(&name, VNode::empty()),
        ComplexSelectorStartIcon::Custom(icon) => icon,
    });
    let attributes = trigger.state_attributes();
    let described_by = trigger.described_by.unwrap_or_default();
    let control = rsx! {
        div { id: anchor_id, class: "astryx-complex-selector__control {control_class}", style: control_style,
            "data-variant": variant.as_str(), "data-size": size.as_str(), "data-status": severity.map(InputStatusType::as_str),
            "data-disabled": is_disabled.then_some("true"), "data-expanded": is_open.then_some("true"),
            button { id: trigger_id.clone(), class: "astryx-complex-selector__trigger", r#type: "button", role: "combobox",
                "aria-label": label.clone(), "aria-describedby": (!described_by.is_empty()).then_some(described_by), "aria-haspopup": "dialog",
                "aria-required": is_effectively_required.then_some("true"),
                "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                onclick: trigger.onclick, onkeydown: trigger.onkeydown, onmounted: trigger.onmounted, ..attributes,
                if let Some(icon) = start_icon { Icon { icon, size: IconSize::Small } }
                span { class: "astryx-complex-selector__text", "data-placeholder": is_placeholder.then_some("true"), {trigger_content} }
                if is_busy { Spinner { size: SpinnerSize::Small, is_decorative: true } }
                if status_tip.is_none() {
                    span { class: "astryx-complex-selector__indicator", "aria-hidden": "true",
                        "data-status": indicator_status.map(InputStatusType::as_str),
                        match indicator_status {
                            Some(severity) => rsx! { Icon { icon: status_icon(severity), size: IconSize::Small } },
                            None => rsx! { svg { width: "16", height: "16", view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                                path { d: "m4 6 4 4 4-4", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                            } },
                        }
                    }
                }
            }
            if let Some((severity, message)) = status_tip {
                if let Some(id) = supplied_status_id {
                    VisuallyHidden { id, "{message}" }
                }
                StatusTip { id: status_trigger_id, severity, message }
            }
        }
    };
    rsx! {
        Field { label, input_id: trigger_id, description, description_id, width,
            is_label_hidden, is_disabled, status, status_variant, class: container_class, style: container_style,
            {control}
            {popup}
            {disabled_tip}
        }
    }
}
