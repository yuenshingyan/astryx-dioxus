use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatus, FieldStatusVariant, InputStatusType, SpacingStep, VStack, use_announce,
};

#[component]
pub(super) fn FieldStatusExamples() -> Element {
    rsx! {
        section { id: "field-status-examples", "data-astryx-theme": "neutral",
            FieldStatusBasic {}
            FieldStatusShowcase {}
            FieldStatusValidationForm {}
        }
    }
}

#[component]
fn FieldStatusBasic() -> Element {
    rsx! {
        h2 { "FieldStatus — Basic" }
        p { "Use detached feedback below a checkbox, switch, or custom control when overlap would be awkward." }
        VStack { gap: SpacingStep::Four,
            FieldStatus { r#type: InputStatusType::Error, variant: FieldStatusVariant::DETACHED, message: "This field is required" }
            FieldStatus { r#type: InputStatusType::Success, variant: FieldStatusVariant::DETACHED, message: "Your changes have been saved" }
        }
    }
}

#[derive(Clone, Copy)]
enum StatusExample {
    Hidden,
    Warning,
    Error,
    ChangedError,
    Empty,
    Success,
}

impl StatusExample {
    fn next(self) -> Self {
        match self {
            Self::Hidden => Self::Warning,
            Self::Warning => Self::Error,
            Self::Error => Self::ChangedError,
            Self::ChangedError => Self::Empty,
            Self::Empty => Self::Success,
            Self::Success => Self::Hidden,
        }
    }

    fn feedback(self) -> Option<(InputStatusType, &'static str)> {
        Some(match self {
            Self::Hidden => return None,
            Self::Warning => (InputStatusType::Warning, "Review your postal code"),
            Self::Error => (InputStatusType::Error, "Review your postal code"),
            Self::ChangedError => (InputStatusType::Error, "Enter a valid postal code"),
            Self::Empty => (InputStatusType::Success, ""),
            Self::Success => (InputStatusType::Success, "Postal code verified"),
        })
    }
}

#[component]
fn FieldStatusShowcase() -> Element {
    let mut phase = use_signal(|| StatusExample::Hidden);
    let feedback = phase().feedback();
    rsx! {
        h2 { "FieldStatus" }
        VStack { gap: SpacingStep::Four,
            FieldStatus { r#type: InputStatusType::Error, variant: FieldStatusVariant::DETACHED, message: "This field is required" }
            FieldStatus { r#type: InputStatusType::Warning, variant: FieldStatusVariant::DETACHED, message: "This username is already taken by another team" }
            FieldStatus { r#type: InputStatusType::Success, variant: FieldStatusVariant::DETACHED, message: "Your changes have been saved" }
        }
        h3 { "Attached to a control" }
        button { id: "field-status-change", onclick: move |_| phase.set(phase().next()), "Change validation status" }
        div { style: "width:200px",
            label { r#for: "field-status-input", "Postal code" }
            input { id: "field-status-input", "aria-describedby": feedback.filter(|(_, message)| !message.is_empty()).map(|_| "field-status-current"),
                "aria-invalid": feedback.is_some_and(|(status, _)| status == InputStatusType::Error).then_some("true"), style: "position:relative;display:block;width:100%;box-sizing:border-box" }
            if let Some((status, message)) = feedback {
                FieldStatus { id: "field-status-current", r#type: status, message }
            }
        }
    }
}

#[component]
fn FieldStatusValidationForm() -> Element {
    let mut errors = use_signal(|| [None, None]);
    let mut inputs = use_signal(|| [None::<MountedEvent>, None]);
    let announce = use_announce("field-status-validation-form");
    let [name_error, city_error] = errors();

    rsx! {
        h3 { id: "field-status-validation-title", "Repeated form validation" }
        form { id: "field-status-validation-form", "aria-labelledby": "field-status-validation-title",
            novalidate: true,
            onsubmit: move |event| {
                event.prevent_default();
                let next_errors = [("name", "Enter your name"), ("city", "Enter your city")]
                    .map(|(name, message)| {
                        let has_value = matches!(event.get_first(name), Some(FormValue::Text(value)) if !value.trim().is_empty());
                        (!has_value).then_some(message)
                    });
                if next_errors != *errors.peek() {
                    // First and changed errors speak for themselves.
                    errors.set(next_errors);
                    return;
                }
                let Some((index, first)) = next_errors.iter().copied().enumerate()
                    .find_map(|(index, error)| error.map(|text| (index, text))) else { return };
                let count = next_errors.iter().flatten().count();
                let label = if count == 1 { "error" } else { "errors" };
                announce.call(format!("{count} {label}. {first}"));
                if let Some(input) = inputs.peek()[index].clone() {
                    spawn(async move { let _ = input.data().set_focus(true).await; });
                }
            },
            VStack { gap: SpacingStep::Four,
                ValidationInput { id: "field-status-validation-name", name: "name", label: "Name", error: name_error,
                    onmounted: move |event| inputs.write()[0] = Some(event) }
                ValidationInput { id: "field-status-validation-city", name: "city", label: "City", error: city_error,
                    onmounted: move |event| inputs.write()[1] = Some(event) }
                button { id: "field-status-validation-submit", r#type: "submit", "Validate details" }
            }
        }
    }
}

#[component]
fn ValidationInput(
    id: &'static str,
    name: &'static str,
    label: &'static str,
    #[props(!optional)] error: Option<&'static str>,
    onmounted: EventHandler<MountedEvent>,
) -> Element {
    let error_id = format!("{id}-error");
    let described_by = error.map(|_| error_id.clone());
    rsx! {
        div {
            label { r#for: id, "{label}" }
            input { id, name, required: true, onmounted,
                "aria-describedby": described_by,
                "aria-invalid": error.map(|_| "true") }
            if let Some(message) = error {
                FieldStatus { id: error_id, r#type: InputStatusType::Error, variant: FieldStatusVariant::DETACHED, message }
            }
        }
    }
}
