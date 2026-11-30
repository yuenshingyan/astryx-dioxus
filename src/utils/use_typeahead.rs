use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::KeyboardEvent as NativeKeyEvent;

#[cfg(target_arch = "wasm32")]
#[path = "use_typeahead/web.rs"]
mod web;

/// Live collection callbacks and timing for [`use_typeahead`].
#[derive(Clone, Copy)]
pub struct UseTypeaheadOptions {
    /// Labels in DOM order. `None` and empty strings keep their slots but never match.
    pub get_item_labels: Callback<(), Vec<Option<String>>>,
    /// Reports the DOM-order index. The caller owns focus and selection.
    pub on_match: Callback<usize>,
    /// Current DOM-order index, if any. A negative index (the default) starts at the top.
    pub get_current_index: Option<Callback<(), i32>>,
    /// Inactivity window in milliseconds. Defaults to 750.
    pub reset_ms: u32,
    /// Return true for indices that should not match.
    pub is_disabled: Option<Callback<usize, bool>>,
}

impl UseTypeaheadOptions {
    /// Configure the two required callbacks with the default timing and search origin.
    pub fn new(
        get_item_labels: Callback<(), Vec<Option<String>>>,
        on_match: Callback<usize>,
    ) -> Self {
        Self {
            get_item_labels,
            on_match,
            get_current_index: None,
            reset_ms: 750,
            is_disabled: None,
        }
    }
}

/// Key handling and buffer control for collection type-to-focus.
#[derive(Clone, Copy)]
pub struct UseTypeahead {
    clear: Callback<()>,
    #[cfg(target_arch = "wasm32")]
    key_down: Callback<NativeKeyEvent, bool>,
}

impl UseTypeahead {
    /// Give the collection's Dioxus keydown to typeahead before arrow navigation.
    /// Returns true when consumed, even if nothing matched. The caller decides
    /// whether to prevent default or stop propagation. Inert outside browser Wasm.
    pub fn on_key_down(&self, event: &KeyboardEvent) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            event
                .data()
                .downcast::<NativeKeyEvent>()
                .is_some_and(|native| self.on_native_key_down(native))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
            false
        }
    }

    /// The same handler for a native browser keydown rather than a Dioxus event.
    #[cfg(target_arch = "wasm32")]
    pub fn on_native_key_down(&self, event: &NativeKeyEvent) -> bool {
        self.key_down.call(event.clone())
    }

    /// Discard any pending prefix, for example before closing a collection.
    pub fn reset(&self) {
        self.clear.call(());
    }
}

/// Add prefix navigation to a menu, listbox, select, or tree. Compose with the
/// collection's own focus manager; this hook neither reads nor moves focus.
/// Do not attach it to text inputs or other editable surfaces.
pub fn use_typeahead(options: UseTypeaheadOptions) -> UseTypeahead {
    #[cfg(target_arch = "wasm32")]
    {
        web::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = options;
        UseTypeahead {
            clear: use_callback(|()| ()),
        }
    }
}
