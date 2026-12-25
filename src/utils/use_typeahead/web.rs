// Adapted from Astryx hooks/useTypeahead.ts. See THIRD_PARTY_NOTICES.md.
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Date, Reflect, global};

use super::{NativeKeyEvent, UseTypeahead, UseTypeaheadOptions};
use crate::utils::typeahead_match::{find_match, next_buffer};

#[wasm_bindgen]
extern "C" {
    type Performance;

    #[wasm_bindgen(method, structural)]
    fn now(this: &Performance) -> f64;
}

fn now_ms() -> f64 {
    Reflect::get(&global(), &"performance".into())
        .ok()
        .filter(JsValue::is_object)
        .map_or_else(Date::now, |performance| {
            performance.unchecked_into::<Performance>().now()
        })
}

struct Buffer {
    text: String,
    expires_at: f64,
}

fn handle_key(
    event: &NativeKeyEvent,
    options: UseTypeaheadOptions,
    buffer: &RefCell<Option<Buffer>>,
) -> bool {
    let key = event.key();
    let is_native_composing = Reflect::get(event.as_ref(), &"nativeEvent".into())
        .ok()
        .and_then(|native| Reflect::get(&native, &"isComposing".into()).ok())
        .and_then(|is_composing| is_composing.as_bool())
        .unwrap_or(false);
    if key.encode_utf16().count() != 1
        || key.chars().any(char::is_control)
        || event.ctrl_key()
        || event.meta_key()
        || event.is_composing()
        || is_native_composing
    {
        return false;
    }
    let time = now_ms();
    let query = {
        let buffer = buffer.borrow();
        let previous = buffer
            .as_ref()
            .filter(|buffer| time < buffer.expires_at)
            .map_or("", |buffer| buffer.text.as_str());
        if key == " " && previous.is_empty() {
            return false;
        }
        next_buffer(previous, &key)
    };
    let Some(query) = query else { return false };
    let labels = options.get_item_labels.call(());
    let count = labels.len();
    if count == 0 {
        return false;
    }
    *buffer.borrow_mut() = Some(Buffer {
        text: query.clone(),
        expires_at: time + f64::from(options.reset_ms),
    });
    let current = options
        .get_current_index
        .map_or(-1, |callback| callback.call(()));
    let first = usize::try_from(current).map_or(0, |current| {
        (current + usize::from(query.encode_utf16().count() == 1)) % count
    });
    let order = (first..count)
        .chain(0..first)
        .filter(|&index| {
            labels[index]
                .as_ref()
                .is_some_and(|label| !label.is_empty())
                && !options
                    .is_disabled
                    .is_some_and(|callback| callback.call(index))
        })
        .collect::<Vec<_>>();
    if let Some(index) = find_match(
        order.into_iter(),
        |&index| labels[index].as_deref().unwrap_or_default(),
        &query,
    ) {
        options.on_match.call(index);
    }
    true
}

pub(super) fn use_controller(options: UseTypeaheadOptions) -> UseTypeahead {
    let state = use_hook(|| Rc::new(RefCell::new(None::<Buffer>)));
    let buffer = state.clone();
    let clear = use_callback(move |()| {
        buffer.borrow_mut().take();
    });
    let key_down = use_callback(move |event: NativeKeyEvent| handle_key(&event, options, &state));
    UseTypeahead { clear, key_down }
}
