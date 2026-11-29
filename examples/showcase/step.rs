use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Icon, IconSize, Spinner, SpinnerShade, SpinnerSize, Step,
    StepIndicatorPreset, StepStatus, Stepper, StepperDensity, StepperOrientation, Text, TextInput,
    TextType,
};

#[component]
pub(super) fn StepExamples() -> Element {
    rsx! {
        section { id: "step-examples",
            StepShowcase {}
            StepContent {}
            StepIndicator {}
            StepStates {}
        }
    }
}

#[component]
fn StepShowcase() -> Element {
    rsx! {
        h2 { "Step" }
        div { style: "width:100%;max-width:380px",
            Stepper { label: "Setup progress", active_step: 1_usize, orientation: StepperOrientation::Vertical,
                Step { step: 1_usize, label: "Connect a repository", is_optional: true,
                    description: "Astryx reads your build settings from the default branch",
                    end_content: rsx! { Text { text_type: TextType::SUPPORTING, "2 min" } },
                }
            }
        }
    }
}

#[component]
fn StepContent() -> Element {
    let mut active = use_signal(|| 0_usize);
    let mut street = use_signal(String::new);
    let mut city = use_signal(String::new);
    rsx! {
        h3 { "Step — Content Slot" }
        div { id: "step-billing-workflow", style: "width:100%;max-width:400px",
            Stepper { label: "Billing workflow", active_step: active(), orientation: StepperOrientation::Vertical,
                on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Billing address", description: "Used for invoices and tax calculation",
                    if active() == 0 {
                        div { style: "display:flex;flex-direction:column;gap:12px",
                            TextInput { label: "Street", placeholder: "1 Hacker Way", value: street(),
                                on_change: move |value| street.set(value), }
                            TextInput { label: "City", placeholder: "Menlo Park", value: city(),
                                on_change: move |value| city.set(value), }
                            div { Button { label: "Save address", variant: ButtonVariant::Primary, onclick: move |_| active.set(1) } }
                        }
                    }
                }
                Step { step: 1_usize, label: "Review address", density: StepperDensity::Spacious,
                    if active() == 1 {
                        Button { label: "Edit address", onclick: move |_| active.set(0) }
                    }
                }
            }
        }
        h4 { "Responsive content retention" }
        p { "Change the available width to hide or reveal the draft without resetting it." }
        div { id: "step-responsive-content", style: "width:100%;max-width:400px",
            Stepper { label: "Responsive draft", active_step: 0_usize, density: StepperDensity::Compact,
                Step { step: 0_usize, label: "Draft" , density: StepperDensity::Balanced, DraftContent {} }
                Step { step: 1_usize, label: "Review" }
            }
        }
    }
}

#[component]
fn DraftContent() -> Element {
    let mut draft = use_signal(String::new);
    rsx! {
        TextInput { label: "Draft name", value: draft(), on_change: move |value| draft.set(value) }
    }
}

#[component]
fn StepIndicator() -> Element {
    rsx! {
        h3 { "Step — Indicator" }
        div { id: "step-indicator-modes", style: "display:flex;flex-wrap:wrap;gap:24px",
            for (title, preset, custom_indicator, active_step) in [
                ("auto (default)", StepIndicatorPreset::Auto, None, 1_usize),
                ("number", StepIndicatorPreset::Number, None, 1),
                ("Custom node", StepIndicatorPreset::Auto, Some(rsx! { Icon { icon: "wrench", size: IconSize::Small } }), 1),
                ("none", StepIndicatorPreset::None, None, 1),
                ("Spinner (in progress)", StepIndicatorPreset::Auto, Some(rsx! {
                    Spinner { size: SpinnerSize::Small, shade: SpinnerShade::Inherit, is_decorative: true }
                }), 0),
            ] {
                div { key: "{title}", style: "width:190px;max-width:100%",
                    Text { text_type: TextType::LABEL, "{title}" }
                    Stepper { label: title, active_step, orientation: StepperOrientation::Vertical,
                        Step { step: 0_usize, label: "Verify email", indicator: preset, custom_indicator }
                    }
                }
            }
        }
    }
}

#[component]
fn StepStates() -> Element {
    rsx! {
        h3 { "Step — States" }
        div { id: "step-states", style: "display:flex;flex-wrap:wrap;gap:32px",
            for (title, label, step, active_step, status, is_disabled) in [
                ("Completed", "Verify email", 0_usize, 1_usize, None, false),
                ("Current", "Verify email", 0, 0, None, false),
                ("Upcoming", "Add a payment method", 1, 0, None, false),
                ("Disabled", "Add a payment method", 1, 0, None, true),
                ("Completed, with a status", "Verify email", 0, 1, Some(StepStatus::Warning), false),
            ] {
                div { key: "{title}", style: "width:220px;max-width:100%",
                    Text { text_type: TextType::LABEL, "{title}" }
                    Stepper { label: title, active_step, orientation: StepperOrientation::Vertical,
                        on_step_click: is_disabled.then(|| EventHandler::new(|_: usize| {})),
                        Step { step, label, status, is_disabled }
                    }
                }
            }
        }
    }
}
