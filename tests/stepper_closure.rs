use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Step, Stepper, StepperDensity, StepperIndicatorPosition, StepperOrientation};

#[test]
fn every_active_index_derives_preceding_completed_steps() {
    for active_step in 0..=3_usize {
        let html = render_element(rsx! {
            Stepper { active_step,
                Step { step: 0_usize, label: "Account" }
                Step { step: 1_usize, label: "Profile" }
                Step { step: 2_usize, label: "Review" }
            }
        });
        let steps: Vec<_> = html.split("<li ").skip(1).collect();
        assert_eq!(steps.len(), 3);
        for (index, step) in steps.iter().enumerate() {
            let phase = if index < active_step {
                "completed"
            } else if index == active_step {
                "current"
            } else {
                "upcoming"
            };
            assert!(
                step.contains(&format!("data-progress=\"{phase}\"")),
                "{html}"
            );
            assert_eq!(step.contains("aria-current=\"step\""), index == active_step);
        }
    }
}

#[test]
fn orientation_density_and_indicator_position_matrix_is_rendered() {
    for (orientation, direction) in [
        (StepperOrientation::Horizontal, "horizontal"),
        (StepperOrientation::Vertical, "vertical"),
    ] {
        for (density, spacing) in [
            (StepperDensity::Compact, "compact"),
            (StepperDensity::Balanced, "balanced"),
            (StepperDensity::Spacious, "spacious"),
        ] {
            for (indicator_position, placement) in [
                (StepperIndicatorPosition::Separated, "separated"),
                (StepperIndicatorPosition::OnTrack, "on-track"),
            ] {
                let html = render_element(rsx! {
                    Stepper { active_step: 0_usize, orientation, density, indicator_position,
                        Step { step: 0_usize, label: "Account" }
                    }
                });
                for attribute in [
                    format!("data-orientation=\"{direction}\""),
                    format!("data-density=\"{spacing}\""),
                    format!("data-indicator-position=\"{placement}\""),
                ] {
                    assert!(html.contains(&attribute), "{html}");
                }
            }
        }
    }
}
