use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::tooltip::feedback::FeedbackTooltipPolicy;

pub(super) fn use_info_tip(
    id: &str,
    content: &str,
) -> (EventHandler<MountedEvent>, EventHandler<()>) {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<PressRegistration>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let config = PressFeedbackConfig {
        id: id.to_owned(),
        label: String::new(),
        tooltip: (!content.trim().is_empty()).then(|| content.to_owned()),
        is_icon_only: true,
        is_loading: false,
        is_disabled: false,
    };
    let update = binding.clone();
    use_effect(use_reactive(&config, move |config| {
        if let Some(press) = update.borrow().as_ref() {
            // The renderer can remove the sibling before Tooltip sees the
            // empty content. Release its hold even if the popover is gone.
            if config.tooltip.is_none() {
                press.hide();
            }
            press.update(config);
        }
    }));
    let activation = binding.clone();
    let toggle = EventHandler::new(move |_| {
        if let Some(press) = activation.borrow().as_ref() {
            if press.is_pinned() {
                press.hide();
            } else {
                press.show(true);
            }
        }
    });
    let mount = EventHandler::new(move |event: MountedEvent| {
        drop(binding.borrow_mut().take());
        let data = event.data();
        let Some(root) = data.downcast::<web_sys::Element>() else {
            return;
        };
        let policy = FeedbackTooltipPolicy {
            is_enabled: Box::new(|root| {
                root.closest("[inert],:disabled")
                    .is_ok_and(|node| node.is_none())
            }),
            is_hover_only: Box::new(|_| false),
            on_visibility: Box::new(|root, surface| {
                let is_pinned = surface.is_some_and(|(_, is_pinned)| is_pinned);
                let _ =
                    root.set_attribute("aria-expanded", if is_pinned { "true" } else { "false" });
                if let Some((tip, _)) = surface {
                    let _ = root.set_attribute("aria-controls", &tip.id());
                } else {
                    let _ = root.remove_attribute("aria-controls");
                }
            }),
        };
        binding.replace(PressRegistration::attach(
            root,
            config.clone(),
            Some(policy),
            false,
        ));
    });
    (mount, toggle)
}
