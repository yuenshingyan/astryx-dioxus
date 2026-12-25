use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Window, window};

#[derive(Default)]
struct Status {
    is_ready: bool,
    waker: Option<Waker>,
}

struct Timeout {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for Timeout {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}

pub(super) async fn wait(delay_ms: u32) -> bool {
    let Some(view) = window() else { return false };
    let state = Rc::new(RefCell::new(Status::default()));
    let pending = state.clone();
    let callback = Closure::<dyn FnMut()>::own_aborting(move || {
        let waker = {
            let mut status = pending.borrow_mut();
            status.is_ready = true;
            status.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    let Ok(handle) = view.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.as_ref().unchecked_ref(),
        delay_ms as i32,
    ) else {
        return false;
    };
    let _timer = Timeout {
        view,
        handle,
        _callback: callback,
    };
    poll_fn(|context| {
        let mut status = state.borrow_mut();
        if status.is_ready {
            Poll::Ready(true)
        } else {
            status.waker = Some(context.waker().clone());
            Poll::Pending
        }
    })
    .await
}
