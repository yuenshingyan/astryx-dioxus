// Copyright (c) Meta Platforms, Inc. and affiliates.

#[cfg(target_arch = "wasm32")]
#[path = "types/core.rs"]
mod core;
#[cfg(target_arch = "wasm32")]
pub(crate) use core::{GestureState, GestureTouch, PointerKind, TouchInput, TouchSample};

/// A displacement or velocity in viewport CSS pixels (pixels per second for velocity).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Horizontal displacement in CSS pixels, or velocity in CSS pixels per second.
    pub x: f64,
    /// Vertical displacement in CSS pixels, or velocity in CSS pixels per second.
    pub y: f64,
}

/// The axis to which a public pan is restricted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanGestureAxis {
    /// Horizontal movement. Vertical translation and velocity remain zero.
    X,
    /// Vertical movement. Horizontal translation and velocity remain zero.
    Y,
}

/// The phase reported by a pan gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanGestureState {
    /// Movement reached the claim threshold on an allowed axis.
    Began,
    /// An active drag moved.
    Changed,
    /// The final contact lifted.
    Ended,
    /// The drag lost ownership or its attachment was destroyed.
    Cancelled,
}

/// One synchronous report from a pan gesture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanGestureEvent {
    /// The current drag phase.
    pub state: PanGestureState,
    /// Movement after the travel used to claim the drag, in CSS pixels.
    pub translation: Point,
    /// Velocity in CSS pixels per second. Cancellation always reports zero.
    pub velocity: Point,
}
