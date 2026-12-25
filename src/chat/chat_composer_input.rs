#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::html::FileData;
use dioxus::prelude::*;

use crate::field::EnterKeyHint;
use crate::i18n::use_message;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use self::browser::ComposerInput;

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputCommand {
    Insert,
    Focus,
    Dictation,
}

/// Access to a mounted chat input's draft and native caret.
#[derive(Clone, Copy, PartialEq)]
pub struct ChatComposerInputHandle {
    #[cfg(target_arch = "wasm32")]
    controller: Signal<Option<Rc<ComposerInput>>>,
    draft: Signal<String>,
}

impl ChatComposerInputHandle {
    /// Insert plain text at the current selection, replacing selected text.
    pub fn insert_text(self, text: impl Into<String>) {
        self.send(InputCommand::Insert, text.into());
    }

    /// Focus the input without resetting its selection.
    pub fn focus(self) {
        self.send(InputCommand::Focus, String::new());
    }

    /// Read the current draft.
    pub fn get_value(self) -> String {
        self.draft
            .try_peek()
            .map_or_else(|_| String::new(), |value| value.clone())
    }

    pub(super) fn insert_dictation(self, phrase: String) {
        self.send(InputCommand::Dictation, phrase);
    }

    fn send(self, command: InputCommand, text: String) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self
            .controller
            .try_peek()
            .ok()
            .and_then(|slot| slot.clone())
        {
            controller.enqueue(command, text);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (command, text);
    }
}

/// Chat entry with Enter to send and Shift+Enter for a newline.
/// When `value` is supplied, the caller applies changes through `on_change`.
#[component]
pub fn ChatComposerInput(
    #[props(default = "Message input".to_owned())] label: String,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] on_submit: Option<EventHandler<String>>,
    #[props(default = 8)] max_rows: u16,
    #[props(default)] is_disabled: bool,
    #[props(default = true)] has_history: bool,
    #[props(default = EnterKeyHint::Send)] enter_key_hint: EnterKeyHint,
    #[props(default)] on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] on_paste: Option<Callback<String, bool>>,
    #[props(default)] on_files: Option<EventHandler<Vec<FileData>>>,
    #[props(default)] handle_ref: Option<Signal<Option<ChatComposerInputHandle>>>,
) -> Element {
    let id = use_hook(|| format!("astryx-chat-composer-input-{}", current_scope_id().0));
    let file_id = format!("{id}-files");
    let mut draft = use_signal(String::new);
    let is_local = value.is_none();
    let value = value.unwrap_or_else(|| draft.read().clone());
    let default_placeholder = use_message("@astryx.chat.composer.placeholder", "Type a message...");
    let placeholder = placeholder.unwrap_or(default_placeholder);
    let mut current_draft = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let mut controller = use_signal(|| None::<Rc<ComposerInput>>);
    let handle = ChatComposerInputHandle {
        #[cfg(target_arch = "wasm32")]
        controller,
        draft: current_draft,
    };
    use_effect(use_reactive((&value,), move |(value,)| {
        current_draft.set(value);
    }));
    let mut published_ref = use_signal(|| None::<Signal<Option<ChatComposerInputHandle>>>);
    let clear_handle = move |mut target: Signal<Option<ChatComposerInputHandle>>| {
        if target.try_peek().is_ok_and(|value| *value == Some(handle)) {
            target.set(None);
        }
    };
    use_effect(use_reactive((&handle_ref,), move |(handle_ref,)| {
        if let Some(previous) = published_ref.replace(handle_ref) {
            clear_handle(previous);
        }
        if let Some(mut target) = handle_ref {
            target.set(Some(handle));
        }
    }));
    use_drop(move || {
        #[cfg(target_arch = "wasm32")]
        controller.set(None);
        if let Some(target) = *published_ref.peek() {
            clear_handle(target);
        }
    });
    let update = use_callback(move |text: String| {
        current_draft.set(text.clone());
        if is_local {
            draft.set(text.clone());
        }
        if let Some(change) = on_change {
            change.call(text);
        }
    });
    #[cfg(target_arch = "wasm32")]
    let mounted = {
        let submit = use_callback(move |text: String| {
            if !is_disabled && let Some(submit) = on_submit {
                submit.call(text);
                update.call(String::new());
            }
        });
        let paste = use_callback(move |text: String| {
            if !is_disabled && !on_paste.is_some_and(|paste| paste.call(text.clone())) {
                handle.insert_text(text);
            }
        });
        let mount_id = id.clone();
        let file_mount_id = file_id.clone();
        use_callback(move |_: MountedEvent| {
            controller.set(None);
            controller.set(ComposerInput::mount(
                &mount_id,
                &file_mount_id,
                submit,
                paste,
            ));
        })
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mounted = {
        let _ = on_paste;
        use_callback(|_: MountedEvent| {})
    };
    rsx! {
        textarea { id, class: "astryx-chat-composer-input", rows: 1, value, placeholder,
            "aria-label": label, disabled: is_disabled, "data-submit": on_submit.is_some().then_some("true"),
            "data-history": has_history.then_some("true"),
            style: "--_composer-max-rows:{max_rows.max(1)}", enterkeyhint: enter_key_hint.as_str(),
            oninput: move |event| { if !is_disabled { update.call(event.value()); } },
            onkeydown: move |event| {
                if !is_disabled && event.default_action_enabled() && let Some(handler) = on_key_down {
                    handler.call(event);
                }
            },
            onmounted: mounted,
        }
        input { id: file_id, r#type: "file", hidden: true, multiple: true,
            onchange: move |event| {
                event.stop_propagation();
                if !is_disabled && let Some(callback) = on_files {
                    callback.call(event.files());
                }
            },
        }
    }
}
