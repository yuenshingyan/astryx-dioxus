//! The WWDC18 discrete-scroll projection used by a held Resizable release.

use super::uikit::scroll::NORMAL_DECELERATION_RATE;

pub(crate) fn project(position: f64, velocity: f64) -> f64 {
    position + (velocity / 1000.0) * NORMAL_DECELERATION_RATE / (1.0 - NORMAL_DECELERATION_RATE)
}

#[cfg(test)]
mod tests {
    use super::project;

    #[test]
    fn stationary_projection_preserves_the_position() {
        assert_eq!(project(45.0, 0.0), 45.0);
    }

    #[test]
    fn closing_velocity_can_project_a_held_pane_below_its_threshold() {
        assert!(project(45.0, -20.0) < 40.0);
        assert!(project(45.0, 20.0) > 45.0);
    }
}
