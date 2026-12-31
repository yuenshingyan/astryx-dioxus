//! Commit-time attachment and silent release for the public pan hook.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::Element;

use crate::{PanGesture, PanGestureError, PanGestureEvent, PanGestureOptions, create_pan_gesture};

struct Lease {
    is_forwarding: Rc<Cell<bool>>,
    gesture: PanGesture,
}

impl Lease {
    fn release(self) -> Result<(), PanGestureError> {
        self.is_forwarding.set(false);
        self.gesture.destroy()
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.is_forwarding.set(false);
    }
}

struct Attachment {
    element: Option<Element>,
    options: PanGestureOptions,
    lease: Option<Lease>,
}

#[derive(Clone)]
pub(super) struct Controller {
    attachment: Rc<RefCell<Attachment>>,
    on_pan: Rc<Cell<EventHandler<PanGestureEvent>>>,
}

impl Controller {
    pub(super) fn new(options: PanGestureOptions, on_pan: EventHandler<PanGestureEvent>) -> Self {
        Self {
            attachment: Rc::new(RefCell::new(Attachment {
                element: None,
                options,
                lease: None,
            })),
            on_pan: Rc::new(Cell::new(on_pan)),
        }
    }

    pub(super) fn mount(
        &self,
        event: MountedEvent,
        options: PanGestureOptions,
        on_pan: EventHandler<PanGestureEvent>,
    ) -> Result<(), PanGestureError> {
        let element = event
            .data()
            .downcast::<Element>()
            .cloned()
            .ok_or(PanGestureError::InvalidTarget)?;
        self.update(Some(element), options, on_pan)
    }

    pub(super) fn configure(
        &self,
        options: PanGestureOptions,
        on_pan: EventHandler<PanGestureEvent>,
    ) -> Result<(), PanGestureError> {
        let element = self
            .attachment
            .borrow()
            .element
            .clone()
            .filter(|element| element.is_connected());
        self.update(element, options, on_pan)
    }

    fn update(
        &self,
        element: Option<Element>,
        options: PanGestureOptions,
        on_pan: EventHandler<PanGestureEvent>,
    ) -> Result<(), PanGestureError> {
        self.on_pan.set(on_pan);
        let outgoing = {
            let mut attachment = self.attachment.borrow_mut();
            if attachment.element == element
                && attachment.options == options
                && (element.is_none() || attachment.lease.is_some())
            {
                return Ok(());
            }
            attachment.element = element.clone();
            attachment.options = options;
            attachment.lease.take()
        };
        // No attachment borrow spans destruction: cancelling the factory is
        // synchronous. The outgoing callback must not reach application code.
        if let Some(outgoing) = outgoing {
            outgoing.release()?;
        }
        if let Some(element) = element {
            let is_forwarding = Rc::new(Cell::new(true));
            let forwarding = is_forwarding.clone();
            let callback = self.on_pan.clone();
            let target = element.clone();
            let gesture = create_pan_gesture(&element, options, move |event| {
                if forwarding.get() && target.is_connected() {
                    callback.get().call(event);
                }
            })?;
            self.attachment.borrow_mut().lease = Some(Lease {
                is_forwarding,
                gesture,
            });
        }
        Ok(())
    }

    pub(super) fn detach(&self) {
        let outgoing = {
            let mut attachment = self.attachment.borrow_mut();
            attachment.element = None;
            attachment.lease.take()
        };
        if let Some(outgoing) = outgoing {
            // Scope destruction cannot return a recoverable resource error.
            let _ = outgoing.release();
        }
    }
}
