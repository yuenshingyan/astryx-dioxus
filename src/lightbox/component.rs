use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::use_zoom_stage::LightboxStage;
use crate::i18n::use_message;
use crate::{
    Button, ButtonVariant, Dialog, DialogVariant, Link, MediaTheme, MediaThemeMode, Text,
    TextColor, TextTag, TextType, use_truncation,
};

const CAPTION_LINES: u32 = 2;

/// An image and its accessible description for the lightbox.
#[derive(Clone, PartialEq)]
pub struct LightboxMedia {
    /// Image resource URL supplied by the caller.
    pub src: String,
    /// Text alternative for the image.
    pub alt: String,
    /// Optional caption. Captions that exceed two lines can be expanded.
    pub caption: Option<Element>,
}

/// A controlled fullscreen viewer for a single image.
#[component]
pub fn Lightbox(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    media: LightboxMedia,
    #[props(default = "Media viewer".to_owned())] label: String,
    #[props(default = "Close".to_owned())] close_label: String,
) -> Element {
    let media = ViewerMedia {
        src: media.src,
        alt: media.alt,
        caption: media.caption,
        media_type: LightboxMediaType::Image,
    };
    rsx! {
        LightboxViewer { is_open, on_open_change, label, close_label, media }
    }
}

/// The kind of resource shown in the lightbox.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LightboxMediaType {
    /// A fitted image, optionally zoomable.
    #[default]
    Image,
    /// A video with native playback controls.
    Video,
}

/// A media resource with a required accessible description and an optional plain-text caption.
#[derive(Clone, PartialEq, Eq)]
pub struct LightboxItem {
    /// Image or video URL.
    pub src: String,
    /// Text alternative (or the video player's accessible name).
    pub alt: String,
    /// Plain-text caption displayed beneath the media.
    pub caption: Option<String>,
    /// Resource kind; defaults to image when using [`Self::image`].
    pub media_type: LightboxMediaType,
}

impl LightboxItem {
    /// Create an image without a caption.
    pub fn image(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            caption: None,
            media_type: LightboxMediaType::Image,
        }
    }
}

/// A standalone item or an ordered gallery.
#[derive(Clone, PartialEq, Eq)]
pub enum LightboxSource {
    /// A single item without gallery navigation.
    Single(LightboxItem),
    /// A gallery, with navigation when it contains at least two items.
    Gallery(Vec<LightboxItem>),
}

impl From<LightboxItem> for LightboxSource {
    fn from(item: LightboxItem) -> Self {
        Self::Single(item)
    }
}

impl From<Vec<LightboxItem>> for LightboxSource {
    fn from(items: Vec<LightboxItem>) -> Self {
        Self::Gallery(items)
    }
}

impl<const N: usize> From<[LightboxItem; N]> for LightboxSource {
    fn from(items: [LightboxItem; N]) -> Self {
        Self::Gallery(Vec::from(items))
    }
}

/// A controlled fullscreen image, video, or gallery viewer.
///
/// Supply `index` to control the active gallery item, or `default_index` to set its initial
/// value and let the viewer manage it. Navigation requests stay within the gallery bounds.
#[component]
pub fn LightboxWithOptions(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    #[props(into)] media: LightboxSource,
    #[props(default)] index: Option<usize>,
    #[props(default)] on_index_change: Option<EventHandler<usize>>,
    #[props(default)] default_index: usize,
    #[props(default)] has_zoom: bool,
    #[props(default)] has_auto_play: bool,
    #[props(default = "Media viewer".to_owned())] label: String,
    #[props(default = "Close".to_owned())] close_label: String,
) -> Element {
    let mut internal_index = use_signal(|| default_index);
    let (item, position) = match media {
        LightboxSource::Single(item) => (item, None),
        LightboxSource::Gallery(items) => {
            let len = items.len();
            let current = index
                .unwrap_or_else(&*internal_index)
                .min(len.saturating_sub(1));
            let Some(item) = items.into_iter().nth(current) else {
                return rsx! {};
            };
            (item, (len > 1).then_some((current, len)))
        }
    };
    let change_index = move |next| {
        if index.is_none() {
            internal_index.set(next);
        }
        if let Some(handler) = on_index_change {
            handler.call(next);
        }
    };
    let media = ViewerMedia {
        src: item.src,
        alt: item.alt,
        caption: item.caption.map(|caption| rsx! { "{caption}" }),
        media_type: item.media_type,
    };
    rsx! {
        LightboxViewer { is_open, on_open_change, label, close_label, media,
            position, change_index, has_zoom, has_auto_play,
        }
    }
}

#[derive(Clone, PartialEq)]
struct ViewerMedia {
    src: String,
    alt: String,
    caption: Option<Element>,
    media_type: LightboxMediaType,
}

