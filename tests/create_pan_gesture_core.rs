//! Native execution of the same private core used by the browser host.
#![cfg(not(target_arch = "wasm32"))]

use std::cell::RefCell;
use std::rc::Rc;

#[path = "../src/gestures/types/core.rs"]
mod core_types;
#[path = "../src/gestures/geometry.rs"]
mod geometry;
#[path = "../src/gestures/gesture_arena.rs"]
mod gesture_arena;
#[path = "../src/gestures/gesture_recognizer.rs"]
mod gesture_recognizer;
#[path = "../src/gestures/pan_gesture_recognizer.rs"]
mod pan_gesture_recognizer;
#[path = "../src/gestures/types.rs"]
mod public_types;
#[path = "../src/gestures/recognizer_internals.rs"]
mod recognizer_internals;
#[path = "../src/motion/uikit/gestures.rs"]
mod uikit_gesture_constants;
#[path = "../src/gestures/velocity_tracker.rs"]
mod velocity_tracker;

mod types {
    pub(crate) use super::core_types::{
        GestureState, GestureTouch, PointerKind, TouchInput, TouchSample,
    };
    pub(crate) use super::public_types::{PanGestureAxis, PanGestureEvent, PanGestureState, Point};
}

mod motion {
    pub(crate) mod uikit {
        pub(crate) use crate::uikit_gesture_constants as gestures;
    }
}

use gesture_arena::{ArenaBeganInput, ArenaReport, GestureArena};
use gesture_recognizer::RecognizerId;
use types::{
    GestureState, PanGestureAxis, PanGestureEvent, PanGestureState, Point, PointerKind, TouchInput,
    TouchSample,
};
use velocity_tracker::VelocityTracker;

fn input(id: i32, x: f64, y: f64, time: f64) -> TouchInput {
    TouchInput {
        id,
        x,
        y,
        time,
        history: Vec::new(),
    }
}

fn begin(arena: &mut GestureArena, id: i32, x: f64, y: f64, time: f64, path: &[RecognizerId]) {
    arena.began(vec![ArenaBeganInput {
        input: input(id, x, y, time),
        pointer_kind: PointerKind::Touch,
        recognizers: path.to_vec(),
    }]);
}

fn drain(arena: &mut GestureArena) -> Vec<ArenaReport> {
    let mut reports = Vec::new();
    while let Some(report) = arena.next_report() {
        reports.push(report);
    }
    reports
}

fn events(reports: &[ArenaReport]) -> Vec<(RecognizerId, PanGestureEvent)> {
    reports
        .iter()
        .filter_map(|report| match report {
            ArenaReport::Transition {
                recognizer,
                event: Some(event),
                ..
            } => Some((*recognizer, *event)),
            _ => None,
        })
        .collect()
}

#[test]
fn an_active_pan_claims_an_added_contact_without_another_begin() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 14.0, 0.0, 16.0)]);
    drain(&mut arena);
    assert!(arena.is_claimed(1));

    begin(&mut arena, 2, 100.0, 0.0, 32.0, &[pan]);
    let reports = drain(&mut arena);
    assert!(arena.is_claimed(2));
    assert!(events(&reports).is_empty());
    assert!(reports.iter().any(|report| matches!(report,
        ArenaReport::Claim { recognizer, touch_ids } if *recognizer == pan && touch_ids == &[2]
    )));

    arena.ended(vec![input(2, 100.0, 0.0, 48.0)]);
    drain(&mut arena);
    assert!(arena.is_claimed(1));
    assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Began);
}

