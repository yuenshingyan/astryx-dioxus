use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Window, window};

use crate::tokenizer::focus::focus_without_scroll;

struct Frame {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut(f64)>,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.view.cancel_animation_frame(self.handle);
    }
}

pub(super) async fn restore_in_sheet(target_id: &str) -> bool {
    let Some(view) = window() else { return false };
    let is_ready = Rc::new(Cell::new(false));
    let waker = Rc::new(RefCell::new(None::<Waker>));
    let on_frame = (is_ready.clone(), waker.clone());
    let callback = Closure::<dyn FnMut(f64)>::own_aborting(move |_| {
        on_frame.0.set(true);
        let pending = on_frame.1.borrow_mut().take();
        if let Some(waker) = pending {
            waker.wake();
        }
    });
    let Ok(handle) = view.request_animation_frame(callback.as_ref().unchecked_ref()) else {
        return false;
    };
    let frame = Frame {
        view,
        handle,
        _callback: callback,
    };
    poll_fn(|context| {
        if is_ready.get() {
            Poll::Ready(())
        } else {
            waker.replace(Some(context.waker().clone()));
            Poll::Pending
        }
    })
    .await;
    let Some(target) = frame
        .view
        .document()
        .and_then(|doc| doc.get_element_by_id(target_id))
    else {
        return false;
    };
    focus_without_scroll(&target);
    target
        .closest("dialog")
        .ok()
        .flatten()
        .is_some_and(|dialog| dialog.has_attribute("open"))
}
