#![cfg(not(target_arch = "wasm32"))]

#[path = "../src/layer/gesture_counter.rs"]
mod gesture_counter;
#[path = "../src/layer/truncation_presentation/transition.rs"]
mod transition;

use gesture_counter::TruncationTapRecognizer;
use transition::close_transition_keeps_shown;

#[test]
fn tap_requires_a_matching_inside_release_and_a_contained_connected_click() {
    let mut tap = TruncationTapRecognizer::default();
    tap.press(1, 7, (0.0, 0.0), true, 0);
    tap.release(8, |_| true);
    assert_eq!(tap.click(|_| true), None, "other pointer cannot release");
    tap.release(7, |_| true);
    assert_eq!(
        tap.click(|_| true),
        None,
        "unqualified click consumed the press"
    );

    tap.press(1, 7, (0.0, 0.0), true, 0);
    tap.release(7, |_| false);
    assert_eq!(tap.click(|_| true), None, "outside release cancels");

    for record in [1, 2] {
        tap.press(record, 7, (0.0, 0.0), true, 0);
        tap.release(7, |candidate| *candidate == record);
        assert_eq!(tap.click(|_| false), None, "click outside or detached");
        assert_eq!(tap.click(|_| true), None, "a verdict is used at most once");
    }

    tap.press(3, 7, (0.0, 0.0), true, 0);
    tap.release(7, |candidate| *candidate == 3);
    assert_eq!(tap.click(|candidate| *candidate == 3), Some(3));
    assert_eq!(tap.click(|_| true), None);
}

#[test]
fn tap_movement_uses_euclidean_distance_and_the_original_pointer() {
    for (point, answer) in [((6.0, 8.0), Some(1)), ((6.0, 8.01), None)] {
        let mut tap = TruncationTapRecognizer::default();
        tap.press(1, 7, (0.0, 0.0), true, 0);
        tap.move_pointer(8, (25.0, 25.0));
        tap.move_pointer(7, point);
        // Returning to the origin does not resurrect a cancelled press.
        tap.move_pointer(7, (0.0, 0.0));
        tap.release(7, |_| true);
        assert_eq!(tap.click(|_| true), answer);
    }
    let mut tap = TruncationTapRecognizer::default();
    tap.press(1, 7, (0.0, 0.0), true, 0);
    tap.release(7, |_| true);
    tap.move_pointer(7, (11.0, 0.0));
    assert_eq!(
        tap.click(|_| true),
        None,
        "movement can invalidate a released verdict"
    );
}

#[test]
fn tap_cancel_reset_and_disposal_invalidate_only_the_intended_record() {
    let mut tap = TruncationTapRecognizer::default();
    tap.press(1, 7, (0.0, 0.0), true, 0);
    tap.press(2, 7, (0.0, 0.0), true, 0);
    tap.press(3, 8, (0.0, 0.0), false, 0);
    tap.press(4, 7, (0.0, 0.0), true, 2);
    tap.cancel(8);
    tap.dispose(&1);
    tap.release(7, |_| true);
    assert_eq!(tap.click(|_| true), Some(2));

    let invalidators: [fn(&mut TruncationTapRecognizer<i32>); 3] = [
        TruncationTapRecognizer::forget,
        |tap| tap.cancel(7),
        |tap| tap.dispose(&1),
    ];
    for invalidate in invalidators {
        tap.press(1, 7, (0.0, 0.0), true, 0);
        tap.release(7, |_| true);
        invalidate(&mut tap);
        assert_eq!(tap.click(|_| true), None);
    }
}

#[test]
fn only_closed_display_transitions_with_positive_effective_time_retain_the_anchor() {
    assert!(close_transition_keeps_shown(
        "opacity, transform, display",
        "allow-discrete, normal",
        "0s, 600ms",
        "100ms"
    ));
    assert!(close_transition_keeps_shown(
        "all",
        "allow-discrete",
        "600ms",
        "-0.55s"
    ));
    assert!(!close_transition_keeps_shown(
        "opacity, display",
        "allow-discrete, normal",
        "600ms",
        "0s"
    ));
    assert!(!close_transition_keeps_shown(
        "display",
        "allow-discrete",
        "0.6s",
        "-600ms"
    ));
    assert!(!close_transition_keeps_shown(
        "overlay, opacity",
        "allow-discrete",
        "600ms",
        "0s"
    ));
}
