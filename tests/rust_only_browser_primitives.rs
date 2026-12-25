#![cfg(not(target_arch = "wasm32"))]

#[path = "../src/utils/touch_queries.rs"]
mod touch_queries;
#[path = "../src/utils/trigger_focus.rs"]
mod trigger_focus;

use touch_queries::TOUCH_QUERY;
use trigger_focus::DescendantFocusRule;

#[test]
fn touch_checks_the_primary_pointer_without_a_hover_gate() {
    assert_eq!(TOUCH_QUERY, "(pointer: coarse)");
}

#[test]
fn explicit_tab_index_overrides_control_and_editable_focus_rules() {
    for tag in ["A", "BUTTON", "DIV", "svg"] {
        assert_eq!(
            DescendantFocusRule::for_trigger(true, tag),
            DescendantFocusRule::TabIndex,
            "{tag}"
        );
    }
}

#[test]
fn only_the_original_control_tags_use_the_disabled_property_rule() {
    for tag in ["A", "BUTTON", "INPUT", "SELECT", "TEXTAREA"] {
        assert_eq!(
            DescendantFocusRule::for_trigger(false, tag),
            DescendantFocusRule::EnabledControl,
            "{tag}"
        );
    }
    for tag in ["DIV", "SUMMARY", "AREA", "a", "svg"] {
        assert_eq!(
            DescendantFocusRule::for_trigger(false, tag),
            DescendantFocusRule::ContentEditable,
            "{tag}"
        );
    }
}
