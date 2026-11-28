use dioxus::core::current_scope_id;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, FocusOptions, HtmlElement};

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};
use crate::i18n::use_message;
use crate::icon::{Icon, IconSize};
use crate::utils::is_renderable::is_renderable;
use crate::{
    ElementSize, Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, SizeValue,
    Spinner, SpinnerSize, use_size,
};

/// Native single-line input types supported by TextInput.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TextInputType {
    #[default]
    Text,
    Password,
    Email,
    Search,
    Tel,
    Url,
}

impl TextInputType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Password => "password",
            Self::Email => "email",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Url => "url",
        }
    }
}

/// A controlled native single-line field with a visible or visually hidden label.
#[component]
pub fn TextInput(
    label: String,
    value: String,
    /// Receives the value entered by the user.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    #[props(default)] input_type: TextInputType,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] autocomplete: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    #[props(default)] start_icon: Option<Element>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    /// Shows progress for a caller-owned operation without preventing editing.
    #[props(default)]
    is_loading: bool,
    #[props(default)] has_spell_check: Option<bool>,
    #[props(default)] has_auto_focus: bool,
    /// Offers a clear action for nonempty, editable values.
    #[props(default)]
    has_clear: bool,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let generated_id = use_hook(|| format!("astryx-text-input-{}", current_scope_id().0));
    let id = id.unwrap_or(generated_id);
    let input_id = id.clone();
    let size = use_size(size).as_str();
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let severity = status.as_ref().map(|status| status.status_type);
    // Detached messages supply their own glyph through FieldStatus.
    let attached_status = severity.filter(|_| status_variant == FieldStatusPlacement::Attached);
    let status_id = status
        .as_ref()
        .filter(|status| status.message.as_ref().is_some_and(|text| !text.is_empty()))
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let descriptions = [description_id.as_deref(), status_id.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let is_effectively_required = !is_optional
        && (is_required
            || try_consume_context::<FormLayoutContext>().is_some_and(|context| {
                context().default_optionality == Some(FormOptionality::Required)
            }));
    let start_icon = start_icon.filter(is_renderable);
    let name = if is_disabled { None } else { html_name };
    let should_show_clear = has_clear && !value.is_empty() && !is_disabled && !is_read_only;
    let clear_label = should_show_clear.then(|| {
        use_message("@astryx.textInput.clearLabel", "Clear {label}").replace("{label}", &label)
    });
    let mut input_node = use_signal(|| None::<MountedEvent>);
    rsx! {
        Field { class: format!("astryx-text-input-field {class}"), style, width,
            label, input_id: id, description, description_id, label_tooltip, status, status_variant,
            is_label_hidden, is_required, is_optional, is_disabled,
            div { class: "astryx-text-input", "data-size": size, "data-status": severity.map(InputStatusType::as_str),
                "data-disabled": is_disabled.then_some("true"), "data-has-clear": has_clear.then_some("true"),
                if let Some(icon) = start_icon {
                    span { class: "astryx-text-input__icon", "aria-hidden": "true", {icon} }
                }
                input { class: "astryx-text-input-control", id: input_id, name, placeholder, autocomplete,
                    r#type: input_type.as_str(), readonly: is_disabled || is_read_only,
                    spellcheck: has_spell_check.map(|enabled| enabled.to_string()), autofocus: has_auto_focus,
                    "data-autofocus": has_auto_focus.then_some("true"),
                    "aria-busy": is_loading.then_some("true"),
                    "aria-required": is_effectively_required.then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "aria-describedby": (!descriptions.is_empty()).then_some(descriptions),
                    value,
                    onmounted: move |event| input_node.set(Some(event)),
                    onkeydown: move |event| { if is_disabled && event.key() == Key::Enter { event.prevent_default(); } },
                    oninput: move |event| {
                        if !is_disabled && !is_read_only && let Some(handler) = on_change { handler.call(event.value()); }
                    },
                }
                if is_loading {
                    span { class: "astryx-text-input__loading", Spinner { size: SpinnerSize::Small, is_decorative: true } }
                }
                if let Some(clear_label) = clear_label {
                    InputClearButton { label: clear_label,
                        onclick: move |_| {
                            let input = input_node.peek().clone();
                            if let Some(handler) = on_change { handler.call(String::new()); }
                            if let Some(input) = input { focus_after_clear(input); }
                        },
                    }
                }
                if let Some(severity) = attached_status {
                    Icon { icon: status_icon(severity), size: IconSize::Small,
                        class: "astryx-text-input__status-icon", color: "var(--_text-input-border)" }
                }
            }
        }
    }
}

fn focus_after_clear(input: MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = input
        .data()
        .downcast::<DomElement>()
        .and_then(|node| node.dyn_ref::<HtmlElement>())
    {
        // Stay inside the activation for WebKit. Button's touch band can click
        // with detail == 0, so don't infer keyboard activation from that value.
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
        return;
    }
    spawn(async move {
        let _ = input.data().set_focus(true).await;
    });
}
