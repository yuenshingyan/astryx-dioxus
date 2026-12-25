#[path = "../src/layer/input_hold/policy.rs"]
mod policy;

use policy::{HeldPresses, clip_path};

#[test]
fn a_held_pointer_drains_through_its_inclusive_compatibility_window() {
    let mut presses = HeldPresses::default();
    presses.pointer_started(7, true);
    assert!(presses.has_pointer(7));
    assert!(presses.claims_compatibility_press(100.0));
    assert_eq!(presses.tail_delay(100.0), Some(10_000.0));

    presses.pointer_ended(7, 125.0);
    assert!(!presses.has_pointer(7));
    assert_eq!(presses.tail_delay(125.0), Some(800.0));
    assert_eq!(presses.tail_delay(924.0), Some(1.0));
    assert!(presses.claims_compatibility_press(925.0));
    assert!(!presses.claims_compatibility_press(925.001));
    assert_eq!(presses.tail_delay(925.0), None);
}

#[test]
fn a_new_free_pointer_press_owns_its_click_even_with_another_pointer_held() {
    let mut presses = HeldPresses::default();
    presses.pointer_started(1, true);
    presses.pointer_started(2, true);
    presses.pointer_started(1, false);
    assert!(!presses.has_pointer(1));
    assert!(presses.has_pointer(2));
    assert!(!presses.claims_compatibility_press(5.0));

    presses.pointer_ended(2, 6.0);
    assert_eq!(presses.tail_delay(6.0), Some(800.0));
    assert!(!presses.claims_compatibility_press(6.0));
}

#[test]
fn touch_identifiers_drain_as_a_group_without_capturing_a_new_free_touch() {
    let mut presses = HeldPresses::default();
    presses.touches_started(&[1, 2], &[1, 2]);
    presses.touches_ended(&[1], 25.0);
    assert!(!presses.has_touch(1));
    assert!(presses.has_touch(2));
    assert_eq!(presses.tail_delay(25.0), Some(10_000.0));

    // The shield may have left before touch 2 ended. The next native start's
    // live list prunes it, and a reused ID is not still owned by the hold.
    presses.retain_live_touches([1]);
    presses.touches_started(&[1], &[]);
    assert!(!presses.has_touch(1));
    assert!(!presses.has_touch(2));
    assert!(!presses.claims_compatibility_press(26.0));
    assert_eq!(presses.tail_delay(26.0), None);
}

#[test]
fn viewport_openings_merge_overlaps_and_preserve_separate_earlier_presses() {
    assert_eq!(clip_path([]), None);
    let clip = clip_path([(100.0, 100.0), (103.0, 101.0), (200.0, 200.0)]);
    assert_eq!(
        clip.as_deref(),
        Some(concat!(
            "polygon(0 0, 100% 0, 100% 100%, 0 100%, ",
            "0 98px, 98px 98px, 98px 103px, 105px 103px, 105px 98px, 0 98px, ",
            "0 198px, 198px 198px, 198px 202px, 202px 202px, 202px 198px, 0 198px)"
        ))
    );
}
