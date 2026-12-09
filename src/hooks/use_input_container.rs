//! Input-container delegation for wrappers and standalone field descriptions.

use dioxus::prelude::*;

use super::use_clickable_container::INTERACTIVE_SELECTORS;

#[cfg(target_arch = "wasm32")]
mod native;

const FOCUS_INPUT_TYPES: &[&str] = &[
    "text",
    "password",
    "email",
    "number",
    "search",
    "tel",
    "url",
    "date",
    "datetime-local",
    "month",
    "time",
    "week",
];
const POPUP_TYPES: &[&str] = &["true", "menu", "listbox", "tree", "grid", "dialog"];

/// Required mounted refs and optional delegation policy for [`use_input_container`](use_input_wrapper).
#[derive(Clone, Copy, PartialEq)]
pub struct UseInputContainerOptions {
    /// Set from the wrapper's `onmounted` event.
    pub container_ref: ReadSignal<Option<MountedEvent>>,
    /// Set from the inner control's `onmounted` event.
    pub input_ref: ReadSignal<Option<MountedEvent>>,
    /// Whether wrapper delegation is disabled. Does not disable nested controls.
    pub is_disabled: bool,
}

impl UseInputContainerOptions {
    /// Bind both mounted refs; delegation is enabled by default.
    pub fn new(
        container_ref: impl Into<ReadSignal<Option<MountedEvent>>>,
        input_ref: impl Into<ReadSignal<Option<MountedEvent>>>,
    ) -> Self {
        Self {
            container_ref: container_ref.into(),
            input_ref: input_ref.into(),
            is_disabled: false,
        }
    }
}

/// Event handlers to attach to the wrapper, not to the inner control.
#[derive(Clone, Copy)]
pub struct UseInputContainer {
    /// Attach to the wrapper's `onclick`.
    pub on_click: EventHandler<MouseEvent>,
    /// Attach to the wrapper's `onmouseup`. This does not activate the input:
    /// upstream releases only handle middle-click navigation when given an href.
    pub on_mouse_up: EventHandler<MouseEvent>,
}

/// Delegate clicks on an input wrapper's noninteractive areas to its inner control.
///
/// Text-like inputs and textareas receive focus. Other controls, including
/// popup triggers, receive a click. Nested buttons and links keep their own
/// interaction. The wrapper needs no extra tab stop or ARIA role. Mark a wrapper
/// placed inside another delegating surface with `data-pressable-container` so
/// the outer surface does not handle its events.
///
/// The refs must point to the actual wrapper and a distinct descendant control.
/// Missing or detached elements and non-web renderers do not delegate.
pub fn use_input_wrapper(options: UseInputContainerOptions) -> UseInputContainer {
    let on_click = use_callback(move |event: MouseEvent| {
        #[cfg(target_arch = "wasm32")]
        native::handle_click(options, event);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (options, event);
    });
    UseInputContainer {
        on_click,
        on_mouse_up: use_callback(|_: MouseEvent| ()),
    }
}

// FieldLabel retains its standalone description-to-ID binding.
pub(crate) fn use_input_container(
    marker: String,
    input_id: Option<String>,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(use_reactive(&input_id, move |input_id| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(input_id);
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    EventHandler::new(move |_| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
        let eval = document::eval(include_str!("use_input_container.js"));
        let _ = eval.send((
            marker.clone(),
            input_id.clone(),
            INTERACTIVE_SELECTORS,
            FOCUS_INPUT_TYPES,
            POPUP_TYPES,
        ));
        controller.set(Some(eval));
    })
}
