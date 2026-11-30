use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen};

#[wasm_bindgen(module = "/src/hooks/use_media_query/browser.js")]
extern "C" {
    type QueryWatch;

    #[wasm_bindgen(js_name = subscribeToMediaQuery)]
    fn subscribe_to_media_query(query: &str, reader: &Closure<dyn FnMut(bool)>) -> QueryWatch;

    #[wasm_bindgen(method)]
    fn disconnect(this: &QueryWatch);
}

struct Subscription {
    watch: QueryWatch,
    _reader: Closure<dyn FnMut(bool)>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.watch.disconnect();
    }
}

pub(super) fn use_browser_query(query: &str) -> bool {
    let mut result = use_signal(|| None::<(Rc<str>, bool)>);
    let active = use_hook(|| Rc::new(RefCell::new(None::<Subscription>)));
    let cleanup = active.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));

    let query = Rc::<str>::from(query);
    use_effect(use_reactive(&query, move |query| {
        drop(active.borrow_mut().take());
        let key = query.clone();
        let reader = Closure::<dyn FnMut(bool)>::new(move |is_matching| {
            result.set(Some((key.clone(), is_matching)));
        });
        let watch = subscribe_to_media_query(&query, &reader);
        *active.borrow_mut() = Some(Subscription {
            watch,
            _reader: reader,
        });
    }));

    // Never render the previous query's answer while the new effect is pending.
    result
        .read()
        .as_ref()
        .is_some_and(|(key, is_matching)| key == &query && *is_matching)
}
