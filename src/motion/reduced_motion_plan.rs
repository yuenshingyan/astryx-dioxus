//! Plans where travel may land without becoming visible under reduced motion.

use super::animator::{PartialValues, Property, Values};
use super::uikit::timing::REDUCED_MOTION_CROSS_FADE_MS;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reduction {
    Off,
    Instant,
    CrossFade,
}

pub(crate) const CROSS_FADE_SECONDS: f64 = REDUCED_MOTION_CROSS_FADE_MS / 1000.0;
pub(crate) const TRAVEL_PROPERTIES: [Property; 5] = [
    Property::X,
    Property::Y,
    Property::Rotate,
    Property::ScaleX,
    Property::ScaleY,
];
const OPACITY: usize = Property::Opacity as usize;
const SAME_OPACITY: f64 = 1e-6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CrossfadeRole {
    Entrance,
    Exit,
}

pub(crate) struct ReducedMotionView {
    pub(crate) values: Values,
    pub(crate) opacity_heading: f64,
    pub(crate) own_opacity: f64,
    pub(crate) writes_own_opacity: bool,
    pub(crate) borrowed_opacity: Option<f64>,
    pub(crate) has_opacity_curve: bool,
    pub(crate) resting_opacity: f64,
    pub(crate) has_pending_landing: bool,
    pub(crate) has_waiting_dip: bool,
}

pub(crate) struct OpacityFade {
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) duration: f64,
}

pub(crate) struct FadeIn {
    pub(crate) to: f64,
    pub(crate) duration: f64,
    pub(crate) is_borrowed: bool,
}

pub(crate) struct Landing {
    pub(crate) delay: f64,
    pub(crate) values: PartialValues,
    pub(crate) fade_in: Option<FadeIn>,
    pub(crate) restore: Option<f64>,
    pub(crate) restore_is_borrowed: bool,
}

#[derive(Default)]
pub(crate) struct ReducedMotionPlan {
    pub(crate) at_once: PartialValues,
    pub(crate) holds: PartialValues,
    pub(crate) opacity_fade: Option<OpacityFade>,
    pub(crate) landing: Option<Landing>,
    pub(crate) borrowed: Option<f64>,
    pub(crate) joins: bool,
}

