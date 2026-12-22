use std::cell::RefCell;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
use super::create_animator_dom::AnimatorDom;

/// A channel understood by the source animator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimatorChannel {
    /// Horizontal translation, in pixels.
    X,
    /// Vertical translation, in pixels.
    Y,
    /// Uniform scale, where one is the original size.
    Scale,
    /// Clockwise rotation, in degrees.
    Rotate,
    /// Opacity.
    Opacity,
}

/// Optional channel values, or velocities in channel units per second.
///
/// Omitted channels are untouched. Nonfinite values are ignored at operation boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimatorValues {
    /// Horizontal translation or velocity.
    pub x: Option<f64>,
    /// Vertical translation or velocity.
    pub y: Option<f64>,
    /// Uniform scale or velocity.
    pub scale: Option<f64>,
    /// Rotation or velocity.
    pub rotate: Option<f64>,
    /// Opacity or velocity.
    pub opacity: Option<f64>,
}

impl AnimatorValues {
    /// Supplies one channel, retaining the other optional values.
    pub fn with(mut self, channel: AnimatorChannel, value: f64) -> Self {
        let field = match channel {
            AnimatorChannel::X => &mut self.x,
            AnimatorChannel::Y => &mut self.y,
            AnimatorChannel::Scale => &mut self.scale,
            AnimatorChannel::Rotate => &mut self.rotate,
            AnimatorChannel::Opacity => &mut self.opacity,
        };
        *field = Some(value);
        self
    }
}

/// A synchronous reading of all five channels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatorSnapshot {
    /// Horizontal translation or velocity.
    pub x: f64,
    /// Vertical translation or velocity.
    pub y: f64,
    /// Uniform scale or velocity.
    pub scale: f64,
    /// Rotation or velocity.
    pub rotate: f64,
    /// Opacity or velocity.
    pub opacity: f64,
}

impl Default for AnimatorSnapshot {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotate: 0.0,
            opacity: 1.0,
        }
    }
}

/// Options for a state-change spring animation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimatorOptions {
    /// Optional starting velocity for each channel, in units per second.
    pub velocity: AnimatorValues,
}

/// A recoverable failure at the animator's platform boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimatorError {
    /// The source animator could not be initialized.
    InitializationFailed,
    /// A caller-supplied element could not be attached or detached.
    AttachmentFailed,
    /// An animator operation could not be completed.
    OperationFailed,
}

impl Display for AnimatorError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InitializationFailed => "animator initialization failed at the platform boundary",
            Self::AttachmentFailed => "animator attachment failed at the DOM boundary",
            Self::OperationFailed => "animator operation failed at the platform boundary",
        })
    }
}

impl Error for AnimatorError {}

struct Completion {
    result: Option<Result<(), AnimatorError>>,
    waker: Option<Waker>,
}

/// Completion of an eagerly started source animation.
///
/// Arrival or takeover resolves successfully. Dropping this future clears its waiter,
/// but does not stop the animation; use [`AnimatorHandle::stop`] for that.
#[must_use = "animation starts immediately; await completion or explicitly drop the future"]
pub struct AnimatorFuture {
    completion: Rc<RefCell<Completion>>,
}