#[test]
fn per_axis_threshold_and_overshoot_are_not_a_radial_threshold() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    let behavior = arena.recognizer(pan).unwrap().native_touch_behavior();
    assert!(!behavior.pan_x && !behavior.pan_y && behavior.pinch_zoom);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    assert!(drain(&mut arena).is_empty());
    assert_eq!(arena.participants_of(1), &[pan]);
    assert_eq!(arena.touch(1).unwrap().pointer_kind, PointerKind::Touch);
    arena.moved(vec![input(1, 8.0, 8.0, 10.0)]);
    assert!(drain(&mut arena).is_empty());
    arena.moved(vec![input(1, 11.0, 10.5, 20.0)]);
    let reports = drain(&mut arena);
    let event = events(&reports)[0].1;
    assert_eq!(event.state, PanGestureState::Began);
    assert_eq!(event.translation, Point { x: 1.0, y: 0.5 });
    assert!(reports.iter().any(|report| matches!(report,
        ArenaReport::Claim { recognizer, touch_ids } if *recognizer == pan && touch_ids == &[1]
    )));
    assert!(arena.is_claimed(1));
}

#[test]
fn axes_reject_wrong_or_undecided_directions_and_mask_values() {
    for (axis, wrong, right) in [
        (PanGestureAxis::X, (0.0, 10.0), (-12.0, 3.0)),
        (PanGestureAxis::Y, (10.0, 0.0), (3.0, -12.0)),
    ] {
        let mut arena = GestureArena::default();
        let pan = arena.attach(Some(axis));
        let behavior = arena.recognizer(pan).unwrap().native_touch_behavior();
        assert_eq!(behavior.pan_x, axis == PanGestureAxis::Y);
        assert_eq!(behavior.pan_y, axis == PanGestureAxis::X);
        for (id, destination) in [(1, wrong), (2, (10.0, 10.0)), (3, right)] {
            begin(&mut arena, id, 0.0, 0.0, (id * 30) as f64, &[pan]);
            drain(&mut arena);
            arena.moved(vec![input(
                id,
                destination.0,
                destination.1,
                (id * 30 + 10) as f64,
            )]);
            let reports = drain(&mut arena);
            if id < 3 {
                assert!(events(&reports).is_empty());
                assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Failed);
            } else {
                let event = events(&reports)[0].1;
                assert_eq!(
                    event.translation,
                    if axis == PanGestureAxis::X {
                        Point { x: -2.0, y: 0.0 }
                    } else {
                        Point { x: 0.0, y: -2.0 }
                    }
                );
                if axis == PanGestureAxis::X {
                    assert_eq!(event.velocity.y, 0.0);
                } else {
                    assert_eq!(event.velocity.x, 0.0);
                }
            }
            arena.ended(vec![input(id, 500.0, 500.0, (id * 30 + 20) as f64)]);
            drain(&mut arena);
            assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Possible);
        }
    }
}

#[test]
fn centroid_is_continuous_across_join_and_partial_lift() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 20.0, 0.0, 10.0)]);
    drain(&mut arena);
    begin(&mut arena, 2, 200.0, 100.0, 20.0, &[pan]);
    assert!(matches!(drain(&mut arena).as_slice(),
        [ArenaReport::Claim { recognizer, touch_ids }] if *recognizer == pan && touch_ids == &[2]
    ));
    arena.moved(vec![
        input(1, 30.0, 0.0, 30.0),
        input(2, 210.0, 100.0, 30.0),
    ]);
    assert_eq!(
        events(&drain(&mut arena))[0].1.translation,
        Point { x: 20.0, y: 0.0 }
    );
    arena.ended(vec![input(2, 210.0, 100.0, 40.0)]);
    assert!(events(&drain(&mut arena)).is_empty());
    arena.moved(vec![input(1, 40.0, 0.0, 50.0)]);
    assert_eq!(
        events(&drain(&mut arena))[0].1.translation,
        Point { x: 30.0, y: 0.0 }
    );
    arena.ended(vec![input(1, 900.0, 900.0, 60.0)]);
    let reports = drain(&mut arena);
    let ended = events(&reports)[0].1;
    assert_eq!(ended.state, PanGestureState::Ended);
    assert_eq!(ended.translation, Point { x: 30.0, y: 0.0 });
    assert!(
        reports
            .iter()
            .any(|report| matches!(report, ArenaReport::Idle))
    );
    assert!(arena.touch(1).is_none());
}

