use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen};

use crate::{ThemeName, use_media_query};

use super::{StreamingTextSpeed, tick_ms};

#[wasm_bindgen(module = "/src/utils/use_streaming_text.js")]
extern "C" {
    type StreamingTextController;

    #[wasm_bindgen(js_name = createStreamingText)]
    fn create_streaming_text(on_reveal: &Closure<dyn FnMut(String)>) -> StreamingTextController;

    #[wasm_bindgen(method)]
    fn update(this: &StreamingTextController, target: &str, tick_ms: f64, is_fast: bool);

    #[wasm_bindgen(method)]
    fn disconnect(this: &StreamingTextController);
}

struct Stream {
    controller: StreamingTextController,
    _on_reveal: Closure<dyn FnMut(String)>,
}

pub(super) fn use_browser_stream(
    target_text: &str,
    is_streaming: bool,
    speed: StreamingTextSpeed,
) -> String {
    let theme = ThemeName::use_theme();
    let prefers_reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");
    let duration = theme
        .as_ref()
        .and_then(|theme| theme.token("--duration-fast-min"));
    let tick_ms = if is_streaming && !prefers_reduced_motion {
        tick_ms(speed, duration)
    } else {
        None
    };
    let mut displayed = use_signal(String::new);
    let stream = use_hook(move || {
        let on_reveal = Closure::<dyn FnMut(String)>::new(move |text| displayed.set(text));
        Rc::new(Stream {
            controller: create_streaming_text(&on_reveal),
            _on_reveal: on_reveal,
        })
    });
    let cleanup = Rc::clone(&stream);
    use_drop(move || cleanup.controller.disconnect());

    let inputs = (
        target_text.to_owned(),
        tick_ms.unwrap_or_default(),
        speed == StreamingTextSpeed::Fast,
    );
    use_effect(use_reactive(&inputs, move |(target, tick_ms, is_fast)| {
        stream.controller.update(&target, tick_ms, is_fast);
    }));

    if tick_ms.is_none() {
        return target_text.to_owned();
    }
    let displayed = displayed.read();
    if target_text.starts_with(displayed.as_str()) {
        displayed.clone()
    } else {
        String::new()
    }
}
