//! Public value-reporting pan factory, adapted from the pinned Astryx owner.

use std::cell::RefCell;
use std::error::Error;
use std::fmt::{Display, Formatter};
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

#[cfg(target_arch = "wasm32")]
use super::gesture_host::GestureHost;
use super::types::PanGestureAxis;
#[cfg(target_arch = "wasm32")]
use super::types::PanGestureEvent;
#[cfg(target_arch = "wasm32")]
use crate::utils::node_type::is_element;

/// Options for a pan that reports movement in viewport CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanGestureOptions {
    /// Restrict movement to this axis. `None` reports both axes.
    pub axis: Option<PanGestureAxis>,
}

/// A failure to attach a pan to its browser document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PanGestureError {
    /// The supplied browser value is not a DOM element.
    InvalidTarget,
    /// The target has no owner document.
    MissingDocument,
    /// The owner document has no browser window.
    MissingWindow,
    /// The browser could not register or remove the gesture's resources.
    BrowserOperation(String),
}

impl Display for PanGestureError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTarget => {
                formatter.write_str("cannot attach a pan: the target is not a DOM element")
            }
            Self::MissingDocument => {
                formatter.write_str("cannot attach a pan: the target has no owner document")
            }
            Self::MissingWindow => {
                formatter.write_str("cannot attach a pan: the owner document has no browser window")
            }
            Self::BrowserOperation(reason) => {
                write!(formatter, "cannot update pan resources: {reason}")
            }
        }
    }
}

impl Error for PanGestureError {}

/// Report a drag on an element without exposing its recognizer.
///
/// Mouse, pen and touch input share the same reports. The pan claims movement at
/// the pinned UIKit threshold of 10 CSS pixels. It manages the target's touch
/// action and restores its changes when the returned handle is destroyed.
/// This browser attachment API is available on WebAssembly targets. Importing
/// the module does not access the DOM. Attachment starts in this call.
#[cfg(target_arch = "wasm32")]
pub fn create_pan_gesture(
    element: &Element,
    options: PanGestureOptions,
    on_pan: impl Fn(PanGestureEvent) + 'static,
) -> Result<PanGesture, PanGestureError> {
    if !is_element(element.as_ref()) {
        return Err(PanGestureError::InvalidTarget);
    }
    let document = element
        .owner_document()
        .ok_or(PanGestureError::MissingDocument)?;
    if document.default_view().is_none() {
        return Err(PanGestureError::MissingWindow);
    }
    let attachment =
        GestureHost::attach(element, options.axis, Rc::new(on_pan)).map_err(browser_error)?;
    Ok(PanGesture::new(move || {
        attachment.detach().map_err(browser_error)
    }))
}

#[cfg(target_arch = "wasm32")]
fn browser_error(error: JsValue) -> PanGestureError {
    PanGestureError::BrowserOperation(error.as_string().unwrap_or_else(|| format!("{error:?}")))
}

type DetachPan = Box<dyn FnOnce() -> Result<(), PanGestureError>>;

/// Owns a pan attachment. Drop or destroy it to remove its listeners.
///
/// Destroying an active drag emits one cancelled report. Later destruction does
/// nothing. The handle does not expose the recognizer or application state.
#[must_use = "retain this handle while the pan should remain attached"]
pub struct PanGesture {
    detach: RefCell<Option<DetachPan>>,
}

impl PanGesture {
    #[cfg(target_arch = "wasm32")]
    fn new(detach: impl FnOnce() -> Result<(), PanGestureError> + 'static) -> Self {
        Self {
            detach: RefCell::new(Some(Box::new(detach))),
        }
    }

    /// Remove the attachment and cancel an active drag at most once.
    pub fn destroy(&self) -> Result<(), PanGestureError> {
        // Cancellation can call the listener, which may destroy this same handle.
        let detach = self.detach.borrow_mut().take();
        detach.map_or(Ok(()), |detach| detach())
    }
}

impl Drop for PanGesture {
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::{Rc, Weak};

    use super::{PanGesture, PanGestureError};

    #[test]
    fn destroy_and_drop_release_the_attachment_once() {
        let releases = Rc::new(Cell::new(0));
        let observed = releases.clone();
        let gesture = PanGesture {
            detach: RefCell::new(Some(Box::new(move || {
                observed.set(observed.get() + 1);
                Ok(())
            }))),
        };
        assert_eq!(gesture.destroy(), Ok(()));
        assert_eq!(gesture.destroy(), Ok(()));
        drop(gesture);
        assert_eq!(releases.get(), 1);
    }

    #[test]
    fn cancellation_can_destroy_the_same_handle() {
        let releases = Rc::new(Cell::new(0));
        let observed = releases.clone();
        let gesture: Rc<PanGesture> = Rc::new_cyclic(|weak: &Weak<PanGesture>| {
            let weak = weak.clone();
            PanGesture {
                detach: RefCell::new(Some(Box::new(move || {
                    observed.set(observed.get() + 1);
                    if let Some(gesture) = weak.upgrade() {
                        gesture.destroy()?;
                    }
                    Ok(())
                }))),
            }
        });
        assert_eq!(gesture.destroy(), Ok(()));
        assert_eq!(releases.get(), 1);
    }

    #[test]
    fn a_failed_release_is_reported_without_running_twice() {
        let gesture = PanGesture {
            detach: RefCell::new(Some(Box::new(|| {
                Err(PanGestureError::BrowserOperation(
                    "listener removal failed".into(),
                ))
            }))),
        };
        assert!(matches!(
            gesture.destroy(),
            Err(PanGestureError::BrowserOperation(_))
        ));
        assert_eq!(gesture.destroy(), Ok(()));
    }
}
