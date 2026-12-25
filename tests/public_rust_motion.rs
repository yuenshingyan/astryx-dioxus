//! Native contracts for the analytic curves used by the browser animator.

#[path = "../src/motion/bezier.rs"]
mod bezier;
#[path = "../src/motion/coast.rs"]
mod coast;
#[path = "../src/motion/decay.rs"]
mod decay;
#[path = "../src/motion/linear_easing.rs"]
mod linear_easing;
#[path = "public_rust_motion/math.rs"]
mod math;
#[path = "../src/motion/role_value.rs"]
mod role_value;
#[path = "../src/motion/uikit/scroll/constants.rs"]
pub(crate) mod scroll_constants;
#[path = "../src/motion/spring.rs"]
mod spring;

mod uikit {
    pub(crate) use super::scroll_constants as scroll;
}

use self::bezier::sample;
use self::decay::Decay;
use self::spring::Spring;

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn critical_spring_uses_release_velocity_and_theme_tempo() {
    let spring = Spring::response(0.55, 1.0);
    let curve = spring.solve(12.0, 300.0, -90.0);
    let slower = spring.at_tempo(2.0).solve(12.0, 300.0, -45.0);
    assert_eq!(curve.sample(0.0), (12.0, -90.0));
    let t = 0.12;
    let omega = std::f64::consts::TAU / 0.55;
    let b = -90.0 + omega * (12.0 - 300.0);
    let (value, velocity) = curve.sample(t);
    close(value, 300.0 + (-288.0 + b * t) * (-omega * t).exp(), 1e-9);
    close(velocity, (-90.0 - omega * b * t) * (-omega * t).exp(), 1e-9);
    let (slow_value, slow_velocity) = slower.sample(2.0 * t);
    close(slow_value, value, 1e-9);
    close(slow_velocity, velocity / 2.0, 1e-9);
    close(
        slower.settle_time(0.05),
        2.0 * curve.settle_time(0.05),
        1e-9,
    );
}

#[test]
fn settle_time_bounds_underdamped_and_overdamped_tails() {
    for ratio in [0.55, 1.0, 2.0] {
        let curve = Spring::response(0.55, ratio).solve(-20.0, 10.0, 200.0);
        let settles = curve.settle_time(0.05);
        assert!(settles.is_finite() && settles > 0.0);
        for step in 0..20 {
            close(curve.sample(settles + f64::from(step) * 0.05).0, 10.0, 0.05);
        }
    }
    assert!(
        Spring::response(0.55, 0.0)
            .solve(0.0, 1.0, 0.0)
            .settle_time(0.05)
            .is_infinite()
    );
}

#[test]
fn coast_keeps_signed_momentum_and_can_find_an_opacity_edge() {
    let glide = Decay::new(0.62, -1.6, 0.998);
    let lambda = -1000.0 * 0.998_f64.ln();
    close(glide.rest(), 0.62 - 1.6 / lambda, 1e-12);
    assert!(glide.rest() < 0.0);
    let edge = glide
        .time_to_reach(0.0)
        .expect("coast crosses opacity zero");
    let (value, velocity) = glide.sample(edge);
    close(value, 0.0, 1e-12);
    assert!(velocity < 0.0);
    assert_eq!(glide.time_to_reach(1.0), None);
    let t = glide.settle_time(0.0001);
    close(glide.sample(t).0, glide.rest() + 0.0001, 1e-12);
}

#[test]
fn uikit_move_curve_has_symmetric_timing_and_stationary_endpoints() {
    let curve = [0.42, 0.0, 0.58, 1.0];
    assert_eq!(sample(curve, 0.0), (0.0, 0.0));
    assert_eq!(sample(curve, 1.0), (1.0, 0.0));
    let (early, speed) = sample(curve, 0.2);
    let (late, late_speed) = sample(curve, 0.8);
    assert!(early < 0.2 && late > 0.8);
    close(early + late, 1.0, 1e-8);
    close(speed, late_speed, 1e-8);
}