#[component]
fn LightboxViewer(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    label: String,
    close_label: String,
    media: ViewerMedia,
    #[props(default)] position: Option<(usize, usize)>,
    #[props(default)] change_index: Option<EventHandler<usize>>,
    #[props(default)] has_zoom: bool,
    #[props(default)] has_auto_play: bool,
) -> Element {
    let mut dismissal_answer = use_signal(|| 0_u64);
    let caption_id = use_hook(|| format!("astryx-lightbox-caption-{}", current_scope_id().0));
    let described_by = (is_open && media.caption.is_some()).then(|| caption_id.clone());
    let previous = use_message("@astryx.lightbox.previous", "Previous");
    let next = use_message("@astryx.lightbox.next", "Next");
    let zoom_action = use_message("@astryx.lightbox.zoom", "Toggle image zoom");
    let zoom_label = format!("{} — {zoom_action}", media.alt);
    let can_prev = position.is_some_and(|(index, _)| index > 0);
    let can_next = position.is_some_and(|(index, len)| index + 1 < len);
    let navigate = use_callback(move |step: isize| {
        if let (Some((index, len)), Some(change_index)) = (position, change_index)
            && let Some(target) = index.checked_add_signed(step)
            && target < len
        {
            change_index.call(target);
        }
    });
    let is_video = media.media_type == LightboxMediaType::Video;
    let media_key = format!(
        "{}-{}-{}",
        position.map_or(0, |(index, _)| index),
        is_video,
        media.src
    );
    rsx! {
        Dialog { is_open, on_open_change, label, variant: DialogVariant::Fullscreen,
            class: "astryx-lightbox", "aria-describedby": described_by,
            div { class: "astryx-lightbox__toolbar",
                Button { label: close_label, variant: ButtonVariant::Ghost, "data-autofocus": "lightbox-close",
                    onclick: move |_| on_open_change.call(false),
                }
            }
            if is_open {
                figure { class: "astryx-lightbox__figure",
                    LightboxStage {
                        is_gallery: position.is_some(),
                        has_zoom: has_zoom && !is_video,
                        zoom_label,
                        media_key: media_key.clone(),
                        on_navigate: navigate,
                        dismissal_answer:dismissal_answer(),
                        on_dismiss: move |()| {
                            on_open_change.call(false);
                            dismissal_answer.with_mut(|answer|*answer=answer.wrapping_add(1));
                        },
                        if is_video {
                            video { key: "{media_key}", class: "astryx-lightbox__video", src: media.src,
                                "aria-label": media.alt, controls: true, autoplay: has_auto_play,
                                playsinline: true, preload: "metadata",
                            }
                        } else {
                            img { key: "{media_key}", class: "astryx-lightbox__image", src: media.src,
                                alt: media.alt, draggable: "false",
                            }
                        }
                    }
                    if let Some(caption) = media.caption {
                        LightboxCaption { key: "{media_key}", id: caption_id, caption }
                    }
                }
                if let Some((index, len)) = position {
                    div { class: "astryx-lightbox__navigation",
                        Button { label: previous, variant: ButtonVariant::Ghost,
                            is_disabled: !can_prev, onclick: move |_| navigate.call(-1),
                        }
                        span { role: "status", "{index + 1} / {len}" }
                        Button { label: next, variant: ButtonVariant::Ghost,
                            is_disabled: !can_next, onclick: move |_| navigate.call(1),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LightboxCaption(id: String, caption: Element) -> Element {
    let mut expanded = use_signal(|| false);
    let is_expanded = expanded();
    // Measure only the caption, not the action, so showing More cannot cause overflow.
    let truncation = use_truncation(id.clone(), CAPTION_LINES, is_expanded);
    let has_toggle = is_expanded || (truncation.is_truncated)();
    let more = use_message("@astryx.lightbox.captionMore", "more");
    let less = use_message("@astryx.lightbox.captionLess", "less");
    let toggle_label = if is_expanded { less } else { more };

    rsx! {
        figcaption {
            class: "astryx-lightbox__caption",
            "data-expanded": is_expanded.to_string(),
            "data-disclosure": has_toggle.to_string(),
            MediaTheme { mode: MediaThemeMode::Dark,
                div { class: "astryx-lightbox__caption-panel",
                    div {
                        id: id.clone(),
                        class: "astryx-lightbox__caption-text",
                        "data-astryx-truncation-id": id.clone(),
                        tabindex: is_expanded.then_some("0"),
                        onmounted: truncation.onmounted,
                        Text {
                            tag: TextTag::Div,
                            text_type: TextType::BODY,
                            max_lines: if is_expanded { 0 } else { CAPTION_LINES },
                            // Dioxus can retain the old inline declaration when style becomes empty.
                            style: if is_expanded { "-webkit-line-clamp:none" } else { "" },
                            has_truncate_tooltip: false,
                            {caption}
                        }
                    }
                    div { class: "astryx-lightbox__caption-action", hidden: !has_toggle,
                        Link {
                            text_type: TextType::INHERIT,
                            color: TextColor::INHERIT,
                            has_underline: true,
                            "aria-controls": id.clone(),
                            "aria-expanded": is_expanded.to_string(),
                            onclick: move |_| expanded.toggle(),
                            "{toggle_label}"
                        }
                    }
                }
            }
        }
    }
}
