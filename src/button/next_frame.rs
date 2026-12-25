use dioxus::prelude::MountedEvent;

#[cfg(target_arch = "wasm32")]
use self::browser::next_frame as next_browser_frame;

/// Await the browser paint opportunity without retaining a callback after unmount.
pub(super) async fn next_frame(event: MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    next_browser_frame(event).await;
    #[cfg(not(target_arch = "wasm32"))]
    let _ = event;
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::future::Future;
    use std::mem::replace;
    use std::pin::Pin;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};

    use dioxus::prelude::MountedEvent;
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Element, Window, window};

    enum FrameState {
        Pending(Option<Waker>),
        Complete,
    }

    struct Frame {
        view: Window,
        handle: i32,
        state: Rc<RefCell<FrameState>>,
        _callback: Closure<dyn FnMut(f64)>,
    }

    impl Frame {
        fn new(view: Window) -> Option<Self> {
            let state = Rc::new(RefCell::new(FrameState::Pending(None)));
            let completed = state.clone();
            let callback = Closure::<dyn FnMut(f64)>::own_aborting(move |_| {
                let previous = replace(&mut *completed.borrow_mut(), FrameState::Complete);
                if let FrameState::Pending(Some(waker)) = previous {
                    waker.wake();
                }
            });
            let handle = view
                .request_animation_frame(callback.as_ref().unchecked_ref())
                .ok()?;
            Some(Self {
                view,
                handle,
                state,
                _callback: callback,
            })
        }
    }

    impl Future for Frame {
        type Output = ();

        fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
            match &mut *self.state.borrow_mut() {
                FrameState::Complete => Poll::Ready(()),
                FrameState::Pending(waker) => {
                    *waker = Some(context.waker().clone());
                    Poll::Pending
                }
            }
        }
    }

    impl Drop for Frame {
        fn drop(&mut self) {
            let _ = self.view.cancel_animation_frame(self.handle);
        }
    }

    pub(super) async fn next_frame(event: MountedEvent) {
        let view = event
            .data()
            .downcast::<Element>()
            .and_then(|element| element.owner_document())
            .and_then(|document| document.default_view())
            .or_else(window);
        if let Some(frame) = view.and_then(Frame::new) {
            frame.await;
        }
    }
}
