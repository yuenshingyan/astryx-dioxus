// Adapted from Astryx useScrollLock. See docs/use-scroll-lock-port.md.

use dioxus::prelude::*;

const CONTROLLER: &str = concat!(
    include_str!("root_scroll_styles.js"),
    "\n",
    include_str!("scrollbar_gutter.js"),
    "\n",
    include_str!("scroll_lock_touch_guard.js"),
    "\n",
    include_str!("use_scroll_lock.js"),
);

/// Locks page scrolling while `is_locked` is true, without rendering any UI.
///
/// Pass the same boolean that controls modal visibility. Do not use this for
/// nonmodal popovers or tooltips. The hook does not manage focus or dismissal.
/// It leaves the page at its current scroll offset and releases its lock when
/// disabled or unmounted. Other active callers keep the page locked.
pub fn use_scroll_lock(is_locked: bool) {
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(use_reactive((&is_locked,), move |(is_locked,)| {
        if is_locked {
            if controller.peek().is_none() {
                controller.set(Some(document::eval(CONTROLLER)));
            }
        } else if let Some(eval) = controller.take() {
            let _ = eval.send(());
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
}
