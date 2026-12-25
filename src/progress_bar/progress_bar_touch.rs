// ProgressBar owns sampling and retargeting; Motion owns its timing tables.
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProgressBarMotionMode {
    Determinate,
    Indeterminate,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
struct MotionConfig {
    percentage: f64,
    mode: ProgressBarMotionMode,
    has_marks: bool,
}

pub(super) fn use_progress_bar_touch(
    percentage: f64,
    mode: ProgressBarMotionMode,
    has_marks: bool,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    return browser::use_motion(MotionConfig {
        percentage: if percentage.is_finite() {
            percentage.clamp(0.0, 100.0)
        } else {
            0.0
        },
        mode,
        has_marks,
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (percentage, mode, has_marks);
        EventHandler::new(|_| {})
    }
}
