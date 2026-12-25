// Dialog owns native close requests. Layer owns selection and Escape dispatch.
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Reflect};
use web_sys::{Element, KeyboardEvent};

use crate::layer::{EscapeBehavior, LayerDismissal, dispatch_layer_escape_keydown};

pub(super) struct DialogDismissal {
    dismissal: LayerDismissal,
    behavior: EscapeBehavior,
}

impl DialogDismissal {
    pub(super) fn new(root: &Element) -> Self {
        let container = root.clone();
        let dialog = root.clone();
        Self {
            dismissal: LayerDismissal::new(
                move || container.has_attribute("open"),
                move || request_cancel(&dialog),
            ),
            behavior: EscapeBehavior::Close,
        }
    }

    pub(super) fn configure(&mut self, root: &Element, is_open: bool, depth: usize) {
        self.behavior = if root.get_attribute("data-purpose").as_deref() == Some("required") {
            EscapeBehavior::Block
        } else {
            EscapeBehavior::Close
        };
        self.dismissal
            .set_options(root, is_open, depth, self.behavior);
    }

    pub(super) fn should_dispatch_required_escape(&self) -> bool {
        self.behavior == EscapeBehavior::Block && self.dismissal.is_topmost()
    }

    pub(super) fn dispatch_escape(event: &KeyboardEvent) {
        dispatch_layer_escape_keydown(event);
    }

    pub(super) fn should_dismiss_on_cancel(&self) -> bool {
        self.behavior == EscapeBehavior::Close && self.dismissal.should_dismiss_on_close_request()
    }

    pub(super) fn is_topmost(&self) -> bool {
        self.dismissal.is_topmost()
    }
}

fn request_cancel(root: &Element) {
    let request = Reflect::get(root.as_ref(), &JsValue::from_str("requestClose"))
        .ok()
        .and_then(|request| request.dyn_into::<Function>().ok());
    if let Some(request) = request {
        let _ = request.call0(root.as_ref());
    } else if let Some(doc) = root.owner_document()
        && let Ok(event) = doc.create_event("Event")
    {
        event.init_event_with_bubbles_and_cancelable("cancel", false, true);
        let _ = root.dispatch_event(&event);
    }
}
