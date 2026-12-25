use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::Element as DomElement;

use crate::utils::shared_resize_observer::{
    ResizeCallback, ResizeNotification, ResizeSubscription, observe_resize,
};

pub(super) fn use_track_width(
    is_horizontal: bool,
    mut width: Signal<f64>,
) -> EventHandler<MountedEvent> {
    let mut mounted = use_signal(|| None::<MountedEvent>);
    let owner = use_hook(|| Rc::new(RefCell::new(None::<ResizeSubscription>)));
    let cleanup = owner.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_effect(use_reactive(&is_horizontal, move |is_horizontal| {
        let event = mounted();
        let previous = owner.borrow_mut().take();
        drop(previous);
        if event.is_none() {
            return;
        }
        width.set(0.0);
        if !is_horizontal {
            return;
        }
        let Some(element) = event
            .as_ref()
            .and_then(|event| event.data().downcast::<DomElement>().cloned())
        else {
            return;
        };
        let target = element.clone();
        let callback: ResizeCallback = Rc::new(move |notification| {
            let observed = match notification {
                ResizeNotification::Initial(element) => element,
                ResizeNotification::Layout(entry) => entry.target(),
                ResizeNotification::AlreadyObserved => target.clone(),
            };
            let mut current = width;
            let next = f64::from(observed.client_width());
            if next != *current.peek() {
                current.set(next);
            }
        });
        owner.replace(observe_resize(&element, callback, false));
    }));
    use_callback(move |event: MountedEvent| mounted.set(Some(event)))
}
