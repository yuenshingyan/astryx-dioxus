use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::js_sys::RegExp;
use web_sys::{Window, window};

use super::reveal::Reveal;
use super::{StreamingTextSpeed, tick_ms};
use crate::{ThemeName, use_media_query};

thread_local! {
    // Use the browser's Unicode property tables for this one classification,
    // not Rust's broader Alphabetic property. The source tests one UTF-16 unit.
    static LETTER_OR_NUMBER: RegExp = RegExp::new(r"[\p{L}\p{N}]", "u");
}

fn is_letter_or_number(unit: u16) -> bool {
    char::from_u32(u32::from(unit)).is_some_and(|scalar| {
        LETTER_OR_NUMBER.with(|class| class.test(scalar.encode_utf8(&mut [0; 4])))
    })
}

struct Stream {
    view: Option<Window>,
    reveal: RefCell<Reveal>,
    frame: Cell<Option<i32>>,
    on_frame: Closure<dyn Fn(f64)>,
    is_disposed: Cell<bool>,
    displayed: Signal<String>,
}

impl Stream {
    fn new(displayed: Signal<String>) -> Rc<Self> {
        Rc::new_cyclic(|stream: &Weak<Self>| {
            let weak = stream.clone();
            Self {
                view: window(),
                reveal: RefCell::new(Reveal::default()),
                frame: Cell::new(None),
                on_frame: Closure::own_aborting(move |now| {
                    if let Some(stream) = weak.upgrade() {
                        stream.tick(now);
                    }
                }),
                is_disposed: Cell::new(false),
                displayed,
            }
        })
    }

    fn update(&self, target: &str, cadence: Option<f64>, is_fast: bool) {
        if self.is_disposed.get() {
            return;
        }
        let update = self
            .reveal
            .borrow_mut()
            .update(target, cadence, is_fast, is_letter_or_number);
        if update.should_cancel_frame {
            self.cancel_frame();
        }
        self.publish(update.published);
        self.schedule();
    }

    fn tick(&self, now: f64) {
        self.frame.set(None);
        if self.is_disposed.get() {
            return;
        }
        let revealed = self.reveal.borrow_mut().tick(now, is_letter_or_number);
        self.publish(revealed);
        self.schedule();
    }

    fn publish(&self, revealed: Option<String>) {
        if let Some(text) = revealed {
            let mut displayed = self.displayed;
            displayed.set(text);
        }
    }

    fn schedule(&self) {
        if !self.is_disposed.get()
            && self.frame.get().is_none()
            && self.reveal.borrow().has_pending_boundary()
            && let Some(view) = &self.view
        {
            self.frame.set(
                view.request_animation_frame(self.on_frame.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn cancel_frame(&self) {
        if let Some(frame) = self.frame.take()
            && let Some(view) = &self.view
        {
            let _ = view.cancel_animation_frame(frame);
        }
    }

    fn dispose(&self) {
        self.is_disposed.set(true);
        self.cancel_frame();
    }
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
    let cadence = if is_streaming && !prefers_reduced_motion {
        tick_ms(speed, duration)
    } else {
        None
    };
    let displayed = use_signal(String::new);
    let stream = use_hook(move || Stream::new(displayed));
    let cleanup = Rc::clone(&stream);
    use_drop(move || cleanup.dispose());

    let inputs = (
        target_text.to_owned(),
        cadence,
        speed == StreamingTextSpeed::Fast,
    );
    use_effect(use_reactive(&inputs, move |(target, cadence, is_fast)| {
        stream.update(&target, cadence, is_fast);
    }));

    if cadence.is_none() {
        return target_text.to_owned();
    }
    let displayed = displayed.read();
    if target_text.starts_with(displayed.as_str()) {
        displayed.clone()
    } else {
        String::new()
    }
}
