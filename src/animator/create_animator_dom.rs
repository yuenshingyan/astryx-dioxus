use web_sys::HtmlElement;

use super::create_animator::{
    AnimatorError, AnimatorFuture, AnimatorOptions, AnimatorSnapshot, AnimatorValues,
};
use crate::motion::animator::browser::{CallOptions, Motion, MotionEngine};
use crate::motion::animator::{PROPERTY_COUNT, PartialValues};

#[derive(Clone, Default)]
pub(super) struct AnimatorDom {
    engine: MotionEngine,
}

impl AnimatorDom {
    pub(super) fn new() -> Result<Self, AnimatorError> {
        Ok(Self::default())
    }

    pub(super) fn animate(
        &self,
        target: AnimatorValues,
        options: AnimatorOptions,
    ) -> AnimatorFuture {
        self.start(Motion::Animate {
            targets: finite_values(target),
            velocities: finite_values(options.velocity),
            spring: None,
        })
    }

    pub(super) fn decay(&self, velocities: AnimatorValues) -> AnimatorFuture {
        self.start(Motion::Coast(finite_values(velocities)))
    }

    fn start(&self, motion: Motion) -> AnimatorFuture {
        let (future, done) = AnimatorFuture::pending();
        if self
            .engine
            .start(
                motion,
                CallOptions::default(),
                Box::new(|_| {}),
                Box::new(move |result| done(result.is_ok())),
            )
            .is_err()
        {
            return AnimatorFuture::ready(Err(AnimatorError::OperationFailed));
        }
        future
    }

    pub(super) fn set(&self, values: AnimatorValues) -> Result<(), AnimatorError> {
        self.engine
            .set(finite_values(values), true)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn get(&self, is_velocity: bool) -> Result<AnimatorSnapshot, AnimatorError> {
        let [x, y, rotate, scale, _, opacity] = self.engine.snapshot(is_velocity);
        Ok(AnimatorSnapshot {
            x,
            y,
            scale,
            rotate,
            opacity,
        })
    }

    pub(super) fn stop(&self) -> Result<(), AnimatorError> {
        self.engine
            .stop([true; PROPERTY_COUNT], None)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn destroy(&self) -> Result<(), AnimatorError> {
        self.engine
            .dispose(true)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn attach(&self, element: Option<&HtmlElement>) -> Result<(), AnimatorError> {
        self.engine
            .attach(element)
            .map_err(|_| AnimatorError::AttachmentFailed)
    }
}

fn finite_values(values: AnimatorValues) -> PartialValues {
    [
        values.x,
        values.y,
        values.rotate,
        values.scale,
        values.scale,
        values.opacity,
    ]
    .map(|value| value.filter(|value| value.is_finite()))
}
