//! Native checks of Astryx's pure motion owners. Golden values come from
//! tests/fixtures/motion-foundation/math-contract.mjs; no browser is needed.

#![cfg(not(target_arch = "wasm32"))]

use std::f64::consts::TAU;

use super::bezier::{cubic_bezier, sample};
use super::coast::{Bounds, Coast, CoastOptions, Translation, coast};
use super::decay::{decay_rest_distance, solve_decay};
use super::linear_easing::{linear_easing, sample_count};
use super::role_value::{
    RoleKind, RoleValue, RoleValueError, format_motion_role_value, is_motion_role_id,
    motion_role_variable,
};
use super::scroll_constants::{
    DELAYS_CONTENT_TOUCHES_MS, FAST_DECELERATION_RATE, NORMAL_DECELERATION_RATE,
    RUBBER_BAND_COEFFICIENT, SCROLL_TO_TOP_RATE,
};
use super::spring::{
    SETTLING_EPSILON, Spring, SpringDescription, absolute_velocity, damping_ratio_of,
    duration_bounce_of, natural_frequency, relative_velocity, response_damping_of, response_of,
    settling_duration, solve_spring, solve_spring_toward_ramp, spring_from_duration_bounce,
    spring_from_physics, spring_from_response, spring_from_ui_kit_damping_duration, to_spring,
};

#[test]
fn invalid_spring_shape_diagnostic_lists_the_accepted_forms() {
    assert_eq!(
        RoleValueError::SpringShape.to_string(),
        "a spring is {response, dampingRatio}, {duration, bounce} or {mass?, stiffness, damping}"
    );
}

fn close(actual: f64, expected: f64, digits: i32) {
    assert!(
        actual.is_finite() && (actual - expected).abs() < 0.5 * 10_f64.powi(-digits),
        "{actual} != {expected} ({digits} digits)"
    );
}

#[test]
fn spring_description_validation_and_measured_settling_duration() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(spring_from_duration_bounce(bad, 0.0).is_err());
        assert!(spring_from_response(bad, 1.0).is_err());
        assert!(spring_from_physics(Some(bad), 100.0, 1.0, false).is_err());
        assert!(spring_from_physics(None, bad, 1.0, false).is_err());
        assert!(spring_from_ui_kit_damping_duration(bad, 1.0).is_err());
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(spring_from_duration_bounce(1.0, bad).is_err());
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(spring_from_response(1.0, bad).is_err());
        assert!(spring_from_physics(None, 100.0, bad, false).is_err());
    }
    for duration in [0.15, 0.3, 0.5, 0.75, 1.2] {
        for bounce in [-0.9, -0.5, -0.1, 0.0, 0.15, 0.3, 0.6, 0.95, 1.0] {
            let spring = to_spring(SpringDescription::DurationBounce { duration, bounce }).unwrap();
            close(spring.stiffness, (TAU / duration).powi(2), 9);
            let (period, inverse_bounce) = duration_bounce_of(spring);
            close(period, duration, 9);
            close(inverse_bounce, bounce, 9);
        }
    }
    assert_eq!(spring_from_duration_bounce(0.5, 2.0).unwrap().damping, 0.0);
    for (damping, initial_velocity, expected) in [
        (5.0, 0.0, 2.854974609888761),
        (5.0, 5.0, 2.854974609888761),
        (5.0, -5.0, 2.992531378997136),
        (10.0, 0.0, 1.4727003346780927),
        (10.0, 5.0, 1.3815510557964277),
        (10.0, -5.0, 1.5350814063145797),
        (15.0, 0.0, 1.0220937981854987),
        (15.0, 5.0, 0.9637816892907282),
        (15.0, -5.0, 1.0625267085113923),
    ] {
        let spring = spring_from_physics(None, 100.0, damping, false).unwrap();
        close(
            settling_duration(spring, initial_velocity, SETTLING_EPSILON),
            expected,
            12,
        );
    }
    let measured = spring_from_ui_kit_damping_duration(1.0, 0.625).unwrap();
    close(measured.stiffness.sqrt(), (11.0335 + 10.3869) / 2.0, 9);
    let clipped = spring_from_physics(None, 100.0, 50.0, false).unwrap();
    assert_eq!(clipped.damping, 20.0);
    let physics = to_spring(SpringDescription::Physics {
        mass: Some(2.0),
        stiffness: 300.0,
        damping: 20.0,
        allow_overdamping: false,
    })
    .unwrap();
    close(natural_frequency(physics), 150_f64.sqrt(), 12);
    let (period, ratio) = response_damping_of(physics);
    close(period, TAU / 150_f64.sqrt(), 12);
    close(response_of(physics), period, 12);
    close(ratio, 20.0 / (2.0 * 600_f64.sqrt()), 12);
    let slower = physics.at_tempo(2.0);
    close(
        natural_frequency(slower) / natural_frequency(physics),
        0.5,
        12,
    );
    close(damping_ratio_of(slower), ratio, 12);
    assert_eq!(relative_velocity(100.0, 0.0, 200.0), 0.5);
    assert_eq!(relative_velocity(1.0, 5.0, 5.0), f64::INFINITY);
    assert_eq!(absolute_velocity(0.5, 0.0, 200.0), 100.0);
}

