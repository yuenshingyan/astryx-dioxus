use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::Element;

use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

pub(super) fn use_binding(
    anchor: String,
    message: Option<String>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    let mut mounted = use_signal(|| None::<Element>);
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Binding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let active = binding.clone();
    let config = (anchor, message, is_status);
    use_effect(use_reactive(&config, move |(id, text, is_status)| {
        let mut current = active.borrow_mut();
        let Some(root) = mounted().filter(|_| text.is_some()) else {
            drop(current.take());
            return;
        };
        let config = PressFeedbackConfig {
            id,
            label: String::new(),
            tooltip: text,
            is_icon_only: false,
            is_loading: false,
            is_disabled: false,
        };
        if let Some(binding) = current
            .as_ref()
            .filter(|binding| binding.root == root && binding.is_status == is_status)
        {
            binding.press.update(config);
        } else {
            drop(current.take());
            *current = Binding::new(root, config, is_status);
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.borrow_mut().take());
        mounted.set(event.data().downcast::<Element>().cloned());
    })
}

struct Binding {
    root: Element,
    is_status: bool,
    press: Rc<PressRegistration>,
    _toggle: Option<InputSubscription>,
}

impl Binding {
    fn new(root: Element, config: PressFeedbackConfig, is_status: bool) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let tip_id = format!("{}-tooltip", config.id);
        let press = Rc::new(PressRegistration::attach(&root, config, None, !is_status)?);
        press.refresh_focus_within();
        let toggle = if is_status {
            let press = Rc::downgrade(&press);
            Some(
                listen_input(
                    &root,
                    "click",
                    move |_| {
                        if view
                            .match_media("(hover: none)")
                            .ok()
                            .flatten()
                            .is_some_and(|media| media.matches())
                            && let Some(press) = press.upgrade()
                        {
                            if press
                                .surface()
                                .or_else(|| document.get_element_by_id(&tip_id))
                                .is_some_and(|tip| tip.matches(":popover-open").unwrap_or(false))
                            {
                                press.hide();
                            } else {
                                press.preview();
                            }
                        }
                        Ok(())
                    },
                    InputListenerOptions::default(),
                )
                .ok()?,
            )
        } else {
            None
        };
        Some(Self {
            root,
            is_status,
            press,
            _toggle: toggle,
        })
    }
}
