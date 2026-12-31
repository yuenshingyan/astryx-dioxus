//! Context ownership adapted from Astryx NavMenu/NavMenuContext.tsx.

use dioxus::prelude::*;

use crate::ElementSize;

#[derive(Clone, Copy, Default)]
pub(crate) struct NavHeadingCloseContext(pub Option<EventHandler<()>>);

#[derive(Clone, Copy, Default)]
pub(crate) struct NavHeadingDismissContext(pub Option<EventHandler<()>>);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct NavHeadingMenuSettings {
    pub(crate) size: ElementSize,
    pub(crate) close_menu: Option<EventHandler<()>>,
}

#[derive(Clone, Copy)]
pub(crate) struct NavHeadingMenuContext(pub Signal<Option<NavHeadingMenuSettings>>);

impl NavHeadingMenuContext {
    pub(crate) fn empty() -> Self {
        Self(Signal::new(None))
    }
}

#[component]
pub(crate) fn NavHeadingMenuScope(
    dismiss: EventHandler<()>,
    should_close_on_select: bool,
    children: Element,
) -> Element {
    let close = should_close_on_select.then_some(dismiss);
    let mut close_context = use_context_provider(|| Signal::new(NavHeadingCloseContext(close)));
    let mut dismiss_context =
        use_context_provider(|| Signal::new(NavHeadingDismissContext(Some(dismiss))));
    if close_context.peek().0 != close {
        close_context.set(NavHeadingCloseContext(close));
    }
    if dismiss_context.peek().0 != Some(dismiss) {
        dismiss_context.set(NavHeadingDismissContext(Some(dismiss)));
    }
    children
}