#[test]
fn spring_preserves_release_ramp_and_conservative_envelopes() {
    for ratio in [
        0.0, 0.05, 0.3, 0.5, 0.75, 0.9, 0.99, 0.999999, 1.0, 1.000001, 1.2, 2.0, 5.0,
    ] {
        for response in [0.15, 0.35, 0.5, 1.0] {
            let spring = spring_from_response(response, ratio).unwrap();
            for (from, to, velocity) in [
                (0.0, 1.0, 0.0),
                (0.0, 300.0, 0.0),
                (300.0, 0.0, -2500.0),
                (-120.0, 80.0, 4000.0),
                (50.0, 50.0, 1800.0),
            ] {
                let curve = solve_spring(spring, from, to, velocity);
                assert_eq!(curve.spring, spring);
                assert_eq!(curve.to, to);
                assert_eq!(curve.sample(0.0), (from, velocity));
                close(curve.value(0.0), from, 9);
                close(curve.velocity(0.0), velocity, 6);
                for threshold in [1.0, 0.1, 0.001] {
                    let settle = curve.settle_time(threshold);
                    if ratio == 0.0 {
                        assert_eq!(settle, f64::INFINITY);
                    } else {
                        assert!(settle.is_finite());
                        for i in 0..=400 {
                            let value = curve.value(settle + f64::from(i) / 400.0 * 3.0 * response);
                            assert!((value - to).abs() <= threshold * (1.0 + 1e-9));
                        }
                    }
                }
            }
        }
    }
    let spring = Spring::response(0.3, 1.0);
    let ramp = solve_spring_toward_ramp(spring, 0.0, 0.0, 10.0, 2.0);
    assert_eq!(ramp.spring, spring);
    close(ramp.value(0.0), 0.0, 12);
    close(ramp.velocity(0.0), 2.0, 12);
    close(ramp.lag, spring.damping * 10.0 / spring.stiffness, 12);
    close(ramp.value(5.0), 50.0 - ramp.lag, 6);
    close(ramp.velocity(5.0), 10.0, 6);
    assert_eq!(
        spring.solve(5.0, 5.0, 0.0).settle_time(f64::NAN),
        f64::INFINITY
    );
    assert_eq!(
        Spring::response(0.5, 0.0)
            .solve(5.0, 5.0, 0.0)
            .settle_time(0.001),
        0.0
    );
}