pub(crate) fn plan_reduced_motion(
    view: &ReducedMotionView,
    targets: PartialValues,
    should_fade: bool,
    role: Option<CrossfadeRole>,
) -> ReducedMotionPlan {
    if !should_fade {
        return ReducedMotionPlan {
            at_once: targets,
            ..Default::default()
        };
    }
    let mut plan = ReducedMotionPlan {
        at_once: targets,
        ..Default::default()
    };
    plan.at_once[OPACITY] = None;
    let mut travel = plan.at_once;
    for property in TRAVEL_PROPERTIES {
        let i = property.index();
        travel[i] = travel[i].filter(|to| (*to - view.values[i]).abs() > 1e-9);
    }
    let has_travel = travel.iter().any(Option::is_some);
    let carries = has_travel || view.has_pending_landing;
    let is_named = targets[OPACITY].is_some();
    let opacity_now = view.values[OPACITY];
    let opacity_to = targets[OPACITY].unwrap_or(view.opacity_heading);
    let mut is_entering = is_named && opacity_to > opacity_now + SAME_OPACITY;
    let mut is_leaving = is_named && opacity_to < opacity_now - SAME_OPACITY;
    let mut from = opacity_now;
    let mut to = opacity_to;
    let mut restore = None;
    let role_borrow = (role.is_some()
        && !is_named
        && view.borrowed_opacity.is_none()
        && !view.has_opacity_curve
        && view.resting_opacity == 1.0
        && !view.writes_own_opacity)
        .then_some(view.own_opacity);
    if !is_entering && !is_leaving {
        match role {
            Some(CrossfadeRole::Entrance) => {
                is_entering = true;
                from = if view.has_opacity_curve {
                    opacity_now
                } else {
                    0.0
                };
                to = role_borrow.unwrap_or(opacity_to);
            }
            Some(CrossfadeRole::Exit) => {
                is_leaving = true;
                from = role_borrow.unwrap_or(opacity_now);
                to = 0.0;
                restore = Some(role_borrow.unwrap_or(opacity_to));
            }
            None => {}
        }
    }
    if is_named
        && view.has_waiting_dip
        && !plan.at_once.iter().any(Option::is_some)
        && (opacity_to - view.opacity_heading).abs() < SAME_OPACITY
    {
        return ReducedMotionPlan {
            joins: true,
            ..Default::default()
        };
    }

    let fade = |from, to, duration| Some(OpacityFade { from, to, duration });
    let lands_later = |plan: &mut ReducedMotionPlan, delay, fade_in| {
        for property in TRAVEL_PROPERTIES {
            let i = property.index();
            if travel[i].is_some() {
                plan.holds[i] = Some(view.values[i]);
            }
        }
        plan.landing = Some(Landing {
            delay,
            values: travel,
            fade_in,
            restore,
            restore_is_borrowed: role_borrow.is_some() && restore.is_some(),
        });
    };
    if is_entering && !view.has_pending_landing && (!carries || from <= SAME_OPACITY) {
        plan.opacity_fade = fade(from, to, CROSS_FADE_SECONDS);
        plan.borrowed = role_borrow;
    } else if is_leaving && (!carries || to <= SAME_OPACITY) {
        plan.opacity_fade = fade(from, to, CROSS_FADE_SECONDS);
        if carries || restore.is_some() {
            lands_later(&mut plan, CROSS_FADE_SECONDS, None);
        }
    } else if carries {
        let owns_opacity = is_named
            || (view.borrowed_opacity.is_none()
                && (view.has_opacity_curve
                    || view.resting_opacity != 1.0
                    || view.writes_own_opacity));
        let borrowed = if owns_opacity {
            None
        } else {
            Some(view.borrowed_opacity.unwrap_or(view.own_opacity))
        };
        if borrowed.is_some_and(|value| value <= SAME_OPACITY) {
            return plan;
        }
        let half = CROSS_FADE_SECONDS / 2.0;
        let from = if view.has_opacity_curve {
            opacity_now
        } else {
            borrowed.unwrap_or(opacity_now)
        };
        plan.opacity_fade = fade(from, 0.0, half);
        lands_later(
            &mut plan,
            half,
            Some(FadeIn {
                to: borrowed.unwrap_or(opacity_to),
                duration: half,
                is_borrowed: borrowed.is_some(),
            }),
        );
        plan.borrowed = borrowed;
    } else {
        plan.at_once[OPACITY] = targets[OPACITY];
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::{
        CROSS_FADE_SECONDS, CrossfadeRole, OPACITY, ReducedMotionView, plan_reduced_motion,
    };
    use crate::motion::animator::{Property, REST};

    fn view() -> ReducedMotionView {
        ReducedMotionView {
            values: REST,
            opacity_heading: 1.0,
            own_opacity: 0.4,
            writes_own_opacity: false,
            borrowed_opacity: None,
            has_opacity_curve: false,
            resting_opacity: 1.0,
            has_pending_landing: false,
            has_waiting_dip: false,
        }
    }

    #[test]
    fn travel_borrows_stylesheet_opacity_without_owning_it_after_the_dip() {
        let mut targets = [None; REST.len()];
        let x = Property::X.index();
        targets[x] = Some(100.0);
        let plan = plan_reduced_motion(&view(), targets, true, None);
        let fade = plan.opacity_fade.unwrap();
        let landing = plan.landing.unwrap();
        let fade_in = landing.fade_in.unwrap();
        assert_eq!(plan.borrowed, Some(0.4));
        assert_eq!(plan.holds[x], Some(0.0));
        assert_eq!(landing.values[x], Some(100.0));
        assert_eq!((fade.from, fade.to), (0.4, 0.0));
        assert_eq!(fade.duration, CROSS_FADE_SECONDS / 2.0);
        assert_eq!(landing.delay, fade.duration);
        assert_eq!(fade_in.to, 0.4);
        assert!(fade_in.is_borrowed);
    }

    #[test]
    fn exit_by_role_holds_travel_until_transparent_then_restores_borrow() {
        let mut targets = [None; REST.len()];
        targets[Property::Y.index()] = Some(40.0);
        let plan = plan_reduced_motion(&view(), targets, true, Some(CrossfadeRole::Exit));
        let fade = plan.opacity_fade.unwrap();
        let landing = plan.landing.unwrap();
        assert_eq!((fade.from, fade.to), (0.4, 0.0));
        assert_eq!(landing.delay, CROSS_FADE_SECONDS);
        assert_eq!(landing.restore, Some(0.4));
        assert!(landing.restore_is_borrowed);
        assert!(landing.fade_in.is_none());
    }

    #[test]
    fn overlapping_travel_keeps_the_original_borrow_and_opens_at_the_visible_opacity() {
        let mut view = view();
        view.values[OPACITY] = 0.2;
        view.borrowed_opacity = Some(0.4);
        view.has_opacity_curve = true;
        view.has_pending_landing = true;
        view.has_waiting_dip = true;
        view.writes_own_opacity = true;
        let mut targets = [None; REST.len()];
        targets[Property::ScaleX.index()] = Some(1.2);
        let plan = plan_reduced_motion(&view, targets, true, None);
        let fade = plan.opacity_fade.unwrap();
        let landing = plan.landing.unwrap();
        let fade_in = landing.fade_in.unwrap();
        assert_eq!(plan.borrowed, Some(0.4));
        assert_eq!((fade.from, fade.to), (0.2, 0.0));
        assert_eq!(fade_in.to, 0.4);
        assert!(fade_in.is_borrowed);
    }

    #[test]
    fn an_owned_inline_identity_does_not_borrow_stylesheet_opacity() {
        let mut view = view();
        view.writes_own_opacity = true;
        let mut targets = [None; REST.len()];
        targets[Property::X.index()] = Some(100.0);
        let plan = plan_reduced_motion(&view, targets, true, None);
        assert_eq!(plan.borrowed, None);
        let fade = plan.opacity_fade.unwrap();
        assert_eq!((fade.from, fade.to), (1.0, 0.0));
        let fade_in = plan.landing.unwrap().fade_in.unwrap();
        assert_eq!(fade_in.to, 1.0);
        assert!(!fade_in.is_borrowed);
    }

    #[test]
    fn an_invisible_borrow_lands_without_starting_an_opacity_owner() {
        let mut view = view();
        view.own_opacity = 0.0;
        let mut targets = [None; REST.len()];
        targets[Property::Y.index()] = Some(40.0);
        let plan = plan_reduced_motion(&view, targets, true, None);
        assert_eq!(plan.at_once[Property::Y.index()], Some(40.0));
        assert_eq!(plan.borrowed, None);
        assert!(plan.opacity_fade.is_none());
        assert!(plan.landing.is_none());
        assert!(plan.holds.iter().all(Option::is_none));
    }

    #[test]
    fn named_opacity_takes_the_return_from_the_stylesheet() {
        let mut view = view();
        view.values[OPACITY] = 0.2;
        view.borrowed_opacity = Some(0.4);
        view.has_opacity_curve = true;
        view.has_pending_landing = true;
        view.has_waiting_dip = true;
        let mut targets = [None; REST.len()];
        targets[OPACITY] = Some(0.8);
        let plan = plan_reduced_motion(&view, targets, true, None);
        assert!(!plan.joins);
        assert_eq!(plan.borrowed, None);
        let landing = plan.landing.unwrap();
        let fade_in = landing.fade_in.unwrap();
        assert_eq!(fade_in.to, 0.8);
        assert!(!fade_in.is_borrowed);
    }

    #[test]
    fn entrance_catching_a_pending_exit_lands_under_a_dip() {
        let mut view = view();
        view.values[OPACITY] = 0.1;
        view.opacity_heading = 0.4;
        view.has_opacity_curve = true;
        view.has_pending_landing = true;
        let plan = plan_reduced_motion(
            &view,
            [None; REST.len()],
            true,
            Some(CrossfadeRole::Entrance),
        );
        let fade = plan.opacity_fade.unwrap();
        let landing = plan.landing.unwrap();
        assert_eq!((fade.from, fade.to), (0.1, 0.0));
        assert_eq!(landing.fade_in.unwrap().to, 0.4);
        assert_eq!(landing.delay, CROSS_FADE_SECONDS / 2.0);
    }

    #[test]
    fn naming_only_the_waiting_dips_heading_joins_it() {
        let mut view = view();
        view.has_pending_landing = true;
        view.has_waiting_dip = true;
        let mut targets = [None; REST.len()];
        targets[OPACITY] = Some(1.0);
        assert!(plan_reduced_motion(&view, targets, true, None).joins);
        targets[Property::X.index()] = Some(0.0);
        assert!(!plan_reduced_motion(&view, targets, true, None).joins);
    }
}
