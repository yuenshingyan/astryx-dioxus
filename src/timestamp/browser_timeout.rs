use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use wasm_bindgen::{JsCast, closure::ScopedClosure};
use web_sys::Window;

#[derive(Default)]
struct TimeoutState {
    has_elapsed: Cell<bool>,
    waker: RefCell<Option<Waker>>,
}

pub(super) struct BrowserTimeout {
    window: Window,
    handle: i32,
    state: Rc<TimeoutState>,
    _callback: ScopedClosure<'static, dyn FnMut()>,
}

impl BrowserTimeout {
    pub(super) fn new(window: &Window, delay_ms: i32) -> Option<Self> {
        let state = Rc::new(TimeoutState::default());
        let timer_state = Rc::clone(&state);
        let callback = ScopedClosure::<dyn FnMut()>::once_aborting(move || {
            timer_state.has_elapsed.set(true);
            let waker = timer_state.waker.take();
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        let handle = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay_ms,
            )
            .ok()?;
        Some(Self {
            window: window.clone(),
            handle,
            state,
            _callback: callback,
        })
    }

    pub(super) async fn wait(self) {
        poll_fn(|cx| {
            if self.state.has_elapsed.get() {
                Poll::Ready(())
            } else {
                self.state.waker.replace(Some(cx.waker().clone()));
                Poll::Pending
            }
        })
        .await;
    }
}

impl Drop for BrowserTimeout {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle);
    }
}
