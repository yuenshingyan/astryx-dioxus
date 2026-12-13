use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{Runtime, current_scope_id, use_hook_with_cleanup};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::js_sys::eval;
use web_sys::{HtmlElement, KeyboardEvent};

use super::Hotkey;
use crate::hooks::use_clickable_container::native::NativeListener;
use crate::utils::is_apple_platform::IS_APPLE_PLATFORM;

struct Combo {
    key: String,
    wants_mod: bool,
    wants_ctrl: bool,
    wants_meta: bool,
    wants_alt: bool,
    wants_shift: bool,
}

impl Combo {
    fn parse(keys: &str) -> Option<Self> {
        let keys = keys.to_lowercase();
        let mut parts = keys
            .split('+')
            .map(str::trim)
            .filter(|part| !part.is_empty());
        let key = match parts.next_back()? {
            "esc" => "escape",
            "return" => "enter",
            "space" => " ",
            "up" => "arrowup",
            "down" => "arrowdown",
            "left" => "arrowleft",
            "right" => "arrowright",
            "plus" => "+",
            key => key,
        };
        let mut combo = Self {
            key: key.to_owned(),
            wants_mod: false,
            wants_ctrl: false,
            wants_meta: false,
            wants_alt: false,
            wants_shift: false,
        };
        for modifier in parts {
            match modifier {
                "mod" => combo.wants_mod = true,
                "ctrl" => combo.wants_ctrl = true,
                "meta" => combo.wants_meta = true,
                "alt" => combo.wants_alt = true,
                "shift" => combo.wants_shift = true,
                _ => {}
            }
        }
        Some(combo)
    }

    fn matches(&self, key: &str, event: &KeyboardEvent, is_apple: bool) -> bool {
        key == self.key
            && event.ctrl_key() == (self.wants_ctrl || (self.wants_mod && !is_apple))
            && event.meta_key() == (self.wants_meta || (self.wants_mod && is_apple))
            && event.alt_key() == self.wants_alt
            && (!self.wants_shift || event.shift_key())
    }
}

struct Registration {
    combo: Combo,
    hotkey: Hotkey,
}

impl Registration {
    fn new(hotkey: Hotkey) -> Option<Self> {
        let combo = Combo::parse(&hotkey.keys)?;
        Some(Self { combo, hotkey })
    }
}

fn is_typing_target(event: &KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<HtmlElement>().ok())
        .is_some_and(|target| {
            target.is_content_editable()
                || matches!(target.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        })
}

pub(super) fn use_window_hotkeys(hotkeys: impl IntoIterator<Item = Hotkey>) {
    let latest = use_hook(|| Rc::new(RefCell::new(Rc::<[Registration]>::from([]))));
    *latest.borrow_mut() = hotkeys.into_iter().filter_map(Registration::new).collect();
    let listener = use_hook_with_cleanup(
        || Rc::new(RefCell::new(None)),
        |listener| {
            listener.borrow_mut().take();
        },
    );
    let scope = current_scope_id();
    let runtime = Rc::downgrade(&Runtime::current());
    use_effect(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let is_apple = eval(&format!(
            "(()=>{{{IS_APPLE_PLATFORM}\nreturn isApplePlatform();}})()"
        ))
        .ok()
        .and_then(|result| result.as_bool())
        .unwrap_or(false);
        let latest = latest.clone();
        let runtime = runtime.clone();
        *listener.borrow_mut() =
            NativeListener::new(window.as_ref(), "keydown", false, move |event| {
                let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
                    return;
                };
                // Older IMEs can send the processing key before isComposing flips.
                if event.default_prevented() || event.is_composing() || event.key_code() == 229 {
                    return;
                }
                let is_typing = is_typing_target(&event);
                let key = event.key().to_lowercase();
                // Release the ref borrow before application code can dispatch another keydown.
                let registrations = latest.borrow().clone();
                if let Some(registration) = registrations.iter().find(|entry| {
                    !entry.hotkey.is_disabled
                        && (!is_typing || entry.hotkey.allow_in_inputs)
                        && entry.combo.matches(&key, &event, is_apple)
                }) && let Some(runtime) = runtime.upgrade()
                {
                    event.prevent_default();
                    runtime.in_scope(scope, || (registration.hotkey.on_press)(event));
                }
            })
            .ok();
    });
}
