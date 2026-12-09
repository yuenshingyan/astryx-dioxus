mod surface;

#[cfg(test)]
mod lifecycle_tests;

use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::task::Poll;

use dioxus::core::{queue_effect, spawn_forever};
use dioxus::prelude::*;

pub(in crate::table) use self::surface::InfiniteScrollSurface;

/// Reports a failed batch to the plugin without passing application errors to the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableLoadFailed;

/// Stable handle returned by [`use_table_infinite_scroll`] for `TablePlugins::infinite_scroll`.
#[derive(Clone, Copy, PartialEq)]
pub struct TableInfiniteScroll {
    state: Signal<LoadState>,
    request: Callback<()>,
    warn: Callback<AdmissionFailure>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::table) enum AdmissionFailure {
    Children,
    RowModel,
}

impl TableInfiniteScroll {
    fn invoke(self, trigger: Trigger) {
        // Guard before entering Dioxus's callback borrow, including synchronous reentry.
        if self
            .state
            .try_peek()
            .is_ok_and(|state| state.can_request(trigger))
        {
            self.request.call(());
        }
    }

    pub(in crate::table) fn diagnose(self, reason: AdmissionFailure) {
        if cfg!(debug_assertions) {
            self.warn.call(reason);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RequestPhase {
    Ready,
    Pending,
    Settled { is_successful: bool },
    Paused,
}

#[derive(Clone, Copy)]
enum Trigger {
    Manual,
    Automatic(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LoadState {
    has_more: bool,
    is_loading: bool,
    phase: RequestPhase,
    epoch: u32,
}

impl LoadState {
    fn is_busy(self) -> bool {
        self.is_loading
            || matches!(
                self.phase,
                RequestPhase::Pending | RequestPhase::Settled { .. }
            )
    }

    fn auto_epoch(self) -> Option<u32> {
        (self.has_more && !self.is_loading && self.phase == RequestPhase::Ready)
            .then_some(self.epoch)
    }

    fn can_request(self, trigger: Trigger) -> bool {
        match trigger {
            Trigger::Manual => self.has_more && !self.is_busy(),
            Trigger::Automatic(epoch) => self.auto_epoch() == Some(epoch),
        }
    }

    fn commit(mut self, has_more: bool, is_loading: bool, rendered_phase: RequestPhase) -> Self {
        if self.has_more != has_more || self.is_loading != is_loading {
            self.epoch = self.epoch.wrapping_add(1);
        }
        self.has_more = has_more;
        self.is_loading = is_loading;
        // An effect queued before settlement must not release the latch.
        if !is_loading
            && self.phase == rendered_phase
            && let RequestPhase::Settled { is_successful } = rendered_phase
        {
            self.phase = if is_successful {
                RequestPhase::Ready
            } else {
                RequestPhase::Paused
            };
        }
        self
    }
}

/// Enables manual and automatic loading for one flat data-mode Table. Pass the
/// returned handle to `TablePlugins::infinite_scroll`.
///
/// `on_load_more` returns a future that completes after caller-owned batch work.
/// Return `Err(TableLoadFailed)` when a batch fails to pause automatic requests
/// until a manual retry succeeds. Update `has_more` when the source is exhausted,
/// including on an empty terminal batch. `is_loading` need not cycle through true.
///
/// Key and remount the component owning both the hook and the Table for a new
/// dataset. The caller owns rows, cursors, errors and stale-response protection.
/// An in-flight future is not cancelled when that component unmounts.
pub fn use_table_infinite_scroll<F, L>(
    has_more: bool,
    is_loading: bool,
    on_load_more: L,
) -> TableInfiniteScroll
where
    F: Future<Output = Result<(), TableLoadFailed>> + 'static,
    L: Fn() -> F + 'static,
{
    let mut state = use_signal(|| LoadState {
        has_more,
        is_loading,
        phase: RequestPhase::Ready,
        epoch: 0,
    });
    let committed_callback = use_hook(|| Rc::new(RefCell::new(None::<L>)));
    let request = use_callback({
        let committed_callback = Rc::clone(&committed_callback);
        move |()| {
            let current = *state.peek();
            let callback = committed_callback.borrow();
            let Some(callback) = callback.as_ref() else {
                return;
            };
            state.set(LoadState {
                phase: RequestPhase::Pending,
                epoch: current.epoch.wrapping_add(1),
                ..current
            });
            match catch_unwind(AssertUnwindSafe(callback)) {
                Ok(future) => {
                    // Keep caller batch work alive across Table/owner removal. The
                    // generational signal rejects writes into a removed owner.
                    spawn_forever(async move {
                        let mut future = std::pin::pin!(future);
                        let is_successful = poll_fn(|cx| {
                            catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx)))
                                .unwrap_or(Poll::Ready(Err(TableLoadFailed)))
                        })
                        .await
                        .is_ok();
                        settle(state, is_successful);
                    });
                }
                Err(_) => settle(state, false),
            }
        }
    });
    let warned = use_hook(|| Rc::new(Cell::new([false; 2])));
    let warn = use_callback(move |reason| {
        let (index, message) = match reason {
            AdmissionFailure::Children => (0, "requires data mode; children mode does not load"),
            AdmissionFailure::RowModel => (
                1,
                "requires a flat row model; declare Flat on compatible body modifiers",
            ),
        };
        let mut seen = warned.get();
        if !seen[index] {
            seen[index] = true;
            warned.set(seen);
            #[cfg(target_arch = "wasm32")]
            {
                let eval = document::eval("console.warn(await dioxus.recv());");
                let _ = eval.send(format!("use_table_infinite_scroll: {message}"));
            }
            #[cfg(not(target_arch = "wasm32"))]
            eprintln!("use_table_infinite_scroll: {message}");
        }
    });
    let rendered_phase = state().phase;
    queue_effect(move || {
        *committed_callback.borrow_mut() = Some(on_load_more);
        let current = *state.peek();
        let next = current.commit(has_more, is_loading, rendered_phase);
        if current != next {
            state.set(next);
        }
    });
    TableInfiniteScroll {
        state,
        request,
        warn,
    }
}

fn settle(mut state: Signal<LoadState>, is_successful: bool) {
    if let Ok(mut current) = state.try_write() {
        current.phase = RequestPhase::Settled { is_successful };
    }
}

#[cfg(test)]
mod tests {
    use super::{LoadState, RequestPhase, Trigger};

    fn settled(is_successful: bool) -> LoadState {
        LoadState {
            has_more: true,
            is_loading: false,
            phase: RequestPhase::Settled { is_successful },
            epoch: 2,
        }
    }

    #[test]
    fn only_a_post_settlement_false_commit_releases_the_latch() {
        let state = settled(true);
        assert!(state.commit(true, false, RequestPhase::Pending).is_busy());
        assert!(state.commit(true, true, state.phase).is_busy());

        let ready = state.commit(true, false, state.phase);
        assert!(!ready.is_busy());
        assert!(ready.can_request(Trigger::Manual));
        assert!(ready.can_request(Trigger::Automatic(2)));
        assert!(!ready.can_request(Trigger::Automatic(1)));
    }

    #[test]
    fn exhaustion_and_controlled_updates_never_clear_a_failure_pause() {
        let state = settled(false);
        let paused = state.commit(true, false, state.phase);
        let exhausted = paused.commit(false, false, paused.phase);
        let loading = exhausted.commit(true, true, exhausted.phase);
        let available = loading.commit(true, false, loading.phase);
        assert!(!exhausted.can_request(Trigger::Manual));
        assert!(!loading.can_request(Trigger::Manual));
        assert!(available.can_request(Trigger::Manual));
        assert!(!available.can_request(Trigger::Automatic(available.epoch)));
    }
}