impl AnimatorFuture {
    pub(super) fn ready(result: Result<(), AnimatorError>) -> Self {
        Self {
            completion: Rc::new(RefCell::new(Completion {
                result: Some(result),
                waker: None,
            })),
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(super) fn pending() -> (Self, impl FnOnce(bool) + 'static) {
        let completion = Rc::new(RefCell::new(Completion {
            result: None,
            waker: None,
        }));
        let callback_completion = completion.clone();
        let complete = move |is_success| {
            let waker = {
                let mut state = callback_completion.borrow_mut();
                state.result = Some(if is_success {
                    Ok(())
                } else {
                    Err(AnimatorError::OperationFailed)
                });
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        };
        (Self { completion }, complete)
    }
}

impl Future for AnimatorFuture {
    type Output = Result<(), AnimatorError>;

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Self::Output> {
        // Raw waker clone/drop operations can run caller code. Do neither while
        // the completion cell is borrowed, including when replacing a waiter.
        let next = ctx.waker().clone();
        let previous = {
            let mut state = self.completion.borrow_mut();
            if let Some(result) = state.result {
                return Poll::Ready(result);
            }
            if state.waker.as_ref().is_some_and(|w| w.will_wake(&next)) {
                return Poll::Pending;
            }
            state.waker.replace(next)
        };
        drop(previous);
        Poll::Pending
    }
}

impl Drop for AnimatorFuture {
    fn drop(&mut self) {
        let previous = self.completion.borrow_mut().waker.take();
        drop(previous);
    }
}

/// A cloneable reference to one caller-owned animator, initially detached.
///
/// Clones share the actual source object. Dropping a handle does not destroy it:
/// callers must explicitly call [`Self::destroy`], including from component cleanup.
/// Native/SSR handles stay detached and all operations are inert.
#[derive(Clone)]
pub struct AnimatorHandle {
    #[cfg(target_arch = "wasm32")]
    dom: AnimatorDom,
}

/// Creates a detached standalone animator without consulting a component runtime.
///
/// On the web, the caller supplies attachment and explicit destruction. Native/SSR
/// construction needs no DOM and returns an inert identity-rest handle.
pub fn create_animator() -> Result<AnimatorHandle, AnimatorError> {
    Ok(AnimatorHandle {
        #[cfg(target_arch = "wasm32")]
        dom: AnimatorDom::new()?,
    })
}

impl AnimatorHandle {
    /// Starts a source state-change spring immediately, before the future is polled.
    pub fn animate(&self, target: AnimatorValues, options: AnimatorOptions) -> AnimatorFuture {
        #[cfg(target_arch = "wasm32")]
        return self.dom.animate(target, options);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (target, options);
            AnimatorFuture::ready(Ok(()))
        }
    }

    /// Starts a source momentum coast immediately with the supplied release velocities.
    pub fn decay(&self, velocity: AnimatorValues) -> AnimatorFuture {
        #[cfg(target_arch = "wasm32")]
        return self.dom.decay(velocity);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = velocity;
            AnimatorFuture::ready(Ok(()))
        }
    }

    /// Sets only the supplied finite channels; detached or destroyed handles are inert.
    pub fn set(&self, values: AnimatorValues) -> Result<(), AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.set(values);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = values;
            Ok(())
        }
    }

    /// Reads the source model synchronously, preserving its post-destroy snapshot semantics.
    pub fn get(&self) -> Result<AnimatorSnapshot, AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.get(false);
        #[cfg(not(target_arch = "wasm32"))]
        Ok(AnimatorSnapshot::default())
    }

    /// Reads channel velocities synchronously; native/SSR returns zero for every channel.
    pub fn get_velocity(&self) -> Result<AnimatorSnapshot, AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.get(true);
        #[cfg(not(target_arch = "wasm32"))]
        Ok(AnimatorSnapshot {
            x: 0.0,
            y: 0.0,
            scale: 0.0,
            rotate: 0.0,
            opacity: 0.0,
        })
    }

    /// Stops moving channels at their current presentation and settles pending calls.
    pub fn stop(&self) -> Result<(), AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.stop();
        #[cfg(not(target_arch = "wasm32"))]
        Ok(())
    }

    /// Explicitly releases source resources once; later operations are inert.
    pub fn destroy(&self) -> Result<(), AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.destroy();
        #[cfg(not(target_arch = "wasm32"))]
        Ok(())
    }

    /// Detaches without repainting the old element, resetting the model to source rest.
    pub fn detach(&self) -> Result<(), AnimatorError> {
        #[cfg(target_arch = "wasm32")]
        return self.dom.attach(None);
        #[cfg(not(target_arch = "wasm32"))]
        Ok(())
    }

    /// Attaches a caller-owned element, or detaches with `None`.
    ///
    /// Reattaching a previously painted node preserves the source's existing-style quirk;
    /// attachment is not a request to reset its paint. After destruction this is inert.
    #[cfg(target_arch = "wasm32")]
    pub fn attach(&self, element: Option<&HtmlElement>) -> Result<(), AnimatorError> {
        self.dom.attach(element)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::future::Future;
    use std::pin::{Pin, pin};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Wake, Waker};
    use std::thread_local;

    use super::{AnimatorError, AnimatorFuture, Completion};

    #[derive(Default)]
    struct WakeCount(AtomicUsize);

    impl Wake for WakeCount {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn pending_completion_wakes_only_the_current_waiter() {
        let (future, complete) = AnimatorFuture::pending();
        let mut future = pin!(future);
        let old = Arc::new(WakeCount::default());
        let current = Arc::new(WakeCount::default());
        let old_waker = Waker::from(old.clone());
        let current_waker = Waker::from(current.clone());
        assert_eq!(
            future.as_mut().poll(&mut Context::from_waker(&old_waker)),
            Poll::Pending
        );
        assert_eq!(
            future
                .as_mut()
                .poll(&mut Context::from_waker(&current_waker)),
            Poll::Pending
        );
        complete(true);
        assert_eq!(old.0.load(Ordering::SeqCst), 0);
        assert_eq!(current.0.load(Ordering::SeqCst), 1);
        assert_eq!(
            future
                .as_mut()
                .poll(&mut Context::from_waker(&current_waker)),
            Poll::Ready(Ok(()))
        );
    }

    #[test]
    fn dropped_future_releases_waiter_but_allows_source_completion() {
        let (mut future, complete) = AnimatorFuture::pending();
        let state = future.completion.clone();
        let counter = Arc::new(WakeCount::default());
        let waker = Waker::from(counter.clone());
        assert_eq!(
            std::pin::Pin::new(&mut future).poll(&mut Context::from_waker(&waker)),
            Poll::Pending
        );
        drop(future);
        assert!(state.borrow().waker.is_none());
        complete(true);
        assert_eq!(state.borrow().result, Some(Ok(())));
        assert_eq!(counter.0.load(Ordering::SeqCst), 0);
        assert_eq!(Rc::strong_count(&state), 1);
    }

    thread_local! {
        static WAITER_STATE: RefCell<Option<Rc<RefCell<Completion>>>> = const { RefCell::new(None) };
    }

    struct DropProbe {
        drops: Arc<AtomicUsize>,
        wakes: Arc<AtomicUsize>,
    }

    impl Wake for DropProbe {
        fn wake(self: Arc<Self>) {
            self.wakes.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl Drop for DropProbe {
        fn drop(&mut self) {
            WAITER_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    assert!(
                        state.try_borrow().is_ok(),
                        "waker dropped while completion borrowed"
                    );
                }
            });
            self.drops.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[derive(Clone, Copy)]
    enum WaiterExit {
        Replacement,
        FutureDrop,
        SourceCompletion,
    }

    #[test]
    fn all_waiter_release_paths_allow_reentrant_waker_cleanup() {
        for exit in [
            WaiterExit::Replacement,
            WaiterExit::FutureDrop,
            WaiterExit::SourceCompletion,
        ] {
            let (mut future, complete) = AnimatorFuture::pending();
            WAITER_STATE.with(|slot| *slot.borrow_mut() = Some(future.completion.clone()));
            let drops = Arc::new(AtomicUsize::new(0));
            let wakes = Arc::new(AtomicUsize::new(0));
            let expected_wakes = match exit {
                WaiterExit::SourceCompletion => 1,
                WaiterExit::Replacement | WaiterExit::FutureDrop => 0,
            };
            let waker = Waker::from(Arc::new(DropProbe {
                drops: drops.clone(),
                wakes: wakes.clone(),
            }));
            assert_eq!(
                Pin::new(&mut future).poll(&mut Context::from_waker(&waker)),
                Poll::Pending
            );
            drop(waker);
            match exit {
                WaiterExit::Replacement => {
                    assert_eq!(
                        Pin::new(&mut future).poll(&mut Context::from_waker(Waker::noop())),
                        Poll::Pending
                    );
                }
                WaiterExit::FutureDrop => drop(future),
                WaiterExit::SourceCompletion => complete(true),
            }
            assert_eq!(drops.load(Ordering::SeqCst), 1);
            assert_eq!(wakes.load(Ordering::SeqCst), expected_wakes);
            WAITER_STATE.with(|slot| *slot.borrow_mut() = None);
        }
    }

    #[test]
    fn rejected_source_completion_is_a_recoverable_error() {
        let (future, complete) = AnimatorFuture::pending();
        let mut future = pin!(future);
        complete(false);
        assert_eq!(
            future
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err(AnimatorError::OperationFailed))
        );
    }
}
