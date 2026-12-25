use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Window, window};

#[derive(Default)]
struct Deadline {
    has_elapsed: bool,
    waker: Option<Waker>,
}

struct Timer {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}

pub(super) async fn wait(delay_ms: u32) {
    let Some(view) = window() else { return };
    let deadline = Rc::new(RefCell::new(Deadline::default()));
    let pending = deadline.clone();
    let callback = Closure::<dyn FnMut()>::own_aborting(move || {
        let waker = {
            let mut state = pending.borrow_mut();
            state.has_elapsed = true;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    let Ok(handle) = view.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.as_ref().unchecked_ref(),
        delay_ms as i32,
    ) else {
        return;
    };
    let _timer = Timer {
        view,
        handle,
        _callback: callback,
    };
    poll_fn(|context| {
        let mut state = deadline.borrow_mut();
        if state.has_elapsed {
            Poll::Ready(())
        } else {
            state.waker = Some(context.waker().clone());
            Poll::Pending
        }
    })
    .await;
}