#[test]
fn coalesced_samples_do_not_feed_the_velocity_filter_and_lift_does_not_move_it() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 10.0, 0.0, 10.0)]);
    assert_eq!(events(&drain(&mut arena))[0].1.velocity.x, 1000.0);
    let mut second = input(1, 30.0, 0.0, 20.0);
    second.history = vec![TouchSample {
        x: 1000.0,
        y: 0.0,
        time: 15.0,
    }];
    arena.moved(vec![second]);
    assert_eq!(events(&drain(&mut arena))[0].1.velocity.x, 1200.0);
    arena.ended(vec![input(1, 9000.0, 0.0, 60.0)]);
    let release = events(&drain(&mut arena))[0].1;
    assert_eq!(release.velocity.x, 1200.0);
    assert_eq!(release.translation.x, 20.0);
}

#[test]
fn release_uses_two_moves_and_exact_stillness_boundary() {
    for (moves, release_time, expected) in [(1, 20.0, 0.0), (2, 60.0, 1000.0), (2, 60.001, 0.0)] {
        let mut tracker = VelocityTracker::default();
        tracker.add(Point::default(), 0.0);
        tracker.add(Point { x: 10.0, y: 0.0 }, 10.0);
        if moves == 2 {
            tracker.add(Point { x: 20.0, y: 0.0 }, 20.0);
        }
        tracker.add(
            Point {
                x: if moves == 2 { 20.0 } else { 10.0 },
                y: 0.0,
            },
            30.0,
        );
        assert_eq!(tracker.velocity(Some(release_time)).x, expected);
    }
    let mut tracker = VelocityTracker::default();
    tracker.add(Point::default(), 0.0);
    tracker.add(Point { x: 10.0, y: 0.0 }, 10.0);
    tracker.add(Point { x: 20.0, y: 0.0 }, 10.0);
    assert_eq!(tracker.velocity(None).x, 2000.0);
    assert_eq!(tracker.velocity(Some(10.0)), Point::default());
    tracker.add(Point { x: 500.0, y: 0.0 }, 5.0);
    assert_eq!(tracker.velocity(None).x, 2000.0);
}

#[test]
fn child_wins_ties_even_when_parent_joined_on_an_earlier_finger() {
    let mut arena = GestureArena::default();
    let parent = arena.attach(None);
    let child = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[parent]);
    drain(&mut arena);
    begin(&mut arena, 2, 0.0, 0.0, 1.0, &[child, parent]);
    drain(&mut arena);
    arena.moved(vec![input(1, 20.0, 0.0, 10.0), input(2, 20.0, 0.0, 10.0)]);
    let reports = drain(&mut arena);
    assert_eq!(
        events(&reports)
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>(),
        vec![child]
    );
    assert!(reports.iter().any(|report| matches!(report,
        ArenaReport::Transition { recognizer, from: GestureState::Possible, to: GestureState::Failed, .. }
        if *recognizer == parent
    )));
    arena.cancelled(vec![1, 2], 20.0);
    let reports = drain(&mut arena);
    assert_eq!(events(&reports)[0].1.state, PanGestureState::Cancelled);
    assert_eq!(events(&reports)[0].1.velocity, Point::default());
    assert_eq!(
        arena.recognizer(parent).unwrap().state,
        GestureState::Possible
    );
}

#[test]
fn an_already_active_parent_blocks_a_later_child() {
    let mut arena = GestureArena::default();
    let parent = arena.attach(None);
    let child = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[parent]);
    drain(&mut arena);
    arena.moved(vec![input(1, 20.0, 0.0, 10.0)]);
    drain(&mut arena);
    begin(&mut arena, 2, 0.0, 0.0, 20.0, &[child, parent]);
    drain(&mut arena);
    arena.moved(vec![input(2, 20.0, 0.0, 30.0)]);
    let reports = drain(&mut arena);
    assert!(events(&reports).iter().all(|(id, _)| *id == parent));
    assert_eq!(arena.recognizer(child).unwrap().state, GestureState::Failed);
}

