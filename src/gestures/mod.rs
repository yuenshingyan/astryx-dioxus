//! Value-reporting pan gestures and their private, DOM-independent recognizer core.

mod create_pan_gesture;

#[cfg(target_arch = "wasm32")]
mod geometry;
#[cfg(target_arch = "wasm32")]
mod gesture_arena;
#[cfg(target_arch = "wasm32")]
mod gesture_host;
#[cfg(target_arch = "wasm32")]
mod gesture_recognizer;
#[cfg(target_arch = "wasm32")]
mod host_registry;
#[cfg(target_arch = "wasm32")]
mod native_scroll;
#[cfg(target_arch = "wasm32")]
mod pan_gesture_recognizer;
#[cfg(target_arch = "wasm32")]
mod recognizer_internals;
#[cfg(target_arch = "wasm32")]
mod touch_action;
#[cfg(target_arch = "wasm32")]
mod touch_action_rule;
mod types;
#[cfg(target_arch = "wasm32")]
mod velocity_tracker;

#[cfg(target_arch = "wasm32")]
pub use create_pan_gesture::create_pan_gesture;
pub use create_pan_gesture::{PanGesture, PanGestureError, PanGestureOptions};
#[cfg(target_arch = "wasm32")]
pub(crate) use gesture_host::pointer_input;
pub use types::{PanGestureAxis, PanGestureEvent, PanGestureState, Point};
#[cfg(target_arch = "wasm32")]
pub(crate) use velocity_tracker::VelocityTracker;