#[test]
fn momentum_reaches_edges_continuously_and_freezes_at_rest() {
    let rate = NORMAL_DECELERATION_RATE;
    let glide = solve_decay(0.0, 2000.0, rate).unwrap();
    assert_eq!(glide.rate, rate);
    close(glide.rest(), decay_rest_distance(2000.0, rate).unwrap(), 9);
    close(glide.value(60.0), glide.rest(), 6);
    close(glide.velocity(glide.time_to_speed(100.0)), 100.0, 9);
    assert_eq!(glide.time_to_speed(0.0), f64::INFINITY);
    assert_eq!(glide.time_to_reach(-1.0), None);
    assert!(glide.time_to_reach(f64::NAN).unwrap().is_nan());
    assert!(solve_decay(0.0, 1.0, f64::NAN).is_err());
    assert!(decay_rest_distance(1.0, f64::INFINITY).is_err());
    assert!(
        solve_decay(0.0, 2000.0, FAST_DECELERATION_RATE)
            .unwrap()
            .rest()
            < glide.rest()
    );
    let bounds = [
        Some(Bounds {
            min: -2000.0,
            max: 0.0,
        }),
        None,
    ];
    let [x, y] = coast(
        |axis, at| {
            assert!(matches!(axis, Translation::X));
            assert_eq!(at, Some(100.0));
            -100.0
        },
        [Some(3000.0), Some(f64::INFINITY)],
        CoastOptions {
            bounds,
            at: Some(100.0),
            ..CoastOptions::default()
        },
        |_| 0.05,
    )
    .unwrap();
    assert!(y.is_none());
    let edge = x.unwrap();
    let lambda = -1000.0 * rate.ln();
    let hit = -(-100.0 * lambda / 3000.0).ln_1p() / lambda;
    close(edge.sample(hit).0, 0.0, 6);
    close(edge.sample(hit - 1e-9).1, edge.sample(hit + 1e-9).1, 2);
    close(edge.sample(hit).1, 3000.0 - 100.0 * lambda, 9);
    assert!(edge.sample(hit + 0.06).0 > 0.0);
    assert!(!edge.is_transition());
    assert_eq!(edge.sample(edge.duration), (0.0, 0.0));
    let [past, _] = coast(
        |_, _| 60.0,
        [Some(400.0), None],
        CoastOptions {
            bounds,
            ..CoastOptions::default()
        },
        |_| 0.05,
    )
    .unwrap();
    let past = past.unwrap();
    assert!(past.is_transition());
    close(past.sample(0.0).0, 60.0, 9);
    close(past.sample(0.0).1, 400.0, 6);
    assert_eq!(past.sample(past.duration), (0.0, 0.0));
    let opacity = Coast::new(0.5, 100.0, 0.001, true);
    assert_eq!(opacity.sample(opacity.duration), (1.0, 0.0));
    assert_eq!(
        (
            DELAYS_CONTENT_TOUCHES_MS,
            RUBBER_BAND_COEFFICIENT,
            SCROLL_TO_TOP_RATE
        ),
        (150, 0.55, 0.99035)
    );
}

#[test]
fn bezier_and_sampled_css_follow_canonical_rounding() {
    let points = [0.42, 0.0, 0.58, 1.0];
    let ease = cubic_bezier(points);
    assert_eq!(
        [ease(-0.5), ease(0.0), ease(1.0), ease(1.5)],
        [0.0, 0.0, 1.0, 1.0]
    );
    close(ease(0.5), 0.5, 9);
    close(sample(points, 0.5).0, 0.5, 9);
    assert_eq!(sample_count(1000.0), 61.0);
    assert_eq!(
        linear_easing(0.0, |_| 0.123456).unwrap(),
        "linear(0.1235, 0.1235)"
    );
    assert_eq!(linear_easing(0.0, |_| -0.00005).unwrap(), "linear(0, 0)");
    assert!(linear_easing(f64::INFINITY, |_| 0.0).is_err());
    assert!(is_motion_role_id("springs.quickChange"));
    assert_eq!(
        motion_role_variable("springs.quickChange").unwrap(),
        "--motion-springs-quick-change"
    );
    assert!(motion_role_variable("springs").is_err());
    let value = RoleValue::Spring(SpringDescription::Response {
        response: 0.5,
        damping_ratio: 0.85,
    });
    assert_eq!(format_motion_role_value(value).unwrap(), "0.5s 0.15");
    assert_eq!(
        format_motion_role_value(RoleValue::Duration(250.0)).unwrap(),
        "250ms"
    );
    assert_eq!(
        format_motion_role_value(RoleValue::Curve(points)).unwrap(),
        "cubic-bezier(0.42, 0, 0.58, 1)"
    );
    assert!(format_motion_role_value(RoleValue::Curve([2.0, 0.0, 0.58, 1.0])).is_err());
    assert_eq!(
        [RoleKind::Spring, RoleKind::Duration, RoleKind::Curve].map(RoleKind::as_str),
        ["spring", "duration", "curve"]
    );
}