#[test]
fn cancellation_callback_precedes_release_and_can_detach_reentrantly() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 20.0, 0.0, 10.0)]);
    drain(&mut arena);
    arena.stop(pan);
    let report = arena.next_report().unwrap();
    assert!(matches!(
        report,
        ArenaReport::Transition {
            event: Some(PanGestureEvent {
                state: PanGestureState::Cancelled,
                ..
            }),
            ..
        }
    ));
    assert!(arena.is_claimed(1));
    arena.detach(pan);
    let reports = drain(&mut arena);
    assert!(
        reports.iter().any(
            |report| matches!(report, ArenaReport::Release { touch_ids } if touch_ids == &[1])
        )
    );
    assert!(!arena.is_claimed(1));
    assert!(arena.recognizer(pan).is_none());
}

#[test]
fn browser_takeover_cancels_and_never_reclaims_the_contact() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 20.0, 0.0, 10.0)]);
    drain(&mut arena);
    arena.browser_took_over(vec![1], 20.0);
    let reports = drain(&mut arena);
    assert_eq!(events(&reports)[0].1.state, PanGestureState::Cancelled);
    assert!(
        reports.iter().any(
            |report| matches!(report, ArenaReport::Release { touch_ids } if touch_ids == &[1])
        )
    );
    assert!(arena.touch(1).unwrap().taken_by_browser);
    arena.moved(vec![input(1, 40.0, 0.0, 30.0)]);
    assert!(events(&drain(&mut arena)).is_empty());
    assert!(!arena.is_claimed(1));
    arena.ended(vec![input(1, 40.0, 0.0, 40.0)]);
    drain(&mut arena);
    assert!(arena.touch(1).is_none());
}

#[test]
fn callbacks_can_reenter_a_real_refcell_arena_and_destroy_during_began() {
    let arena = Rc::new(RefCell::new(GestureArena::default()));
    let pan = arena.borrow_mut().attach(None);
    begin(&mut arena.borrow_mut(), 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena.borrow_mut());
    arena.borrow_mut().moved(vec![input(1, 20.0, 0.0, 10.0)]);
    let mut states = Vec::new();
    loop {
        let report = arena.borrow_mut().next_report();
        let Some(report) = report else {
            break;
        };
        if let ArenaReport::Transition {
            event: Some(event), ..
        } = report
        {
            states.push(event.state);
            if event.state == PanGestureState::Began {
                assert_eq!(
                    arena.borrow().recognizer(pan).unwrap().state,
                    GestureState::Began
                );
                arena.borrow_mut().detach(pan);
            }
        }
    }
    assert_eq!(
        states,
        vec![PanGestureState::Began, PanGestureState::Cancelled]
    );
    assert!(arena.borrow().recognizer(pan).is_none());
    assert!(!arena.borrow().is_claimed(1));
}

fn dispatch_callback(arena: &Rc<RefCell<GestureArena>>, callback: &dyn Fn(PanGestureEvent)) {
    loop {
        let report = arena.borrow_mut().next_report();
        let Some(report) = report else {
            return;
        };
        if let ArenaReport::Transition {
            event: Some(event), ..
        } = report
        {
            callback(event);
        }
    }
}

struct ReentrantListener {
    arena: Rc<RefCell<GestureArena>>,
    pan: RecognizerId,
    states: RefCell<Vec<PanGestureState>>,
}

