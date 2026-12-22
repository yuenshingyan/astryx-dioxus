#![cfg(not(target_arch = "wasm32"))]

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    AnimatorChannel, AnimatorError, AnimatorFuture, AnimatorHandle, AnimatorOptions,
    AnimatorSnapshot, AnimatorValues, create_animator,
};

fn identity() -> AnimatorSnapshot {
    AnimatorSnapshot {
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        rotate: 0.0,
        opacity: 1.0,
    }
}

fn zero_velocity() -> AnimatorSnapshot {
    AnimatorSnapshot {
        x: 0.0,
        y: 0.0,
        scale: 0.0,
        rotate: 0.0,
        opacity: 0.0,
    }
}

fn assert_native_rest(animator: &AnimatorHandle) {
    assert_eq!(animator.get(), Ok(identity()));
    assert_eq!(animator.get_velocity(), Ok(zero_velocity()));
}

fn assert_immediately_ready(future: AnimatorFuture) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(future.as_mut().poll(&mut context), Poll::Ready(Ok(())));
}

#[test]
fn defaults_expose_optional_values_identity_snapshot_and_empty_velocity_options() {
    let values = AnimatorValues::default();
    assert_eq!(
        values,
        AnimatorValues {
            x: None,
            y: None,
            scale: None,
            rotate: None,
            opacity: None,
        }
    );
    assert_eq!(AnimatorSnapshot::default(), identity());
    assert_eq!(
        AnimatorOptions::default(),
        AnimatorOptions { velocity: values }
    );

    // These public value types are reusable by value without consuming the originals.
    let copied_values = values;
    let copied_snapshot = AnimatorSnapshot::default();
    let copied_options = AnimatorOptions::default();
    assert_eq!(copied_values, values);
    assert_eq!(copied_snapshot, identity());
    assert_eq!(copied_options, AnimatorOptions::default());
}

#[test]
fn channel_builder_preserves_partial_values_and_replaces_only_named_channel() {
    let partial = AnimatorValues::default().with(AnimatorChannel::X, 40.0);
    assert_eq!(partial.x, Some(40.0));
    assert_eq!(partial.y, None);
    assert_eq!(partial.scale, None);
    assert_eq!(partial.rotate, None);
    assert_eq!(partial.opacity, None);

    let values = partial
        .with(AnimatorChannel::Y, 8.0)
        .with(AnimatorChannel::Scale, 0.5)
        .with(AnimatorChannel::Rotate, 90.0)
        .with(AnimatorChannel::Opacity, 0.3)
        .with(AnimatorChannel::X, 80.0);
    assert_eq!(
        values,
        AnimatorValues {
            x: Some(80.0),
            y: Some(8.0),
            scale: Some(0.5),
            rotate: Some(90.0),
            opacity: Some(0.3),
        }
    );
    assert_eq!(partial.x, Some(40.0));
}

#[test]
fn standalone_factory_needs_neither_dom_nor_dioxus_runtime() {
    let animator = create_animator().expect("native detached factory initializes");
    assert_native_rest(&animator);
    assert_eq!(animator.destroy(), Ok(()));
}

#[test]
fn native_set_detach_and_stop_remain_inactive() {
    let animator = create_animator().expect("native detached factory initializes");
    let values = AnimatorValues {
        x: Some(40.0),
        y: Some(8.0),
        scale: Some(-0.5),
        rotate: Some(450.0),
        opacity: Some(1.3),
    };
    assert_eq!(animator.set(values), Ok(()));
    assert_native_rest(&animator);
    assert_eq!(animator.stop(), Ok(()));
    assert_eq!(animator.detach(), Ok(()));
    assert_eq!(animator.detach(), Ok(()));
    assert_native_rest(&animator);
    assert_eq!(animator.destroy(), Ok(()));
}

#[test]
fn nonfinite_inputs_do_not_change_native_detached_state() {
    let animator = create_animator().expect("native detached factory initializes");
    let invalid = AnimatorValues {
        x: Some(f64::NAN),
        y: Some(f64::INFINITY),
        scale: Some(f64::NEG_INFINITY),
        rotate: Some(f64::NAN),
        opacity: Some(f64::INFINITY),
    };
    assert_eq!(animator.set(invalid), Ok(()));
    assert_native_rest(&animator);
    assert_immediately_ready(animator.animate(invalid, AnimatorOptions { velocity: invalid }));
    assert_immediately_ready(animator.decay(invalid));
    assert_native_rest(&animator);
    assert_eq!(animator.destroy(), Ok(()));
}

