use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct SelectorRowLayout;

// Scope the InputGroup override to the height-pinned value, not its popup.
#[component]
pub(super) fn InlineSelectorValue(children: Element) -> Element {
    use_context_provider(|| SelectorRowLayout);
    children
}
