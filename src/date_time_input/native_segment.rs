use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlInputElement};

#[cfg(target_arch = "wasm32")]
use self::browser::format_display;
use crate::TimeInputHourFormat;

#[cfg(target_arch = "wasm32")]
mod browser;

type DisplayRequest = (String, String, String, Option<&'static str>);
type DisplayText = (Option<String>, Option<String>);

pub(super) fn use_native_display(
    date: &str,
    time: &str,
    locale: &str,
    hour_format: Option<TimeInputHourFormat>,
    is_mounted: bool,
) -> DisplayText {
    let cycle = hour_format.map(|format| match format {
        TimeInputHourFormat::TwelveHour => "h12",
        TimeInputHourFormat::TwentyFourHour => "h23",
    });
    let request = (date.to_owned(), time.to_owned(), locale.to_owned(), cycle);
    let mut formatted = use_signal(|| None::<(DisplayRequest, DisplayText)>);
    let mut request_id = use_signal(|| 0_u64);
    use_effect(use_reactive(
        (&request, &is_mounted),
        move |(request, is_mounted)| {
            let id = request_id.peek().wrapping_add(1);
            request_id.set(id);
            if !is_mounted || (request.0.is_empty() && request.1.is_empty()) {
                return;
            }
            if let Some(text) = format_native_display(&request)
                && *request_id.peek() == id
            {
                formatted.set(Some((request, text)));
            }
        },
    ));
    formatted
        .read()
        .as_ref()
        .filter(|(previous, _)| *previous == request)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
}

fn format_native_display(request: &DisplayRequest) -> Option<DisplayText> {
    #[cfg(target_arch = "wasm32")]
    {
        format_display(&request.0, &request.1, &request.2, request.3).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Native renderers have no browser Intl formatter; keep the existing
        // unformatted presentation until a client can resolve it.
        let _ = request;
        None
    }
}

/// A native selection can emit `input` and then `change` for the same value.
pub(super) fn observe_edit(
    mut last_input: Signal<Option<String>>,
    edit: Callback<String>,
    next: String,
    is_locked: bool,
    is_input_event: bool,
) {
    if is_locked {
        edit.call(next);
        return;
    }
    if is_input_event {
        // A partially edited native segment can expose an empty DOM value.
        // Only a change event should interpret that empty value as a clear.
        if next.is_empty() {
            last_input.set(None);
            return;
        }
        if last_input.peek().as_ref() == Some(&next) {
            return;
        }
        last_input.set(Some(next.clone()));
    } else if last_input.write().take().as_ref() == Some(&next) {
        return;
    }
    edit.call(next);
}

pub(super) fn restore_value(node: Signal<Option<MountedEvent>>, value: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(node) = node.peek().as_ref() {
        let data = node.data();
        if let Some(input) = data
            .downcast::<DomElement>()
            .and_then(|element| element.dyn_ref::<HtmlInputElement>())
            && input.value() != value
        {
            // Virtual DOM diffing cannot see edits refused without a prop change.
            input.set_value(value);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (node, value);
}
