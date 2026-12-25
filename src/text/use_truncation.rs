// Adapted from Meta Astryx Text/useTruncation.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::Measurement;

/// Browser overflow measurement, independent of tooltip presentation.
///
/// Attach `onmounted` to the root carrying `data-astryx-truncation-id` equal
/// to the hook's `id`. Compose it with any caller mounted handler. Measurement
/// waits for the shared ResizeObserver's first layout notification, then follows
/// resize and content changes. Zero lines installs no observers.
#[derive(Clone, Copy)]
pub struct Truncation {
    /// Native mount adapter, replacing the upstream callback ref.
    pub onmounted: EventHandler<MountedEvent>,
    /// Whether the last clamped measurement overflowed.
    pub is_truncated: ReadSignal<bool>,
    /// Full `textContent` from the last measurement, including rich descendants.
    pub full_text: ReadSignal<String>,
}

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub(super) use self::browser::answer;

/// Detects overflow for Text, Heading and caller-owned advanced text surfaces.
///
/// `id` must identify one mounted root through `data-astryx-truncation-id`.
/// With `is_expanded`, retain the last clamped answer without measuring the
/// expanded content. Replacing the expanded root discards that answer when
/// clamped again. This hook never changes styles, adds a tab stop, or creates
/// a tooltip. The shared browser subscriptions are released on drop.
pub fn use_truncation(id: String, max_lines: u32, is_expanded: bool) -> Truncation {
    use_truncation_measurement(id, max_lines, is_expanded).0
}

pub(super) fn use_truncation_measurement(
    id: String,
    max_lines: u32,
    is_expanded: bool,
) -> (Truncation, ReadSignal<bool>) {
    let is_truncated = use_signal(|| false);
    let full_text = use_signal(String::new);
    let is_plain_overflow = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let onmounted = {
        let measurement =
            use_hook(move || Rc::new(Measurement::new(is_truncated, full_text, is_plain_overflow)));
        let mut is_mounted = use_signal(|| false);
        let config = (id, max_lines, is_expanded);
        let mounted_measurement = measurement.clone();
        use_effect(use_reactive(
            &config,
            move |(id, max_lines, is_expanded)| {
                if is_mounted() {
                    measurement.attach(&id, max_lines, is_expanded);
                }
            },
        ));
        EventHandler::new(move |_| {
            mounted_measurement.attach(&config.0, config.1, config.2);
            is_mounted.set(true);
        })
    };
    #[cfg(not(target_arch = "wasm32"))]
    let onmounted = {
        let _ = (id, max_lines, is_expanded);
        EventHandler::new(|_| {})
    };
    (
        Truncation {
            onmounted,
            is_truncated: is_truncated.into(),
            full_text: full_text.into(),
        },
        is_plain_overflow.into(),
    )
}
