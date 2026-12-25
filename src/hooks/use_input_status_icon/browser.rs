use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, MouseEvent, PointerEvent};

use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::tooltip::feedback::FeedbackTooltipPolicy;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

pub(super) fn use_status_tooltip(anchor: String, message: &str) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<StatusBinding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let update = binding.clone();
    use_effect(use_reactive(&message.to_owned(), move |_| {
        if let Some(binding) = update.borrow().as_ref() {
            // The renderer owns the accessible text, including same-node updates.
            binding
                .press
                .update(config(binding.id.clone(), &binding.surface));
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.borrow_mut().take());
        if let Some(root) = event.data().downcast::<Element>() {
            *binding.borrow_mut() = StatusBinding::new(root, anchor.clone());
        }
    })
}

struct StatusBinding {
    id: String,
    surface: Element,
    press: Rc<PressRegistration>,
    _click: InputSubscription,
}

impl StatusBinding {
    fn new(root: &Element, id: String) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let surface = document.get_element_by_id(&format!("{id}-tooltip"))?;
        let policy = FeedbackTooltipPolicy {
            is_enabled: Box::new(|root| {
                root.closest("[inert],:disabled")
                    .is_ok_and(|blocked| blocked.is_none())
            }),
            is_hover_only: Box::new(|_| false),
            on_visibility: Box::new(|_, _| {}),
        };
        let press = Rc::new(PressRegistration::attach(
            root,
            config(id.clone(), &surface),
            Some(policy),
            false,
        )?);
        let weak = Rc::downgrade(&press);
        let click = listen_input(
            root,
            "click",
            move |event| {
                event.stop_propagation();
                event.prevent_default();
                let is_virtual = event
                    .dyn_ref::<MouseEvent>()
                    .is_some_and(|mouse| mouse.detail() == 0);
                let is_direct = event.dyn_ref::<PointerEvent>().is_some_and(|pointer| {
                    matches!(pointer.pointer_type().as_str(), "touch" | "pen")
                });
                let has_no_hover = view
                    .match_media("(hover: none)")
                    .ok()
                    .flatten()
                    .is_some_and(|media| media.matches());
                if (is_virtual || is_direct || has_no_hover)
                    && let Some(press) = weak.upgrade()
                {
                    if press.is_pinned() {
                        press.hide();
                    } else {
                        press.show(true);
                    }
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        Some(Self {
            id,
            surface,
            press,
            _click: click,
        })
    }
}

fn config(id: String, surface: &Element) -> PressFeedbackConfig {
    PressFeedbackConfig {
        id,
        label: String::new(),
        tooltip: surface.text_content(),
        is_icon_only: true,
        is_loading: false,
        is_disabled: false,
    }
}
