use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    InternationalizationProvider, MessagesByLocale, Step, StepStatus, Stepper,
    StepperCollapsedVariant, StepperDensity, StepperHorizontalOptions, StepperIndicatorPosition,
    StepperOrientation,
};

#[test]
fn default_layout_is_a_named_ordered_list_with_controlled_progress() {
    let html = render_element(rsx! {
        Stepper { active_step: 1_usize,
            Step { step: 0_usize, label: "Cart" }
            Step { step: 1_usize, label: "Shipping" }
            Step { step: 2_usize, label: "Payment" }
        }
    });
    for attribute in [
        "aria-label=\"Progress\"",
        "data-orientation=\"horizontal\"",
        "data-density=\"balanced\"",
        "data-indicator-position=\"separated\"",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    assert!(html.contains("<ol "), "{html}");
    assert!(
        !html.contains("<nav") && !html.contains("<button"),
        "{html}"
    );
    assert!(!html.contains("data-animate"), "mid-flow mount: {html}");
    let steps: Vec<_> = html.split("<li ").skip(1).collect();
    assert_eq!(steps.len(), 3, "{html}");
    assert!(steps[0].contains("data-progress=\"completed\"") && steps[0].contains("Completed"));
    assert!(steps[1].contains("aria-current=\"step\"") && steps[1].contains("Shipping"));
    assert!(steps[2].contains("data-progress=\"upcoming\""));
    assert_eq!(html.matches("aria-current=\"step\"").count(), 1);

    let options = StepperHorizontalOptions::default();
    assert_eq!(options.minimum_step_width, 112.0);
    assert_eq!(
        options.collapsed_variant,
        StepperCollapsedVariant::WithLabelAndControls
    );
}

#[test]
fn list_label_uses_the_locale_unless_a_label_is_supplied() {
    let messages = MessagesByLocale::from([(
        "fr".into(),
        [("@astryx.stepper.label".into(), "Progression".into())].into(),
    )]);
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr-CA", messages,
            Stepper { active_step: 0_usize,
                Step { step: 0_usize, label: "Compte" }
            }
            Stepper { active_step: 0_usize, label: "Inscription",
                Step { step: 0_usize, label: "Compte" }
            }
        }
    });
    assert!(html.contains("aria-label=\"Progression\""), "{html}");
    assert!(html.contains("aria-label=\"Inscription\""), "{html}");
}

#[test]
fn on_track_status_does_not_change_fill_and_unavailable_steps_are_buttons() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Stepper { active_step: 1_usize, orientation: StepperOrientation::Vertical,
                density: StepperDensity::Compact, indicator_position: StepperIndicatorPosition::OnTrack,
                on_step_click: |_| {},
                Step { step: 0_usize, label: "Identity", status: StepStatus::Error }
                Step { step: 1_usize, label: "Address", status: StepStatus::Accent }
                Step { step: 2_usize, label: "Review", status: StepStatus::Success, is_disabled: true,
                    description: "Not ready" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for attribute in [
        "data-orientation=\"vertical\"",
        "data-density=\"compact\"",
        "data-indicator-position=\"on-track\"",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    let steps: Vec<_> = html.split("<li ").skip(1).collect();
    assert_eq!(steps.len(), 3, "{html}");
    assert!(steps[0].contains("data-filled") && steps[0].contains(">Error</span>"));
    assert!(!steps[1].contains("data-filled"));
    assert!(!steps[2].contains("data-filled") && steps[2].contains(">Completed</span>"));
    let button = steps[2]
        .split_once("<button ")
        .unwrap()
        .1
        .split('>')
        .next()
        .unwrap();
    assert!(button.contains("aria-disabled=\"true\""), "{button}");
    assert!(button.contains("aria-describedby="), "{button}");
    assert!(
        !button.contains(" disabled") && !button.contains("tabindex="),
        "{button}"
    );
}
