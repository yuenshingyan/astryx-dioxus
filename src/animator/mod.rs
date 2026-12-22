//! Caller-owned, standalone access to the source-backed animator.

mod create_animator;
#[cfg(target_arch = "wasm32")]
mod create_animator_dom;

pub use create_animator::{
    AnimatorChannel, AnimatorError, AnimatorFuture, AnimatorHandle, AnimatorOptions,
    AnimatorSnapshot, AnimatorValues, create_animator,
};
