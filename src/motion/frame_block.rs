//! Motion calls made on the same document clock before the next microtask
//! share a sample origin, including calls across different animators.

use std::cell::RefCell;

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::Window;

pub(crate) const LATE_START_MS: f64 = 34.0;
const LATE_START_SECONDS: f64 = LATE_START_MS / 1000.0;

thread_local! {
    static OPEN_CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    static FRAME_READS: RefCell<Vec<FrameRead>> = const { RefCell::new(Vec::new()) };
}

struct Call {
    view: Window,
    time: f64,
}

struct FrameRead {
    view: Window,
    frame: f64,
    time: f64,
}

pub(crate) fn frame_time(view: &Window, frame: f64, read_now: impl FnOnce() -> f64) -> f64 {
    if let Some(time) = FRAME_READS.with_borrow(|reads| {
        reads
            .iter()
            .find(|read| read.view == *view && read.frame == frame)
            .map(|read| read.time)
    }) {
        return time;
    }
    let time = read_now();
    FRAME_READS.with_borrow_mut(|reads| {
        reads.push(FrameRead {
            view: view.clone(),
            frame,
            time,
        })
    });
    let window = view.clone();
    let clear = Closure::once_into_js(move || {
        FRAME_READS.with_borrow_mut(|reads| {
            reads.retain(|read| read.view != window || read.frame != frame)
        });
    });
    if view
        .set_timeout_with_callback_and_timeout_and_arguments_0(clear.unchecked_ref(), 0)
        .is_err()
    {
        FRAME_READS.with_borrow_mut(|reads| {
            reads.retain(|read| read.view != *view || read.frame != frame)
        });
    }
    time
}

pub(crate) fn call_time(view: Option<Window>, time: f64) -> f64 {
    let Some(view) = view else {
        return time;
    };
    let did_share = OPEN_CALLS.with_borrow_mut(|calls| {
        if let Some(call) = calls.iter_mut().find(|call| call.view == view) {
            if (0.0..=LATE_START_SECONDS).contains(&(time - call.time)) {
                return Some(call.time);
            }
            call.time = time;
            return Some(time);
        }
        calls.push(Call {
            view: view.clone(),
            time,
        });
        None
    });
    if let Some(shared) = did_share {
        return shared;
    }
    let queued = view.clone();
    let close = Closure::<dyn FnMut()>::once_aborting(move || {
        OPEN_CALLS.with_borrow_mut(|calls| calls.retain(|call| call.view != queued));
    })
    .into_js_value();
    view.queue_microtask(close.unchecked_ref());
    time
}
