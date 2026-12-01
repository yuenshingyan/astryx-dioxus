use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::handle::CarouselHandle;
use crate::SpacingStep;
use crate::layout::padding::spacing_step_css;
use crate::use_snap_paging_hook::{SNAP_PAGING_MODULE, SnapPaging};

/// One carousel slide with a stable key for reconciliation.
#[derive(Clone, PartialEq)]
pub struct CarouselSlide {
    /// Unique identity within this carousel.
    pub key: String,
    /// Slide content.
    pub content: Element,
}

/// Horizontally scrollable slides with optional snapping and navigation buttons.
/// Keep content that every user must see outside the carousel.
#[component]
pub fn Carousel(
    #[props(default = "Carousel".to_owned())] label: String,
    slides: Vec<CarouselSlide>,
    #[props(default = SpacingStep::One)] gap: SpacingStep,
    #[props(default)] padding: Option<SpacingStep>,
    #[props(default)] has_snap: bool,
    #[props(default = true)] has_buttons: bool,
    /// Fade edges that have more slides beyond them.
    #[props(default = true)]
    has_edge_fade: bool,
    #[props(default = "Previous slides".to_owned())] previous_label: String,
    #[props(default = "Next slides".to_owned())] next_label: String,
    #[props(default)] slide_label: Option<Callback<(usize, usize), String>>,
    #[props(default)] class: String,
) -> Element {
    render_carousel(
        CarouselProps {
            label,
            slides,
            gap,
            padding,
            has_snap,
            has_buttons,
            has_edge_fade,
            previous_label,
            next_label,
            slide_label,
            class,
        },
        false,
        None,
        None,
    )
}

/// A [`Carousel`] whose `has_snap` takes the value from [`use_snap_paging`](crate::use_snap_paging).
/// The first paging value stays attached for the lifetime of this carousel.
/// Use this companion to keep existing boolean `CarouselProps` literals valid.
#[component]
pub fn CarouselWithSnapPaging(
    carousel: CarouselProps,
    has_snap: SnapPaging,
    #[props(default)] has_loop: bool,
    #[props(default)] on_ready: Option<Callback<CarouselHandle>>,
) -> Element {
    let paging = use_hook(|| has_snap);
    render_carousel(carousel, has_loop, on_ready, Some(paging))
}

/// A [`Carousel`] with optional wrap-around navigation and imperative control.
/// `on_ready` receives a handle on mount; the handle stops working on unmount.
#[component]
pub fn CarouselWithControls(
    carousel: CarouselProps,
    #[props(default)] has_loop: bool,
    #[props(default)] on_ready: Option<Callback<CarouselHandle>>,
) -> Element {
    render_carousel(carousel, has_loop, on_ready, None)
}

fn render_carousel(
    carousel: CarouselProps,
    has_loop: bool,
    on_ready: Option<Callback<CarouselHandle>>,
    paging: Option<SnapPaging>,
) -> Element {
    let CarouselProps {
        label,
        slides,
        gap,
        padding,
        has_snap,
        has_buttons,
        has_edge_fade,
        previous_label,
        next_label,
        slide_label,
        class,
    } = carousel;
    let id = use_hook(|| format!("astryx-carousel-{}", current_scope_id().0));
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let count = slides.len();
    let gap = spacing_step_css(gap);
    let padding = padding.map_or("0px", spacing_step_css);
    let pages = paging.map(|value| value.pages().as_str());
    rsx! {
        div { id, class: "astryx-carousel {class}", role: "region", "aria-roledescription": "carousel",
            "aria-label": label.clone(), style: "--_carousel-gap:{gap};--_carousel-padding:{padding}",
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let eval = document::eval(include_str!("carousel_scroll.js"));
                let _ = eval.send(mount_id.clone());
                controller.set(Some(eval));
                if let Some(on_ready) = on_ready {
                    let handle = CarouselHandle::new(mount_id.clone(), controller);
                    spawn(async move {
                        let mut eval = eval;
                        if let Ok(true) = eval.recv::<bool>().await {
                            on_ready.call(handle);
                        }
                    });
                }
            },
            div { class: "astryx-carousel__scroller", role: "group", "aria-label": label, tabindex: -1,
                "data-snap": (has_snap || pages.is_some()).then_some("true"),
                "data-snap-paging": pages,
                "data-snap-paging-module": pages.map(|_| SNAP_PAGING_MODULE.to_string()),
                "data-edge-fade": has_edge_fade.then_some("true"),
                "data-loop": has_loop.then_some("true"), "data-handle": on_ready.is_some().then_some("true"),
                for (index, slide) in slides.into_iter().enumerate() {
                    div { key: "{slide.key}", class: "astryx-carousel__slide", role: "group",
                        "aria-roledescription": "slide",
                        "aria-label": slide_label.map_or_else(|| format!("Slide {} of {count}", index + 1), |label| label.call((index + 1, count))),
                        {slide.content}
                    }
                }
            }
            if has_buttons {
                button { class: "astryx-carousel__button", r#type: "button", "data-carousel-step": "previous", hidden: true,
                    "aria-label": previous_label, span { "aria-hidden": "true", "‹" } }
                button { class: "astryx-carousel__button", r#type: "button", "data-carousel-step": "next", hidden: true,
                    "aria-label": next_label, span { "aria-hidden": "true", "›" } }
            }
        }
    }
}
