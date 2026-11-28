use std::rc::Rc;

use dioxus::prelude::*;

use super::ShowToastFn;
use crate::layer::ToastQueue;

/// Returns an imperative show function for the nearest ToastViewport or
/// LayerProvider. Returns `None` outside a host; the library does not select a
/// renderer to create a second application root.
pub fn use_toast() -> Option<ShowToastFn> {
    let queue = try_consume_context::<ToastQueue>();
    use_hook(move || queue.map(|queue| Rc::new(move |options| queue.show(options)) as ShowToastFn))
}
