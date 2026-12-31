//! Native composite boundaries, dismissal registration and optional timeout.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, FocusEvent as NativeFocusEvent, Window};

use super::{Model, Phase, UseKeyboardHintOptions};
use crate::ContextLayer;
use crate::layer::{EscapeBehavior, LayerDismissal};
use crate::utils::node_type::{is_element, is_html_element, is_node};

pub(super) struct Controller {
    model: Rc<Model>,
    layer: ContextLayer,
    options: Cell<UseKeyboardHintOptions>,
    depth: Cell<usize>,
    group: RefCell<Option<Element>>,
    anchor: RefCell<Option<Element>>,
    dismissal: RefCell<Option<LayerDismissal>>,
    timer: RefCell<Option<(Window, i32)>>,
    timeout: Closure<dyn FnMut()>,
}

impl Controller {
    pub fn new(
        model: Rc<Model>,
        layer: ContextLayer,
        options: UseKeyboardHintOptions,
        depth: usize,
    ) -> Rc<Self> {
        Rc::new_cyclic(|weak: &Weak<Self>| {
            let owner = weak.clone();
            let timeout = Closure::<dyn FnMut()>::own_aborting(move || {
                if let Some(controller) = owner.upgrade() {
                    controller.timer.borrow_mut().take();
                    let _ = controller.model.dismiss(&controller.layer);
                }
            });
            Self {
                model,
                layer,
                options: Cell::new(options),
                depth: Cell::new(depth),
                group: RefCell::new(None),
                anchor: RefCell::new(None),
                dismissal: RefCell::new(None),
                timer: RefCell::new(None),
                timeout,
            }
        })
    }

    pub fn configure(self: &Rc<Self>, options: UseKeyboardHintOptions, depth: usize) {
        self.options.set(options);
        self.depth.set(depth);
        if self.model.phase.get() == Phase::Visible {
            self.shown();
        }
    }

    pub fn mount(&self, event: MountedEvent) {
        if self.model.phase.get() == Phase::Disposed {
            return;
        }
        if let Some(group) = event
            .data()
            .downcast::<Element>()
            .filter(|group| is_element(group.as_ref()))
        {
            self.group.replace(Some(group.clone()));
        }
    }

    pub fn focus(self: &Rc<Self>, event: FocusEvent) {
        if matches!(self.model.phase.get(), Phase::Dismissed | Phase::Disposed)
            || !self.options.get().is_enabled
        {
            return;
        }
        let Some(native) = event.data().downcast::<NativeFocusEvent>().cloned() else {
            return;
        };
        let Some(target) = native
            .target()
            .filter(|target| is_element(target.as_ref()))
            .map(JsCast::unchecked_into::<Element>)
        else {
            return;
        };
        let Some(group) = self.group.borrow().clone() else {
            return;
        };
        if !target.matches(":focus-visible").unwrap_or(false) || !group.contains(Some(&target)) {
            return;
        }
        if native.related_target().is_some_and(|related| {
            is_node(related.as_ref()) && group.contains(Some(related.unchecked_ref()))
        }) {
            return;
        }
        self.anchor.replace(Some(target.clone()));
        if self.layer.set_anchor(Some(&target)).is_err() {
            return;
        }
        if self.layer.show().is_err() {
            let _ = self.layer.hide();
            self.hidden();
            return;
        }
        if self.model.phase.get() == Phase::Visible {
            self.shown();
        }
        self.clear_timer();
        if let Some(delay) = self.options.get().dismiss_after_ms
            && let Some(view) = target.owner_document().and_then(|doc| doc.default_view())
            && let Ok(id) = view.set_timeout_with_callback_and_timeout_and_arguments_0(
                self.timeout.as_ref().unchecked_ref(),
                i32::try_from(delay).unwrap_or(i32::MAX),
            )
        {
            self.timer.replace(Some((view, id)));
        }
    }

    pub fn blur(&self, event: FocusEvent) {
        if self.model.phase.get() != Phase::Visible {
            return;
        }
        let Some(native) = event.data().downcast::<NativeFocusEvent>().cloned() else {
            return;
        };
        let Some(group) = self.group.borrow().clone() else {
            return;
        };
        if let Some(related) = native.related_target().filter(|related| {
            is_node(related.as_ref()) && group.contains(Some(related.unchecked_ref()))
        }) {
            if is_html_element(related.as_ref()) {
                let _ = self.layer.set_anchor(Some(related.unchecked_ref()));
            }
            return;
        }
        let _ = self.model.dismiss(&self.layer);
    }

    pub fn shown(self: &Rc<Self>) {
        if self.model.phase.get() != Phase::Visible {
            return;
        }
        let Some(anchor) = self.anchor.borrow().clone() else {
            return;
        };
        if self.dismissal.borrow().is_none() {
            let present = Rc::downgrade(self);
            let dismiss = Rc::downgrade(self);
            let registration = LayerDismissal::new(
                move || {
                    present.upgrade().is_some_and(|controller| {
                        controller.model.phase.get() == Phase::Visible && controller.layer.is_open()
                    })
                },
                move || {
                    if let Some(controller) = dismiss.upgrade() {
                        let _ = controller.model.dismiss(&controller.layer);
                    }
                },
            );
            self.dismissal.replace(Some(registration));
        }
        if let Some(registration) = self.dismissal.borrow_mut().as_mut() {
            registration.set_options(&anchor, true, self.depth.get(), EscapeBehavior::Close);
        }
    }

    pub fn cancel_dismissal(&self) {
        self.clear_timer();
        self.dismissal.borrow_mut().take();
    }

    pub fn hidden(&self) {
        self.cancel_dismissal();
        let _ = self.layer.clear_anchor();
    }

    fn clear_timer(&self) {
        if let Some((view, id)) = self.timer.borrow_mut().take() {
            view.clear_timeout_with_handle(id);
        }
    }

    pub fn dispose(&self) {
        self.clear_timer();
        self.dismissal.borrow_mut().take();
        self.group.borrow_mut().take();
        self.anchor.borrow_mut().take();
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.clear_timer();
    }
}
