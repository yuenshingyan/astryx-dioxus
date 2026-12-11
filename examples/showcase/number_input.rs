use dioxus::prelude::*;

use astryx_dioxus::{
    EntryErrorBehavior, FieldStatusInput, FieldStatusPlacement, FormLayout, InputStatusType,
    InternationalizationProvider, NumberInput, SpacingStep, VStack,
};

#[component]
pub(super) fn NumberInputExamples() -> Element {
    let mut quantity = use_signal(|| Some(0.0));
    let mut bounded_quantity = use_signal(|| Some(0.0));
    let mut budget = use_signal(|| Some(-5.0));
    let mut headcount = use_signal(|| Some(150.0));
    let mut completion = use_signal(|| Some(25.0));
    let mut progress = use_signal(|| Some(75.0));
    let mut team_size = use_signal(|| Some(3.0));
    let mut discount = use_signal(|| Some(50.0));
    let mut precise = use_signal(|| Some(0.0));
    let mut precise_changes = use_signal(|| 0);
    let display =
        bounded_quantity().map_or_else(|| "Empty".to_owned(), |value: f64| value.to_string());
    rsx! {
        section { id: "number-input-examples",
            h2 { "NumberInput" }
            NumberInput { label: "Quantity", value: quantity(), placeholder: "Enter quantity",
                width: Some(300.into()), on_change: move |next| quantity.set(next),
            }
            div { id: "number-input-clearable",
                h3 { "NumberInput — Clearable" }
                NumberInput { label: "Progress", value: progress(), width: Some(300.into()),
                    units: "%", min: 0.0, max: 100.0, has_clear: true,
                    on_change: move |next| progress.set(next),
                }
            }
            div { id: "number-input-range",
                h3 { "NumberInput — Range Constrained" }
                NumberInput { label: "Team Size", value: team_size(), width: Some(300.into()),
                    placeholder: "1–50", min: 1.0, max: 50.0,
                    description: "Number of people on the team", on_change: move |next| team_size.set(next),
                }
            }
            div { id: "number-input-statuses",
                h3 { "NumberInput — Status Variants" }
                VStack { gap: SpacingStep::Four,
                    NumberInput { label: "Budget", value: budget(), width: Some(300.into()),
                        on_change: move |next| budget.set(next),
                        status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Must be a positive amount".into()), message_id: Some("budget-status".into()) },
                    }
                    NumberInput { label: "Headcount", value: headcount(), width: Some(300.into()),
                        on_change: move |next| headcount.set(next),
                        status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Exceeds typical team size".into()), message_id: None },
                    }
                    NumberInput { label: "Completion", units: "%", value: completion(), width: Some(300.into()),
                        on_change: move |next| completion.set(next),
                        status: FieldStatusInput { status_type: InputStatusType::Success, message: Some("On track".into()), message_id: None },
                    }
                }
            }
            div { id: "number-input-with-units",
                h3 { "NumberInput — With Units" }
                NumberInput { label: "Discount", value: discount(), width: Some(300.into()),
                    placeholder: "Enter discount", units: "%", min: 0.0, max: 100.0,
                    on_change: move |next| discount.set(next),
                }
            }
            div { id: "number-input-precision",
                h3 { "NumberInput — Fractional Steps" }
                NumberInput { label: "Weight", value: precise(), min: -0.25, max: 1.125,
                    step: 0.125, units: "kg", placeholder: "Enter weight", has_clear: true,
                    on_change: move |next| {
                        precise.set(next);
                        precise_changes += 1;
                    },
                }
                output { id: "number-input-precision-changes", "{precise_changes}" }
            }
            div { id: "number-input-entry-closure",
                h3 { "NumberInput — Entry Error Precedence" }
                NumberInput { label: "Error without message", value: 2.0,
                    status: FieldStatusInput { status_type: InputStatusType::Error, message: None, message_id: None },
                }
                NumberInput { label: "Error with empty message", value: 2.0,
                    status: FieldStatusInput { status_type: InputStatusType::Error, message: Some(String::new()), message_id: None },
                }
            }
            h3 { "NumberInput — Form Behavior" }
            InternationalizationProvider { locale: "de-DE",
                form { id: "number-input-form", onsubmit: move |event| event.prevent_default(),
                    FormLayout { default_entry_error_behavior: EntryErrorBehavior::BlurOrEnter,
                        NumberInput { label: "Bounded quantity", value: bounded_quantity(),
                            width: Some(300.into()), html_name: "quantity", has_clear: true, min: 0.0, max: 10.0,
                            description: "Enter a number from 0 to 10.", status_variant: FieldStatusPlacement::Detached,
                            on_change: move |value| bounded_quantity.set(value),
                        }
                        output { id: "number-input-value", "{display}" }
                        button { id: "number-input-replace-value", r#type: "button",
                            onclick: move |_| bounded_quantity.set(Some(7.0)),
                            "Replace committed quantity"
                        }
                        NumberInput { label: "Read-only quantity", value: 3.0, html_name: "fixed", is_read_only: true, has_clear: true }
                        NumberInput { label: "Unavailable quantity", value: 4.0, html_name: "unavailable", is_disabled: true, is_read_only: true, has_clear: true }
                        NumberInput { label: "Conflicting bounds", value: None, min: 10.0, max: 1.0 }
                    }
                }
            }
        }
    }
}