#[test]
fn native_futures_are_ready_on_first_poll_without_an_executor() {
    let animator = create_animator().expect("native detached factory initializes");
    let target = AnimatorValues::default().with(AnimatorChannel::X, 300.0);
    let velocity = AnimatorValues::default().with(AnimatorChannel::X, 900.0);
    let animation = animator.animate(target, AnimatorOptions { velocity });
    let decay = animator.decay(velocity);

    // Native construction stays inactive even before the eager calls are polled.
    // Actual DOM motion and eager browser execution are separate browser contracts.
    assert_native_rest(&animator);
    assert_immediately_ready(animation);
    assert_immediately_ready(decay);
    assert_immediately_ready(
        animator.animate(AnimatorValues::default(), AnimatorOptions::default()),
    );
    assert_immediately_ready(animator.decay(AnimatorValues::default()));
    assert_native_rest(&animator);
    assert_eq!(animator.destroy(), Ok(()));
}

#[test]
fn dropping_unpolled_native_future_leaves_handle_usable() {
    let animator = create_animator().expect("native detached factory initializes");
    drop(animator.animate(
        AnimatorValues::default().with(AnimatorChannel::X, 300.0),
        AnimatorOptions::default(),
    ));
    drop(animator.decay(AnimatorValues::default().with(AnimatorChannel::X, 1200.0)));
    assert_native_rest(&animator);
    assert_eq!(animator.stop(), Ok(()));
    assert_immediately_ready(
        animator.animate(AnimatorValues::default(), AnimatorOptions::default()),
    );
    assert_eq!(animator.destroy(), Ok(()));
}

#[test]
fn clones_and_repeated_destroy_preserve_native_inactive_contract() {
    let animator = create_animator().expect("native detached factory initializes");
    let cloned = animator.clone();
    assert_native_rest(&cloned);
    assert_eq!(cloned.destroy(), Ok(()));
    assert_eq!(animator.destroy(), Ok(()));
    assert_eq!(cloned.destroy(), Ok(()));

    for handle in [&animator, &cloned] {
        assert_eq!(
            handle.set(AnimatorValues::default().with(AnimatorChannel::X, 60.0)),
            Ok(())
        );
        assert_eq!(handle.detach(), Ok(()));
        assert_eq!(handle.stop(), Ok(()));
        assert_immediately_ready(handle.animate(
            AnimatorValues::default().with(AnimatorChannel::X, 300.0),
            AnimatorOptions::default(),
        ));
        assert_immediately_ready(
            handle.decay(AnimatorValues::default().with(AnimatorChannel::X, 1200.0)),
        );
        assert_native_rest(handle);
    }
    // Native no-op behavior cannot prove shared JS object identity; the browser suite does.
}

#[test]
fn errors_are_public_standard_errors_with_explanations() {
    let errors = [
        AnimatorError::InitializationFailed,
        AnimatorError::AttachmentFailed,
        AnimatorError::OperationFailed,
    ];
    for error in errors {
        let standard_error: &dyn std::error::Error = &error;
        assert!(!standard_error.to_string().trim().is_empty());
    }
}

fn detached_factory_view() -> Element {
    let animator = use_hook(|| create_animator().expect("SSR detached factory initializes"));
    let cleanup = animator.clone();
    use_drop(move || {
        assert_eq!(cleanup.destroy(), Ok(()));
    });
    let values = animator.get().expect("SSR snapshot is available");
    assert_eq!(values, identity());
    assert_eq!(animator.get_velocity(), Ok(zero_velocity()));
    rsx! {
        div {
            style: "transform: translate({values.x}px, {values.y}px) scale({values.scale}) rotate({values.rotate}deg); opacity: {values.opacity};",
            "Detached animator"
        }
    }
}

#[test]
fn ssr_renders_caller_supplied_rest_style_without_a_dom_attachment() {
    let mut dom = VirtualDom::new(detached_factory_view);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains(
            "style=\"transform: translate(0px, 0px) scale(1) rotate(0deg); opacity: 1;\""
        ),
        "{html}"
    );
    assert!(html.contains(">Detached animator</div>"), "{html}");
}
