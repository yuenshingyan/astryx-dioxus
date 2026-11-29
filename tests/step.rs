use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{Step, StepIndicatorPreset, StepStatus, Stepper, StepperDensity};

#[test]
fn static_optional_step_appends_the_default_cue_with_a_decorative_separator() {
    let html = render_element(rsx! {
        Stepper { label: "Setup progress", active_step: 0_usize,
            Step { step: 0_usize, label: "Connect a repository", is_optional: true,
                indicator: StepIndicatorPreset::None,
            }
        }
    });
    assert!(!html.contains("<button"), "{html}");
    let label = html.find("Connect a repository").unwrap();
    let separator = html.find("<span aria-hidden=\"true\">•</span>").unwrap();
    let cue = html.find("Optional").unwrap();
    assert!(label < separator && separator < cue, "{html}");
}

#[test]
fn clickable_optional_step_keeps_caller_text_in_the_button_name_from_content() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Stepper { label: "Checkout progress", active_step: 0_usize, on_step_click: |_| {},
                Step { step: 1_usize, label: "Review", is_optional: true, optional_label: "Facultatif" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, rest) = html.split_once("<button").unwrap();
    let (button, _) = rest.split_once("</button>").unwrap();
    let (attributes, content) = button.split_once('>').unwrap();
    assert!(!attributes.contains("aria-label"), "{button}");
    assert!(content.contains("Review</span>"), "{button}");
    assert!(
        content.contains("<span aria-hidden=\"true\">•</span>Facultatif"),
        "{button}"
    );
    assert!(!html.contains("Optional"), "{html}");
}

#[test]
fn unmarked_steps_and_blank_overrides_do_not_render_an_optional_cue() {
    let html = render_element(rsx! {
        Stepper { label: "Setup progress", active_step: 0_usize,
            Step { step: 0_usize, label: "Account", optional_label: "Facultatif" }
            Step { step: 1_usize, label: "Review", is_optional: true, optional_label: "  " }
        }
    });
    assert!(!html.contains("Facultatif"), "{html}");
    assert!(!html.contains("Optional"), "{html}");
    assert!(!html.contains('•'), "{html}");
}

#[test]
fn auto_uses_progress_glyphs_and_status_does_not_change_progress() {
    let html = render_element(rsx! {
        Stepper { active_step: 2_usize,
            Step { step: 0_usize, label: "Completed" }
            Step { step: 1_usize, label: "Completed with warning", status: StepStatus::Warning }
            Step { step: 2_usize, label: "Current with error", status: StepStatus::Error }
            Step { step: 3_usize, label: "Upcoming" }
            Step { step: 4_usize, label: "Upcoming with accent", status: StepStatus::Accent }
            Step { step: 5_usize, label: "Upcoming with success", status: StepStatus::Success, indicator: StepIndicatorPreset::Number }
        }
    });
    let steps: Vec<_> = html.split("<li ").skip(1).collect();
    assert_eq!(steps.len(), 6, "{html}");
    for (step, (phase, kind, status, filled)) in steps.iter().zip([
        ("completed", "completed", None, true),
        ("completed", "status", Some("warning"), true),
        ("current", "current", Some("error"), true),
        ("upcoming", "number", None, false),
        ("upcoming", "number", Some("accent"), false),
        ("upcoming", "number", Some("success"), false),
    ]) {
        assert!(
            step.contains(&format!("data-progress=\"{phase}\"")),
            "{step}"
        );
        assert_eq!(
            step.contains("aria-current=\"step\""),
            phase == "current",
            "{step}"
        );
        assert_eq!(step.contains("data-filled"), filled, "{step}");
        let (_, marker) = step.split_once("class=\"astryx-step__indicator\"").unwrap();
        let (attributes, _) = marker.split_once('>').unwrap();
        assert!(attributes.contains("aria-hidden=\"true\""), "{marker}");
        assert!(
            attributes.contains(&format!("data-indicator=\"{kind}\"")),
            "{marker}"
        );
        if let Some(status) = status {
            assert!(
                attributes.contains(&format!("data-status=\"{status}\"")),
                "{marker}"
            );
        } else {
            assert!(!attributes.contains("data-status"), "{marker}");
        }
    }
    assert!(steps[1].contains(">Warning</span>"), "{}", steps[1]);
    assert!(steps[2].contains(">Error</span>"), "{}", steps[2]);
    assert!(steps[3].contains(">4</span>"), "{}", steps[3]);
    assert!(steps[5].contains(">6</span>"), "{}", steps[5]);
}

#[test]
fn density_is_inherited_unless_a_step_overrides_it() {
    let html = render_element(rsx! {
        Stepper { active_step: 0_usize, density: StepperDensity::Spacious,
            Step { step: 0_usize, label: "Inherits" }
            Step { step: 1_usize, label: "Compact", density: StepperDensity::Compact }
            Step { step: 2_usize, label: "Balanced", density: StepperDensity::Balanced }
            Step { step: 3_usize, label: "Spacious", density: StepperDensity::Spacious }
        }
    });
    let (list, items) = html.split_once("<li ").unwrap();
    assert!(list.contains("data-density=\"spacious\""), "{list}");
    let mut items = items.split("<li ");
    let inherited = items.next().unwrap();
    assert!(!inherited.contains("data-density"), "{inherited}");
    assert!(!inherited.contains("data-disabled"), "{inherited}");
    for (item, density) in items.zip(["compact", "balanced", "spacious"]) {
        assert!(
            item.contains(&format!("data-density=\"{density}\"")),
            "{item}"
        );
    }
}
