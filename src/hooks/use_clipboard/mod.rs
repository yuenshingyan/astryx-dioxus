// Adapted from Astryx useClipboard. See THIRD_PARTY_NOTICES.md.

use std::future::Future;
#[cfg(not(target_arch = "wasm32"))]
use std::future::{Ready, ready};
use std::pin::Pin;

use dioxus::prelude::{dioxus_core::Task, *};

use super::use_announce::use_announce;

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use self::browser::{start_reset_timer, start_write};

pub(crate) type ClipboardWrite = Pin<Box<dyn Future<Output = bool>>>;
pub(crate) type ClipboardReset = Pin<Box<dyn Future<Output = ()>>>;

/// Keep native clipboard operations injectable without replacing hook lifecycle logic.
pub(crate) trait ClipboardBoundary: Clone + 'static {
    fn start_write(&self, text: &str) -> ClipboardWrite;
    fn start_reset_timer(&self, delay_ms: u32) -> Option<ClipboardReset>;
}

#[derive(Clone, Copy)]
struct PlatformClipboard;

impl ClipboardBoundary for PlatformClipboard {
    fn start_write(&self, text: &str) -> ClipboardWrite {
        Box::pin(start_write(text))
    }

    fn start_reset_timer(&self, delay_ms: u32) -> Option<ClipboardReset> {
        start_reset_timer(delay_ms).map(|timer| Box::pin(timer) as ClipboardReset)
    }
}

/// Settings for [`use_clipboard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseClipboardOptions {
    /// Localized polite confirmation. Omit to make successful copies silent.
    pub announce: Option<String>,
    /// Milliseconds before the copied indication clears. Defaults to 2000.
    /// Values beyond the browser's signed 32-bit timeout limit are capped at that limit.
    pub reset_after_ms: u32,
}

impl Default for UseClipboardOptions {
    fn default() -> Self {
        Self {
            announce: None,
            reset_after_ms: 2000,
        }
    }
}

/// Reactive clipboard feedback and an asynchronous write operation.
#[derive(Clone, Copy)]
pub struct UseClipboard {
    reset: Signal<Option<Task>>,
    on_success: Callback<()>,
    start_write: Callback<String, ClipboardWrite>,
}

impl UseClipboard {
    /// True during the confirmation window following the latest successful copy.
    pub fn is_copied(&self) -> bool {
        self.reset.read().is_some()
    }

    /// Starts writing `text` immediately. Call from a click or key handler,
    /// then await the returned future to publish the result.
    ///
    /// A successful write resolves `true`, announces the configured message,
    /// and restarts the reset window. Failure resolves `false` without
    /// announcing, changing the flag, or disturbing an existing reset window.
    pub fn copy(&self, text: &str) -> impl Future<Output = bool> + use<> {
        let Self {
            reset,
            on_success,
            start_write,
        } = *self;
        let write = reset
            .try_peek()
            .ok()
            .map(|_| start_write.call(text.to_owned()));
        async move {
            let Some(write) = write else { return false };
            if !write.await {
                return false;
            }
            // A caller in a different scope can still await a write after our
            // owner unmounts. The browser result is valid, but UI feedback isn't.
            if reset.try_peek().is_ok() {
                on_success.call(());
            }
            true
        }
    }
}

/// Shares clipboard behavior across copy controls without rendering a control.
/// `anchor_id` identifies a stable element rendered by the caller so optional
/// announcements reach the page or the enclosing native modal.
///
/// A compact control can keep a ghost IconButton's tooltip set to "Copy" and
/// use [`UseClipboard::is_copied`] to switch its icon or label.
pub fn use_clipboard(anchor_id: &str, options: UseClipboardOptions) -> UseClipboard {
    use_clipboard_with_boundary(anchor_id, options, PlatformClipboard)
}

pub(crate) fn use_clipboard_with_boundary(
    anchor_id: &str,
    options: UseClipboardOptions,
    boundary: impl ClipboardBoundary,
) -> UseClipboard {
    let mut reset = use_signal(|| None::<Task>);
    let announce = use_announce(anchor_id);
    let writer = boundary.clone();
    let start_write = use_callback(move |text: String| writer.start_write(&text));
    let on_success = use_callback(move |()| {
        let previous = *reset.peek();
        if let Some(previous) = previous {
            previous.cancel();
        }

        // This callback runs in the hook owner's scope, so Dioxus drops the
        // task (and its browser timer) on unmount, even if a child called copy.
        let task = boundary
            .start_reset_timer(options.reset_after_ms)
            .map(|timer| {
                spawn(async move {
                    timer.await;
                    reset.set(None);
                })
            });
        reset.set(task);

        if let Some(message) = options
            .announce
            .as_ref()
            .filter(|message| !message.is_empty())
        {
            announce.call(message.clone());
        }
    });
    UseClipboard {
        reset,
        on_success,
        start_write,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn start_write(_text: &str) -> Ready<bool> {
    ready(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn start_reset_timer(_delay_ms: u32) -> Option<Ready<()>> {
    None
}
