use std::rc::Rc;

use dioxus::prelude::*;

use super::ShowToastFn;
use crate::layer::ToastQueue;

/// Returns a function that shows a notification in the nearest ToastViewport
/// or LayerProvider and returns its manual dismiss function.
///
/// Call this hook in a descendant of the host, not in the component that
/// renders it. Returns `None` outside a host; this crate does not select a
/// renderer to create a fallback application root.
pub fn use_toast() -> Option<ShowToastFn> {
    let queue = try_consume_context::<ToastQueue>();
    use_hook(move || queue.map(|queue| Rc::new(move |options| queue.show(options)) as ShowToastFn))
}
