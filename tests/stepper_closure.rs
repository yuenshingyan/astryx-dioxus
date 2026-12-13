use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Step, StepIndicatorPreset, StepStatus, Stepper, StepperDensity, StepperIndicatorPosition,
    StepperOrientation,
};

#[test]
fn indicator_modes_resolve_each_phase_and_preserve_custom_glyphs() {
    for active_step in 0..=4_usize {
        for (indicator, has_custom) in [
            (StepIndicatorPreset::None, false),
            (StepIndicatorPreset::Auto, false),
            (StepIndicatorPreset::Number, false),
            (StepIndicatorPreset::Auto, true),
        ] {
            let html = render_element(rsx! {
                Stepper { active_step, orientation: StepperOrientation::Vertical,
                    for index in 0..4_usize {
                        Step { step: index, label: format!("Step {index}"), indicator,
                            custom_indicator: has_custom.then(|| rsx! { svg { "data-glyph": "caller" } }),
                        }
                    }
                }
            });
            let steps: Vec<_> = html.split("<li ").skip(1).collect();
            assert_eq!(steps.len(), 4);
            for (index, step) in steps.iter().enumerate() {
                if indicator == StepIndicatorPreset::None {
                    assert!(!step.contains("astryx-step__indicator"), "{html}");
                    continue;
                }
                let kind = if has_custom {
                    "custom"
                } else if indicator == StepIndicatorPreset::Number || index > active_step {
                    "number"
                } else if index == active_step {
                    "current"
                } else {
                    "completed"
                };
                assert!(
                    step.contains(&format!("data-indicator=\"{kind}\"")),
                    "{html}"
                );
                assert_eq!(step.contains("data-glyph=\"caller\""), has_custom, "{html}");
                if kind == "number" {
                    assert!(step.contains(&format!(">{}</span>", index + 1)), "{html}");
                }
            }
        }
    }
}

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
fn status_never_changes_connector_progress_or_animates_mid_flow_mount() {
    for indicator_position in [
        StepperIndicatorPosition::Separated,
        StepperIndicatorPosition::OnTrack,
    ] {
        for active_step in 0..=3_usize {
            for status in [
                None,
                Some(StepStatus::Accent),
                Some(StepStatus::Success),
                Some(StepStatus::Warning),
                Some(StepStatus::Error),
            ] {
                let html = render_element(rsx! {
                    Stepper { active_step, indicator_position,
                        Step { step: 0_usize, label: "Account", status }
                        Step { step: 1_usize, label: "Profile", status }
                        Step { step: 2_usize, label: "Review", status }
                    }
                });
                assert!(!html.contains("data-animate"), "mount must settle: {html}");
                let steps: Vec<_> = html.split("<li ").skip(1).collect();
                assert_eq!(steps.len(), 3);
                for (index, step) in steps.iter().enumerate() {
                    let connector = step
                        .split_once("class=\"astryx-step__connector\"")
                        .unwrap()
                        .1
                        .split('>')
                        .next()
                        .unwrap();
                    let is_filled = match indicator_position {
                        StepperIndicatorPosition::Separated => index <= active_step,
                        StepperIndicatorPosition::OnTrack => index < active_step,
                    };
                    assert_eq!(connector.contains("data-filled"), is_filled, "{html}");
                    assert!(step.contains("astryx-step__indicator"), "{html}");
                }
            }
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
