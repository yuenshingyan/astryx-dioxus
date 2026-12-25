use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::rc::Rc;
use std::task::{Poll, Waker};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::closure::Closure;
#[cfg(target_arch = "wasm32")]
use web_sys::Window;

pub(super) type Settlement<T> = Rc<dyn Fn(T)>;

enum State<T> {
    Waiting(Option<Waker>),
    Settled(Option<T>),
}

// The future owns the waiter and timer. Retained demo controls can neither keep
// the waiter alive nor settle it twice. None means the browser timer failed to start.
pub(super) fn wait_for<T: 'static>(
    timeout: Option<(i32, T)>,
) -> (Settlement<T>, impl Future<Output = Option<T>>) {
    let state = Rc::new(RefCell::new(State::Waiting(None)));
    let waiter = Rc::downgrade(&state);
    let settle: Settlement<T> = Rc::new(move |value| {
        if let Some(state) = waiter.upgrade() {
            let waker = {
                let mut state = state.borrow_mut();
                let State::Waiting(waker) = &mut *state else {
                    return;
                };
                let waker = waker.take();
                *state = State::Settled(Some(value));
                waker
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    let (can_wait, timer) = match timeout {
        Some((ms, value)) => {
            let settle = settle.clone();
            let timer = Timer::start(ms, move || settle(value));
            (timer.is_some(), timer)
        }
        None => (true, None),
    };
    #[cfg(not(target_arch = "wasm32"))]
    let can_wait = timeout.is_none();

    (settle, async move {
        #[cfg(target_arch = "wasm32")]
        let _timer = timer;
        if !can_wait {
            return None;
        }
        poll_fn(move |ctx| match &mut *state.borrow_mut() {
            State::Waiting(waker) => {
                if let Some(waker) = waker {
                    waker.clone_from(ctx.waker());
                } else {
                    *waker = Some(ctx.waker().clone());
                }
                Poll::Pending
            }
            State::Settled(value) => Poll::Ready(value.take()),
        })
        .await
    })
}

#[cfg(target_arch = "wasm32")]
struct Timer {
    window: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Timer {
    fn start(ms: i32, callback: impl FnOnce() + 'static) -> Option<Self> {
        let window = web_sys::window()?;
        let callback = Closure::once_aborting(callback);
        let handle = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                ms,
            )
            .ok()?;
        Some(Self {
            window,
            handle,
            _callback: callback,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Timer {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle);
    }
}
