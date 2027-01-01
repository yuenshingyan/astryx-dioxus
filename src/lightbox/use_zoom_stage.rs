use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
pub(super) const ZOOM_DISMISSING_ATTRIBUTE: &str = "data-zoom-dismissing";

#[cfg(target_arch = "wasm32")]
use self::browser::use_stage_mount;

#[component]
pub(super) fn LightboxStage(
    children: Element,
    is_gallery: bool,
    has_zoom: bool,
    zoom_label: String,
    media_key: String,
    on_navigate: EventHandler<isize>,
    on_dismiss: EventHandler<()>,
    dismissal_answer: u64,
) -> Element {
    let owner = use_hook(|| format!("astryx-lightbox-stage-{}", current_scope_id().0));
    #[cfg(target_arch = "wasm32")]
    let mount = use_stage_mount(on_navigate, on_dismiss, dismissal_answer);
    #[cfg(not(target_arch = "wasm32"))]
    let mount = {
        let _ = (on_navigate, on_dismiss, dismissal_answer);
        |_: MountedEvent| {}
    };
    rsx! {
        div {
            class: "astryx-lightbox__stage",
            "data-astryx-lightbox-stage": owner,
            "data-gallery": is_gallery.to_string(),
            "data-media-key": media_key,
            "data-zoom": has_zoom.to_string(),
            tabindex: has_zoom.then_some("0"),
            role: has_zoom.then_some("button"),
            "aria-label": has_zoom.then_some(zoom_label),
            onmounted: mount,
            {children}
        }
    }
}
