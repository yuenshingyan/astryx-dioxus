use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen};
use web_sys::Element as DomElement;

#[wasm_bindgen(module = "/src/hooks/use_scroll_overflow/dom.js")]
extern "C" {
    type ScrollOverflowObserver;

    #[wasm_bindgen(constructor)]
    fn new(
        root: &DomElement,
        report: &Closure<dyn FnMut(bool, bool, bool)>,
    ) -> ScrollOverflowObserver;
    #[wasm_bindgen(method)]
    fn disconnect(this: &ScrollOverflowObserver);
}

type EdgeState = [bool; 3];

fn disconnect(binding: &RefCell<Option<ScrollOverflowObserver>>) {
    if let Some(observer) = binding.borrow_mut().take() {
        observer.disconnect();
    }
}

pub(super) fn use_controller() -> (EventHandler<MountedEvent>, EdgeState) {
    let mut edges = use_signal(|| [false; 3]);
    let bridge = use_hook(|| {
        Rc::new(Closure::<dyn FnMut(bool, bool, bool)>::new(
            move |start, end, has_overflow| {
                let next = [start, end, has_overflow];
                if *edges.peek() != next {
                    edges.set(next);
                }
            },
        ))
    });
    let binding = use_hook(|| Rc::new(RefCell::new(None::<ScrollOverflowObserver>)));
    let mounted = binding.clone();
    let scroll_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        disconnect(&mounted);
        *mounted.borrow_mut() = Some(ScrollOverflowObserver::new(root, &bridge));
    });
    use_drop(move || disconnect(&binding));
    (scroll_ref, edges())
}
