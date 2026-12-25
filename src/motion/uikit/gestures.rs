// Copyright (c) Meta Platforms, Inc. and affiliates.

/// UIPanGestureRecognizer's measured per-axis begin threshold, in CSS pixels.
pub(crate) const PAN_HYSTERESIS: f64 = 10.0;
/// Weight of the newest interval in UIKit's measured pan velocity filter.
pub(crate) const VELOCITY_CURRENT_WEIGHT: f64 = 0.2;
/// A release after more than this many milliseconds without motion is stationary.
pub(crate) const VELOCITY_STILLNESS_MS: f64 = 40.0;

/// Browser-scroll movement threshold used by the DOM gesture host, in CSS pixels.
#[cfg(target_arch = "wasm32")]
pub(crate) const PRESS_SLOP: f64 = 10.0;
/// Maximum movement for retargeting a tap on a moving element, in CSS pixels.
#[cfg(target_arch = "wasm32")]
pub(crate) const TAP_ALLOWABLE_MOVEMENT: f64 = 45.0;