impl ReentrantListener {
    fn on_pan(&self, event: PanGestureEvent) {
        self.states.borrow_mut().push(event.state);
        match event.state {
            PanGestureState::Began => {
                self.arena
                    .borrow_mut()
                    .moved(vec![input(1, 30.0, 0.0, 20.0)]);
                dispatch_callback(&self.arena, &|event| self.on_pan(event));
            }
            PanGestureState::Changed => {
                self.arena.borrow_mut().stop(self.pan);
                dispatch_callback(&self.arena, &|event| self.on_pan(event));
            }
            PanGestureState::Ended | PanGestureState::Cancelled => {}
        }
    }
}

#[test]
fn a_callback_can_synchronously_feed_input_and_recursively_deliver_callbacks() {
    let arena = Rc::new(RefCell::new(GestureArena::default()));
    let pan = arena.borrow_mut().attach(None);
    begin(&mut arena.borrow_mut(), 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena.borrow_mut());
    let listener = ReentrantListener {
        arena: arena.clone(),
        pan,
        states: RefCell::new(Vec::new()),
    };
    arena.borrow_mut().moved(vec![input(1, 20.0, 0.0, 10.0)]);
    dispatch_callback(&arena, &|event| listener.on_pan(event));
    assert_eq!(
        *listener.states.borrow(),
        vec![
            PanGestureState::Began,
            PanGestureState::Changed,
            PanGestureState::Cancelled,
        ]
    );
    assert_eq!(
        arena.borrow().recognizer(pan).unwrap().state,
        GestureState::Cancelled
    );
    assert!(!arena.borrow().is_claimed(1));
}

#[test]
fn ended_callback_sees_terminal_state_and_can_feed_the_next_interaction() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    begin(&mut arena, 1, 0.0, 0.0, 0.0, &[pan]);
    drain(&mut arena);
    arena.moved(vec![input(1, 10.0, 0.0, 10.0)]);
    drain(&mut arena);
    arena.ended(vec![input(1, 10.0, 0.0, 20.0)]);
    let report = arena.next_report().unwrap();
    assert!(matches!(
        report,
        ArenaReport::Transition {
            to: GestureState::Ended,
            ..
        }
    ));
    assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Ended);
    assert_eq!(arena.recognizer(pan).unwrap().touches.len(), 1);
    // Like upstream, input reentered before reset cannot revive a terminal recognizer.
    begin(&mut arena, 2, 0.0, 0.0, 30.0, &[pan]);
    drain(&mut arena);
    assert!(arena.participants_of(2).is_empty());
    assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Possible);
    arena.stop(pan);
    assert!(drain(&mut arena).is_empty());
}

#[test]
fn exclusive_pointer_kinds_invalid_input_and_clamped_time() {
    let mut arena = GestureArena::default();
    let pan = arena.attach(None);
    arena.began(vec![ArenaBeganInput {
        input: input(1, 0.0, 0.0, 10.0),
        pointer_kind: PointerKind::Mouse,
        recognizers: vec![pan],
    }]);
    drain(&mut arena);
    arena.began(vec![ArenaBeganInput {
        input: input(2, 0.0, 0.0, 20.0),
        pointer_kind: PointerKind::Pen,
        recognizers: vec![pan],
    }]);
    drain(&mut arena);
    assert!(arena.participants_of(2).is_empty());
    arena.moved(vec![input(1, f64::NAN, 0.0, 30.0)]);
    assert!(drain(&mut arena).is_empty());
    arena.moved(vec![input(1, 10.0, 0.0, 0.0)]);
    assert_eq!(
        events(&drain(&mut arena))[0].1.state,
        PanGestureState::Began
    );
    assert_eq!(arena.touch(1).unwrap().input.time, 20.0);
    arena.stop(pan);
    assert_eq!(
        events(&drain(&mut arena))[0].1.state,
        PanGestureState::Cancelled
    );
    assert!(!arena.is_claimed(1));
    arena.cancelled(vec![1, 2], 40.0);
    drain(&mut arena);
    assert_eq!(arena.recognizer(pan).unwrap().state, GestureState::Possible);
}
