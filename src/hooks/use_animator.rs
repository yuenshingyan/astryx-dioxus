//! Component lifetime binding adapted from Astryx hooks/useAnimator.ts.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement};

use crate::{
    AnimatorError, AnimatorFuture, AnimatorHandle, AnimatorOptions, AnimatorSnapshot,
    AnimatorValues, create_animator,
};

enum Attachment {
    Detached,
    #[cfg(target_arch = "wasm32")]
    Attached(HtmlElement),
    Disposed,
}

struct Binding {
    animator: AnimatorHandle,
    attachment: RefCell<Attachment>,
}

impl Binding {
    fn is_disposed(&self) -> bool {
        matches!(*self.attachment.borrow(), Attachment::Disposed)
    }

    #[cfg(target_arch = "wasm32")]
    fn mount(&self, event: MountedEvent) -> Result<(), AnimatorError> {
        if self.is_disposed() {
            return Err(AnimatorError::AttachmentFailed);
        }
        let element = event
            .data()
            .downcast::<DomElement>()
            .cloned()
            .and_then(|element| element.dyn_into::<HtmlElement>().ok())
            .ok_or(AnimatorError::AttachmentFailed)?;
        // The factory owns same-node reuse, cancellation and the detached rest
        // model. Do not duplicate those rules or repaint the outgoing node here.
        self.animator.attach(Some(&element))?;
        if self.is_disposed() {
            self.animator.detach()?;
            return Err(AnimatorError::AttachmentFailed);
        }
        self.attachment.replace(Attachment::Attached(element));
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn mount(&self, _event: MountedEvent) -> Result<(), AnimatorError> {
        Err(AnimatorError::AttachmentFailed)
    }

    #[cfg(target_arch = "wasm32")]
    fn refresh(&self) -> Result<(), AnimatorError> {
        let should_detach = matches!(
            &*self.attachment.borrow(),
            Attachment::Attached(element) if !element.is_connected()
        );
        if should_detach {
            self.attachment.replace(Attachment::Detached);
            self.animator.detach()?;
        }
        Ok(())
    }

    fn release(&self) {
        if !matches!(
            self.attachment.replace(Attachment::Disposed),
            Attachment::Disposed
        ) {
            // Cleanup is not an application command and cannot return an error.
            // Detach rather than destroy: retained handles stay inert at rest.
            let _ = self.animator.detach();
        }
    }
}

/// The public animator operations with component-owned attachment and cleanup.
///
/// Bind the HTML element with [`Self::on_mounted`]. Clones share one animator;
/// obtaining a clone does not allocate another engine. No operation updates a
/// rendering signal per frame. The hook, not the caller, owns destruction, so
/// this handle intentionally has no `destroy`, `attach` or `detach` command.
#[derive(Clone)]
pub struct UseAnimator {
    binding: Rc<Binding>,
    error: Signal<Option<AnimatorError>>,
}

impl UseAnimator {
    /// Bind the element reported by Dioxus after it mounts.
    ///
    /// A repeated binding to the same node preserves running motion. Replacing
    /// the node settles outstanding calls and resets the model to rest through
    /// the factory. Non-browser or non-HTML mounted data returns an error.
    pub fn on_mounted(&self, event: MountedEvent) -> Result<(), AnimatorError> {
        if self.binding.is_disposed() {
            return Err(AnimatorError::AttachmentFailed);
        }
        let result = self.binding.mount(event);
        record_error(self.error, &result);
        result
    }

    /// Start a state-change spring immediately and return its completion future.
    /// Dropping the future removes its waiter, not the running animation.
    pub fn animate(&self, target: AnimatorValues, options: AnimatorOptions) -> AnimatorFuture {
        self.binding.animator.animate(target, options)
    }

    /// Start a momentum coast using velocities in channel units per second.
    pub fn decay(&self, velocity: AnimatorValues) -> AnimatorFuture {
        self.binding.animator.decay(velocity)
    }

    /// Set supplied finite channels, leaving omitted channels unchanged.
    pub fn set(&self, values: AnimatorValues) -> Result<(), AnimatorError> {
        self.binding.animator.set(values)
    }

    /// Read the animator's presentation values without subscribing to frames.
    pub fn get(&self) -> Result<AnimatorSnapshot, AnimatorError> {
        self.binding.animator.get()
    }

    /// Read channel velocities without subscribing to frames.
    pub fn get_velocity(&self) -> Result<AnimatorSnapshot, AnimatorError> {
        self.binding.animator.get_velocity()
    }

    /// Stop motion at its current presentation and settle outstanding calls.
    pub fn stop(&self) -> Result<(), AnimatorError> {
        self.binding.animator.stop()
    }

    /// Read an attachment or automatic-detachment error, not animation results.
    /// Reads subscribe to lifecycle error changes only, never to motion frames.
    pub fn lifecycle_error(&self) -> Option<AnimatorError> {
        if self.binding.is_disposed() {
            None
        } else {
            *self.error.read()
        }
    }
}

/// Create one stable animator for the HTML element bound after mounting.
///
/// Node replacement and unmount stop running motion and reset the model to
/// rest without repainting the outgoing element. While detached, writes do
/// nothing and animation futures resolve immediately. Retained clones remain
/// safe to read and use after unmount, but cannot attach to another element.
/// Rendering on the server creates no DOM attachment. Initialization errors
/// are returned to the caller rather than replaced with a different engine.
pub fn use_animator() -> Result<UseAnimator, AnimatorError> {
    let binding = use_hook(|| {
        create_animator().map(|animator| {
            Rc::new(Binding {
                animator,
                attachment: RefCell::new(Attachment::Detached),
            })
        })
    })?;
    let error = use_signal(|| None);
    let cleanup = binding.clone();
    use_drop(move || cleanup.release());

    #[cfg(target_arch = "wasm32")]
    {
        let committed = binding.clone();
        // Like the upstream ref owner, inspect the target after each commit,
        // including commits that remove it without mounting a replacement.
        let mut effect = use_effect(move || record_error(error, &committed.refresh()));
        effect.mark_dirty();
    }
    Ok(UseAnimator { binding, error })
}

fn record_error(mut error: Signal<Option<AnimatorError>>, result: &Result<(), AnimatorError>) {
    let next = result.as_ref().err().copied();
    if *error.peek() != next {
        error.set(next);
    }
}
