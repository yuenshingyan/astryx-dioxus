use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[component]
pub(super) fn LightboxStage(
    children: Element,
    is_gallery: bool,
    has_zoom: bool,
    zoom_label: String,
    media_key: String,
    on_navigate: EventHandler<isize>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let owner = use_hook(|| format!("astryx-lightbox-stage-{}", current_scope_id().0));
    let mount_owner = owner.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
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
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(include_str!("use_zoom_stage.js"));
                let _ = eval.send(mount_owner.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(action) = eval.recv::<isize>().await {
                        match action {
                            0 => on_dismiss.call(()),
                            -1 | 1 => on_navigate.call(action),
                            _ => {},
                        }
                    }
                });
            },
            {children}
        }
    }
}
