use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Step, StepIndicatorPreset, StepStatus, Stepper, StepperDensity, StepperOrientation,
};

#[test]
fn optional_slots_preserve_full_label_and_keep_child_controls_outside_summary() {
    for has_slots in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |has_slots: bool| {
                let description = has_slots.then(|| "Description beneath the label".to_owned());
                let end_content = has_slots.then(|| rsx! { span { "2 min" } });
                rsx! {
                    Stepper { active_step: 0_usize, orientation: StepperOrientation::Vertical,
                        on_step_click: |_| {},
                        Step { step: 0_usize, label: "A complete label that must not be shortened in the DOM",
                            description, end_content, is_optional: has_slots,
                            input { "aria-label": "Child field" }
                            button { r#type: "button", "Child action" }
                        }
                    }
                }
            },
            has_slots,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let (_, summary) = html.split_once("<button").unwrap();
        let (summary, after_summary) = summary.split_once("</button>").unwrap();
        assert!(summary.contains("A complete label that must not be shortened in the DOM"));
        assert!(!summary.contains("aria-label="), "{html}");
        assert!(!summary.contains("Child field"), "{html}");
        assert!(!summary.contains("Child action"), "{html}");
        assert_eq!(summary.contains("Optional"), has_slots, "{html}");
        assert_eq!(
            html.contains("astryx-step__description"),
            has_slots,
            "{html}"
        );
        assert_eq!(html.contains("2 min"), has_slots, "{html}");
        if has_slots {
            let trailing = after_summary.find("2 min").unwrap();
            let description = after_summary.find("Description beneath the label").unwrap();
            let content = after_summary.find("astryx-step__content").unwrap();
            assert!(trailing < description && description < content, "{html}");
            assert!(summary.contains("aria-describedby="), "{html}");
        } else {
            assert!(!summary.contains("aria-describedby="), "{html}");
        }
        assert!(
            after_summary.contains("aria-label=\"Child field\""),
            "{html}"
        );
        assert!(after_summary.contains(">Child action</button>"), "{html}");
    }
}

#[test]
fn vertical_workflow_renders_only_caller_gated_active_fields_and_actions() {
    for active_step in [0_usize, 1] {
        let mut dom = VirtualDom::new_with_props(
            |active_step: usize| {
                rsx! {
                    Stepper { active_step, orientation: StepperOrientation::Vertical,
                        on_step_click: |_| {},
                        Step { step: 0_usize, label: "Billing address",
                            description: "Used for invoices and tax calculation",
                            if active_step == 0 {
                                input { "aria-label": "Street" }
                                input { "aria-label": "City" }
                                button { "Save address" }
                            }
                        }
                        Step { step: 1_usize, label: "Review address",
                            if active_step == 1 {
                                button { "Edit address" }
                            }
                        }
                    }
                }
            },
            active_step,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(
            html.contains("aria-label=\"Street\""),
            active_step == 0,
            "{html}"
        );
        assert_eq!(
            html.contains("aria-label=\"City\""),
            active_step == 0,
            "{html}"
        );
        assert_eq!(html.contains("Save address"), active_step == 0, "{html}");
        assert_eq!(html.contains("Edit address"), active_step == 1, "{html}");
        assert!(html.contains("Billing address"), "{html}");
        assert!(html.contains("Review address"), "{html}");
    }
}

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
