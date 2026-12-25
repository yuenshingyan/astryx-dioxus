// Adapted from Astryx Layer/useLayerDismissal.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::Function;
use web_sys::{Element, KeyboardEvent};

use super::layer_stack::{EscapeBehavior, Registration};

/// One registration identity per active lifetime, even when depth or behavior changes.
pub(crate) struct LayerDismissal {
    registration: Option<Registration>,
    is_present: Function,
    dismiss: Function,
    escape_target: Option<Function>,
}

impl LayerDismissal {
    pub(crate) fn new(
        is_present: impl Fn() -> bool + 'static,
        dismiss: impl Fn() + 'static,
    ) -> Self {
        Self {
            registration: None,
            escape_target: None,
            is_present: Closure::<dyn Fn() -> bool>::own_aborting(is_present)
                .into_js_value()
                .unchecked_into(),
            dismiss: Closure::<dyn Fn()>::own_aborting(dismiss)
                .into_js_value()
                .unchecked_into(),
        }
    }

    /// Hover disclosures retain their narrower trigger/surface Escape contract.
    pub(crate) fn with_escape_target(
        mut self,
        accepts: impl Fn(KeyboardEvent) -> bool + 'static,
    ) -> Self {
        self.escape_target = Some(
            Closure::<dyn Fn(KeyboardEvent) -> bool>::own_aborting(accepts)
                .into_js_value()
                .unchecked_into(),
        );
        self
    }

    pub(crate) fn set_options(
        &mut self,
        root: &Element,
        is_active: bool,
        depth: usize,
        behavior: EscapeBehavior,
    ) {
        if !is_active {
            self.registration = None;
        } else if let Some(registration) = &self.registration {
            let _ = registration.configure(root, depth, behavior);
        } else {
            self.registration = Registration::new(
                root,
                depth,
                behavior,
                &self.is_present,
                &self.dismiss,
                self.escape_target.as_ref(),
            );
        }
    }

    pub(crate) fn is_topmost(&self) -> bool {
        self.registration
            .as_ref()
            .is_some_and(Registration::is_topmost)
    }

    pub(crate) fn should_dismiss_on_close_request(&self) -> bool {
        self.registration
            .as_ref()
            .is_some_and(Registration::should_dismiss_on_close_request)
    }
}
