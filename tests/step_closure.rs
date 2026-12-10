use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Step, StepIndicatorPreset, StepStatus, Stepper, StepperDensity};

#[test]
fn every_status_preserves_parent_derived_progress_and_connector_fill() {
    for (step, phase, is_filled) in [
        (0_usize, "completed", true),
        (1, "current", true),
        (2, "upcoming", false),
    ] {
        for (status, status_name) in [
            (None, None),
            (Some(StepStatus::Accent), Some("accent")),
            (Some(StepStatus::Success), Some("success")),
            (Some(StepStatus::Warning), Some("warning")),
            (Some(StepStatus::Error), Some("error")),
        ] {
            let html = render_element(rsx! {
                Stepper { active_step: 1_usize,
                    Step { step, label: "Stage", status }
                }
            });
            let (_, item) = html.split_once("<li ").unwrap();
            let (attributes, _) = item.split_once('>').unwrap();
            assert!(
                attributes.contains(&format!("data-progress=\"{phase}\"")),
                "{html}"
            );
            assert_eq!(
                attributes.contains("aria-current=\"step\""),
                step == 1,
                "{html}"
            );
            assert_eq!(item.contains("data-filled"), is_filled, "{html}");
            if let Some(name) = status_name {
                assert!(
                    attributes.contains(&format!("data-status=\"{name}\"")),
                    "{html}"
                );
            } else {
                assert!(!item.contains("data-status"), "{html}");
            }
        }
    }
}

#[test]
fn indicator_modes_cover_all_three_progress_phases() {
    for (step, auto_kind) in [(0_usize, "completed"), (1, "current"), (2, "number")] {
        for (preset, is_custom, expected_kind) in [
            (StepIndicatorPreset::Auto, false, Some(auto_kind)),
            (StepIndicatorPreset::Number, false, Some("number")),
            (StepIndicatorPreset::None, false, None),
            (StepIndicatorPreset::Auto, true, Some("custom")),
        ] {
            let custom_indicator = is_custom.then(|| rsx! { em { "Caller artwork" } });
            let html = render_element(rsx! {
                Stepper { active_step: 1_usize,
                    Step { step, label: "Stage", indicator: preset, custom_indicator }
                }
            });
            if let Some(kind) = expected_kind {
                let (_, marker) = html.split_once("class=\"astryx-step__indicator\"").unwrap();
                let (attributes, content) = marker.split_once('>').unwrap();
                assert!(attributes.contains("aria-hidden=\"true\""), "{html}");
                assert!(
                    attributes.contains(&format!("data-indicator=\"{kind}\"")),
                    "{html}"
                );
                match kind {
                    "number" => assert!(
                        content.starts_with(&format!("{}</span>", step + 1)),
                        "{html}"
                    ),
                    "current" => assert_eq!(content.matches("<circle ").count(), 2, "{html}"),
                    "completed" => assert!(content.contains("<path "), "{html}"),
                    "custom" => assert!(content.contains("<em>Caller artwork</em>"), "{html}"),
                    _ => unreachable!(),
                }
            } else {
                assert!(!html.contains("astryx-step__indicator"), "{html}");
            }
        }
    }
}

#[test]
fn omitted_step_props_keep_auto_enabled_nonoptional_and_inherit_each_parent_density() {
    for density in [
        StepperDensity::Compact,
        StepperDensity::Balanced,
        StepperDensity::Spacious,
    ] {
        let html = render_element(rsx! {
            Stepper { active_step: 0_usize, density,
                Step { step: 0_usize, label: "Default step" }
            }
        });
        let (_, item) = html.split_once("<li ").unwrap();
        assert!(!item.contains("data-density"), "{html}");
        assert!(!item.contains("data-disabled"), "{html}");
        assert!(!item.contains("aria-disabled"), "{html}");
        assert!(!item.contains("astryx-step__optional"), "{html}");
        assert!(!item.contains("Optional"), "{html}");
        assert!(item.contains("data-indicator=\"current\""), "{html}");
    }
}
