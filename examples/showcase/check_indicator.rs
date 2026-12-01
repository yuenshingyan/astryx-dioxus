use dioxus::prelude::*;

use astryx_dioxus::{
    CheckIndicator, CheckIndicatorState, HStack, IndicatorSize, SpacingStep, Spinner, SpinnerShade,
    SpinnerSize,
};

const RADIO_THEME_SOURCE: &str =
    "defineTheme({ name: 'brand', indicators: { check: RadioIndicator } });";

#[component]
pub(super) fn CheckIndicatorExamples() -> Element {
    let mut is_selected = use_signal(|| true);
    let mut is_pending = use_signal(|| false);
    let state = if is_selected() {
        CheckIndicatorState::Checked
    } else {
        CheckIndicatorState::Unchecked
    };
    rsx! {
        section { id: "check-indicator-examples", "data-astryx-theme": "neutral",
            h2 { "CheckIndicator" }
            p { "A decorative selection mark. The composing control owns selection and focus." }
            HStack { gap: SpacingStep::Two, "Checked" CheckIndicator { id: "check-mark", state: CheckIndicatorState::Checked, class: "example-check" } }
            HStack { gap: SpacingStep::Two, "Unchecked" CheckIndicator { id: "check-absent", state: CheckIndicatorState::Unchecked } }
            HStack { gap: SpacingStep::Two, "Disabled" CheckIndicator { id: "check-disabled", state: CheckIndicatorState::Checked, size: IndicatorSize::Small, is_disabled: true } }
            HStack { gap: SpacingStep::Two, "Unchecked with replacement"
                CheckIndicator { id: "check-slot", state: CheckIndicatorState::Unchecked,
                    replacement: rsx! { Spinner { size: SpinnerSize::Small, shade: SpinnerShade::Inherit, is_decorative: true } },
                }
            }
            h3 { "Source example: checked/unchecked at size sm" }
            HStack { gap: SpacingStep::Two,
                button {
                    id: "check-example-host",
                    r#type: "button",
                    "aria-pressed": is_selected().to_string(),
                    "aria-busy": is_pending().to_string(),
                    onclick: move |_| is_selected.toggle(),
                    "Select this option"
                    CheckIndicator {
                        id: "check-example-selection",
                        state,
                        size: IndicatorSize::Small,
                        replacement: is_pending().then(|| rsx! {
                            Spinner { size: SpinnerSize::Small, shade: SpinnerShade::Inherit, is_decorative: true }
                        }),
                    }
                }
                label {
                    input {
                        id: "check-example-pending",
                        r#type: "checkbox",
                        checked: is_pending(),
                        onchange: move |event| is_pending.set(event.checked()),
                    }
                    "Show pending indicator"
                }
            }
            h3 { "Restyle an indicator (the common path)" }
            p {
                a { href: "#ci-restyle", "See the scoped checkbox and radio target overrides." }
                " Restyling changes the existing chrome; CheckIndicator has no chrome target of its own."
            }
            h3 { "Replace an indicator with your own component" }
            p {
                a { href: "#ci-star", "See the token-styled BrandCheckbox." }
                " This example composes the replacement directly and gives pending content priority over the star."
            }
            h3 { "Use radio visuals for single selection" }
            p { "Upstream source example (the Rust Theme does not install indicator replacements):" }
            pre { code { {RADIO_THEME_SOURCE} } }
            p {
                "Hosts pass both states to the resolved visual, so a radio can draw "
                a { href: "#radio-unchecked", "an empty circle when unchecked" }
                " instead of leaving the slot blank."
            }
        }
    }
}
