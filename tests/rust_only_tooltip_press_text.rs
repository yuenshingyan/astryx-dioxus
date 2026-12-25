use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Tooltip, TooltipProps, use_press_feedback, use_truncation};

#[test]
fn controlled_open_inline_help_keeps_its_description_when_implicit_triggers_are_disabled() {
    let mut dom = VirtualDom::new(|| {
        let mut options = TooltipProps::options();
        options.is_enabled = false;
        options.is_open = Some(true);
        options.focus_trigger = TooltipProps::FOCUS_NEVER;
        options.touch_trigger = TooltipProps::TOUCH_NONE;
        TooltipProps::inline(options, rsx! { "Additional help" }, String::from("Field"))
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, description) = html
        .split_once("aria-describedby=\"")
        .expect("described inline trigger");
    let (id, _) = description.split_once('"').expect("description token");
    assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    assert!(html.contains("tabindex=\"0\""), "{html}");
    assert!(html.contains("role=\"tooltip\""), "{html}");
    assert!(html.contains("popover=\"manual\""), "{html}");
    assert!(html.contains("data-tooltip-open=\"true\""), "{html}");
    assert!(html.contains("data-tooltip-enabled=\"false\""), "{html}");
    assert!(html.contains("data-tooltip-focus=\"never\""), "{html}");
    assert!(html.contains("data-tooltip-touch=\"none\""), "{html}");
}

#[test]
fn inline_help_repeating_the_visible_text_does_not_add_a_tab_stop_or_description() {
    let mut dom = VirtualDom::new(|| rsx! { Tooltip { text: "Label", content: " Label " } });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains(">Label</span>"), "{html}");
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    assert!(!html.contains("role=\"tooltip\""), "{html}");
}

#[test]
fn local_press_and_advanced_truncation_do_not_invent_semantics_or_measure_on_the_server() {
    let mut dom = VirtualDom::new(|| {
        let feedback = use_press_feedback();
        let measurement = use_truncation(String::from("measured"), 2, false);
        let has_overflow = measurement.is_truncated.read().to_string();
        let full_text = measurement.full_text.read().clone();
        rsx! {
            div {
                onmounted: feedback.on_mounted,
                ..feedback.attributes,
                "Press feedback only"
            }
            p {
                "data-astryx-truncation-id": "measured",
                "data-has-overflow": has_overflow,
                onmounted: measurement.onmounted,
                "Rendered text{full_text}"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-astryx-pressable"), "{html}");
    assert!(
        html.contains("data-astryx-local-press-id=\"astryx-local-press-"),
        "{html}"
    );
    assert!(html.contains("data-has-overflow=\"false\""), "{html}");
    assert!(html.contains(">Rendered text</p>"), "{html}");
    assert!(!html.contains("data-astryx-press="), "{html}");
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains("role="), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
}
