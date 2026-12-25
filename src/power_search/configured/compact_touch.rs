use dioxus::prelude::*;

pub(super) fn use_compact_touch(on_change: EventHandler<bool>) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    return browser::use_compact_touch(on_change);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = on_change;
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Element, Event, MediaQueryList};

    const QUERY: &str =
        "(width < 768px) and (pointer: coarse), (height < 500px) and (pointer: coarse)";

    struct Monitor {
        media: MediaQueryList,
        report: Closure<dyn FnMut(Event)>,
    }

    impl Drop for Monitor {
        fn drop(&mut self) {
            let _ = self.media.remove_event_listener_with_callback(
                "change",
                self.report.as_ref().unchecked_ref(),
            );
        }
    }

    pub(super) fn use_compact_touch(on_change: EventHandler<bool>) -> EventHandler<MountedEvent> {
        let slot = use_hook(|| Rc::new(RefCell::new(None::<Monitor>)));
        let cleanup = slot.clone();
        use_drop(move || {
            cleanup.borrow_mut().take();
        });
        let publish = use_callback(move |matches| on_change.call(matches));
        use_callback(move |event: MountedEvent| {
            slot.borrow_mut().take();
            let data = event.data();
            let Some(media) = data
                .downcast::<Element>()
                .and_then(|element| element.owner_document())
                .and_then(|document| document.default_view())
                .and_then(|view| view.match_media(QUERY).ok().flatten())
            else {
                return;
            };
            let current = media.clone();
            let report =
                Closure::<dyn FnMut(Event)>::own_aborting(move |_| publish.call(current.matches()));
            if media
                .add_event_listener_with_callback("change", report.as_ref().unchecked_ref())
                .is_ok()
            {
                let matches = media.matches();
                slot.replace(Some(Monitor { media, report }));
                publish.call(matches);
            }
        })
    }
}
