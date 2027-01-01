use std::cell::RefCell;

#[path = "../src/utils/input_stream/policy.rs"]
mod policy;

use policy::{
    InputClaim, InputPoint, PressUpdate, deliver, first_insert_index, is_press_end, press_update,
};

#[test]
fn first_subscribers_keep_registration_order_and_only_they_can_claim() {
    let mut subscribers = Vec::new();
    for subscriber in [
        ("ordinary", false),
        ("first", true),
        ("second", true),
        ("late", false),
    ] {
        if let Some(index) =
            first_insert_index(subscriber.1, subscribers.iter().map(|&(_, first)| first))
        {
            subscribers.insert(index, subscriber);
        } else {
            subscribers.push(subscriber);
        }
    }
    let mut seen = Vec::new();
    deliver(
        subscribers.iter().copied(),
        |_| true,
        |&(name, is_first)| {
            seen.push(name);
            (
                is_first,
                if name == "ordinary" {
                    InputClaim::Claim
                } else {
                    InputClaim::Continue
                },
            )
        },
    );
    assert_eq!(seen, ["first", "second", "ordinary", "late"]);

    seen.clear();
    deliver(
        subscribers,
        |_| true,
        |&(name, is_first)| {
            seen.push(name);
            (is_first, InputClaim::Claim)
        },
    );
    assert_eq!(seen, ["first"]);
}

#[test]
fn dispatch_skips_removals_and_defers_additions_including_channel_replacement() {
    let subscribers = RefCell::new(vec!["early", "removed"]);
    let mut seen = Vec::new();
    let snapshot = subscribers.borrow().clone();
    deliver(
        snapshot,
        |name| subscribers.borrow().contains(name),
        |name| {
            seen.push(*name);
            subscribers.replace(vec!["replacement"]);
            (false, InputClaim::Continue)
        },
    );
    assert_eq!(seen, ["early"]);

    let snapshot = subscribers.borrow().clone();
    deliver(
        snapshot,
        |name| subscribers.borrow().contains(name),
        |name| {
            seen.push(*name);
            (false, InputClaim::Continue)
        },
    );
    assert_eq!(seen, ["early", "replacement"]);
}

#[test]
fn down_press_history_tracks_only_touch_and_pen_and_ends_without_coordinates() {
    let start = InputPoint { x: 10.5, y: 20.0 };
    let moved = InputPoint { x: 30.0, y: 40.25 };
    for pointer_type in ["touch", "pen"] {
        assert_eq!(
            press_update(pointer_type, "pointerdown", Some(start), false),
            PressUpdate::Set(start)
        );
        assert_eq!(
            press_update(pointer_type, "pointerdown", None, false),
            PressUpdate::Keep
        );
        assert_eq!(
            press_update(pointer_type, "pointermove", Some(moved), true),
            PressUpdate::Set(moved)
        );
        assert_eq!(
            press_update(pointer_type, "pointermove", Some(moved), false),
            PressUpdate::Keep
        );
        assert_eq!(
            press_update(pointer_type, "pointermove", None, true),
            PressUpdate::Keep
        );
        assert_eq!(
            press_update(pointer_type, "pointerup", None, true),
            PressUpdate::Remove
        );
        assert_eq!(
            press_update(pointer_type, "pointercancel", None, true),
            PressUpdate::Remove
        );
    }
    for pointer_type in ["mouse", "", "unrecognized"] {
        assert_eq!(
            press_update(pointer_type, "pointerdown", Some(start), false),
            PressUpdate::Keep
        );
        assert_eq!(
            press_update(pointer_type, "pointerup", None, true),
            PressUpdate::Keep
        );
    }
    assert!(is_press_end("pointerup"));
    assert!(is_press_end("pointercancel"));
    assert!(!is_press_end("pointerdown"));
    assert!(!is_press_end("pointermove"));
}
