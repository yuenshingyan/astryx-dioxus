use dioxus::prelude::*;

use super::{LightboxSource, LightboxWithOptions};

/// Configuration for [`use_lightbox`]. Media is required; URLs remain caller-owned.
#[derive(Clone, PartialEq)]
pub struct UseLightboxOptions {
    /// One image/video or an ordered gallery.
    pub media: LightboxSource,
    /// Enable image zoom and pan. Videos always retain native controls.
    pub has_zoom: bool,
    /// Request video autoplay on opening, subject to browser policy.
    pub has_auto_play: bool,
}

impl UseLightboxOptions {
    /// Configure required media with zoom and autoplay disabled.
    pub fn new(media: impl Into<LightboxSource>) -> Self {
        Self {
            media: media.into(),
            has_zoom: false,
            has_auto_play: false,
        }
    }
}

/// Accessible attributes and activation handlers for a lightbox trigger.
#[derive(Clone, PartialEq)]
pub struct LightboxTriggerProps {
    /// Button semantics for a non-button trigger.
    pub role: &'static str,
    /// Keyboard tab stop.
    pub tab_index: i32,
    /// Popup kind.
    pub has_popup: &'static str,
    /// Click activation.
    pub onclick: EventHandler<MouseEvent>,
    /// Enter/Space activation, including default-action prevention.
    pub onkeydown: EventHandler<KeyboardEvent>,
}

/// Hook result. Render `element` once; do not keep separate visibility/index state.
#[derive(Clone)]
pub struct UseLightbox {
    /// Current visibility.
    pub is_open: bool,
    /// Current gallery index.
    pub index: usize,
    /// Pre-wired viewer.
    pub element: Element,
    open: Callback<Option<usize>>,
    close: Callback<()>,
}

impl UseLightbox {
    /// Open at the supplied index, or at zero with `None` (including after reopening).
    pub fn open(&self, index: Option<usize>) {
        self.open.call(index);
    }

    /// Dismiss without changing the gallery index.
    pub fn close(&self) {
        self.close.call(());
    }

    /// Accessible trigger wiring for the first item.
    pub fn trigger_props(&self) -> LightboxTriggerProps {
        self.get_trigger_props(0)
    }

    /// Accessible trigger wiring for a particular gallery item.
    pub fn get_trigger_props(&self, index: usize) -> LightboxTriggerProps {
        let open = self.open;
        LightboxTriggerProps {
            role: "button",
            tab_index: 0,
            has_popup: "dialog",
            onclick: Callback::new(move |_| open.call(Some(index))),
            onkeydown: Callback::new(move |event: KeyboardEvent| {
                if event.key() == Key::Enter || event.key() == Key::Character(" ".into()) {
                    event.prevent_default();
                    open.call(Some(index));
                }
            }),
        }
    }
}

/// Own lightbox visibility and gallery index, forwarding media and options to the viewer.
///
/// The configured viewer uses `LightboxItem` (the plain-text image/video API), not the
/// legacy image-only `LightboxMedia` rich-caption API. Images support optional zoom;
/// videos use native inline controls and opt-in autoplay.
pub fn use_lightbox(options: UseLightboxOptions) -> UseLightbox {
    let mut is_open = use_signal(|| false);
    let mut index = use_signal(|| 0);
    let open = use_callback(move |next: Option<usize>| {
        index.set(next.unwrap_or(0));
        is_open.set(true);
    });
    let close = use_callback(move |()| is_open.set(false));
    let element = rsx! {
        LightboxWithOptions {
            media: options.media,
            has_zoom: options.has_zoom,
            has_auto_play: options.has_auto_play,
            is_open: is_open(),
            index: index(),
            on_open_change: move |next| is_open.set(next),
            on_index_change: move |next| index.set(next),
        }
    };
    UseLightbox {
        is_open: is_open(),
        index: index(),
        element,
        open,
        close,
    }
}
