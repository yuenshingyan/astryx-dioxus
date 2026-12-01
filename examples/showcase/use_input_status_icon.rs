use dioxus::prelude::*;

use astryx_dioxus::{
    Card, ElementSize, Field, FieldStatusInput, FieldStatusPlacement, InputStatusType,
    InputStatusVariant, SegmentedControl, SegmentedControlItem, SizeValue, SpacingStep, Text,
    TextType, UseInputStatusIconOptions, VStack, use_input_status_icon,
};

const INPUT_ID: &str = "coupon-code-input";
const HINT_ID: &str = "coupon-code-hint";
const MESSAGE_ID: &str = "coupon-code-status";
const VALID_CODE: &str = "SAVE20";

#[component]
pub(super) fn UseInputStatusIconExamples() -> Element {
    let mut variant = use_signal(InputStatusVariant::default);
    let selected = match variant() {
        InputStatusVariant::Attached => "attached",
        InputStatusVariant::Detached => "detached",
        InputStatusVariant::Tooltip => "tooltip",
    };
    rsx! {
        section { id: "use-input-status-icon-examples",
            h2 { "useInputStatusIcon" }
            h3 { "useInputStatusIcon — Coupon Code Status" }
            Card { width: SizeValue::from(360), padding: SpacingStep::Four,
                VStack { gap: SpacingStep::Three,
                    SegmentedControl {
                        label: "Status variant", value: selected, size: ElementSize::Small,
                        on_change: move |next: String| {
                            let next = match next.as_str() {
                                "attached" => InputStatusVariant::Attached,
                                "detached" => InputStatusVariant::Detached,
                                "tooltip" => InputStatusVariant::Tooltip,
                                _ => return,
                            };
                            variant.set(next);
                        },
                        SegmentedControlItem { value: "attached", label: "Attached" }
                        SegmentedControlItem { value: "detached", label: "Detached" }
                        SegmentedControlItem { value: "tooltip", label: "Tooltip" }
                    }
                    CouponField { variant: variant() }
                    Text { id: HINT_ID, text_type: TextType::SUPPORTING, "Type {VALID_CODE} to see the success status." }
                }
            }
        }
    }
}

#[component]
fn CouponField(variant: InputStatusVariant) -> Element {
    let mut code = use_signal(|| "SAVE10".to_owned());
    let status = coupon_status(&code.read());
    let severity = status.as_ref().map(|status| status.status_type);
    let tone = severity.map(|severity| match severity {
        InputStatusType::Error => "error",
        InputStatusType::Warning => "warning",
        InputStatusType::Success => "success",
    });
    let affordance = use_input_status_icon(UseInputStatusIconOptions {
        status: status.as_ref(),
        status_variant: variant,
        ..Default::default()
    });
    let box_status = if variant == InputStatusVariant::Tooltip {
        None
    } else {
        status
    };
    let placement = if variant == InputStatusVariant::Attached {
        FieldStatusPlacement::Attached
    } else {
        FieldStatusPlacement::Detached
    };
    let description = [
        box_status.as_ref().map(|_| MESSAGE_ID),
        affordance.described_by.as_deref(),
        Some(HINT_ID),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    rsx! {
        Field { label: "Coupon code", input_id: INPUT_ID, is_label_hidden: true,
            status: box_status, status_variant: placement,
            div { class: "astryx-text-input", "data-size": "md", "data-status": tone,
                style: "padding-inline-end:var(--spacing-3)",
                input { id: INPUT_ID, r#type: "text", class: "astryx-text-input-control", placeholder: "Enter a coupon code",
                    value: code(), oninput: move |event| code.set(event.value()),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "aria-describedby": description,
                }
                {affordance.status_icon}
            }
        }
    }
}

fn coupon_status(code: &str) -> Option<FieldStatusInput> {
    if code.is_empty() {
        return None;
    }
    let (status_type, message) = if code.eq_ignore_ascii_case(VALID_CODE) {
        (InputStatusType::Success, "Code applied: 20% off.")
    } else {
        (InputStatusType::Error, "This code is not valid.")
    };
    Some(FieldStatusInput {
        status_type,
        message: Some(message.to_owned()),
        message_id: Some(MESSAGE_ID.to_owned()),
    })
}
