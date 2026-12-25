use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use crate::utils::input_stream::InputSubscription;

use super::dropdown_submenus::VISIBILITY;
use super::menu_platform::listen;

pub(super) fn use_visibility(handler: Option<EventHandler<bool>>) -> EventHandler<MountedEvent> {
    let notify = use_callback(move |open| {
        if let Some(handler) = handler {
            handler.call(open);
        }
    });
    let subscription = use_hook(|| Rc::new(RefCell::new(None::<InputSubscription>)));
    let cleanup = subscription.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    use_callback(move |event: MountedEvent| {
        drop(subscription.borrow_mut().take());
        if let Some(panel) = event.data().downcast::<web_sys::Element>().cloned() {
            let observed = panel.clone();
            let listener = listen(panel.as_ref(), VISIBILITY, false, false, move |_| {
                notify.call(observed.has_attribute("data-sub-menu-open"));
            });
            *subscription.borrow_mut() = listener;
        }
    })
}
