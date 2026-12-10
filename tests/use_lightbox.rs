use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    LightboxItem, LightboxMediaType, UseLightbox, UseLightboxOptions, use_lightbox,
};

type HookSlot = Rc<RefCell<Option<UseLightbox>>>;

fn harness((options, slot): (UseLightboxOptions, HookSlot)) -> Element {
    let lightbox = use_lightbox(options);
    let element = lightbox.element.clone();
    slot.replace(Some(lightbox));
    element
}

fn mount(options: UseLightboxOptions) -> (VirtualDom, HookSlot) {
    let slot = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(harness, (options, slot.clone()));
    dom.rebuild_in_place();
    (dom, slot)
}

fn act(dom: &mut VirtualDom, slot: &HookSlot, action: impl FnOnce(UseLightbox)) {
    let handle = slot.borrow().as_ref().expect("mounted hook").clone();
    dom.in_runtime(|| action(handle));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();
}

#[test]
fn hook_owns_visibility_index_and_reopening_defaults_to_zero() {
    let options = UseLightboxOptions::new([
        LightboxItem::image("/caller-first.png", "First"),
        LightboxItem::image("/caller-second.png", "Second"),
    ]);
    let (mut dom, slot) = mount(options);
    assert!(!slot.borrow().as_ref().unwrap().is_open);
    assert_eq!(slot.borrow().as_ref().unwrap().index, 0);
    assert!(!render(&dom).contains("<img"));

    act(&mut dom, &slot, |hook| hook.open(Some(1)));
    assert!(slot.borrow().as_ref().unwrap().is_open);
    assert_eq!(slot.borrow().as_ref().unwrap().index, 1);
    let html = render(&dom);
    assert!(html.contains("src=\"/caller-second.png\""), "{html}");
    assert!(html.contains("2 / 2"), "{html}");
    assert!(!html.contains("src=\"/caller-first.png\""), "{html}");

    act(&mut dom, &slot, |hook| hook.close());
    assert!(!slot.borrow().as_ref().unwrap().is_open);
    assert_eq!(slot.borrow().as_ref().unwrap().index, 1);
    assert!(!render(&dom).contains("<img"));

    act(&mut dom, &slot, |hook| hook.open(None));
    assert_eq!(slot.borrow().as_ref().unwrap().index, 0);
    let html = render(&dom);
    assert!(html.contains("src=\"/caller-first.png\""), "{html}");
    assert!(html.contains("1 / 2"), "{html}");
}

#[test]
fn hook_accepts_single_media_and_forwards_image_zoom_defaults_and_opt_in() {
    for has_zoom in [false, true] {
        let mut options = UseLightboxOptions::new(LightboxItem::image("/custom.png", "Custom"));
        assert!(!options.has_zoom);
        assert!(!options.has_auto_play);
        options.has_zoom = has_zoom;
        let (mut dom, slot) = mount(options);
        act(&mut dom, &slot, |hook| hook.open(None));
        let html = render(&dom);
        assert!(html.contains("src=\"/custom.png\""), "{html}");
        assert!(html.contains("alt=\"Custom\""), "{html}");
        assert!(
            html.contains(&format!("data-zoom=\"{has_zoom}\"")),
            "{html}"
        );
        assert!(!html.contains("astryx-lightbox__navigation"), "{html}");
    }
}

#[test]
fn hook_forwards_video_autoplay_only_on_open_and_never_enables_video_zoom() {
    for has_auto_play in [false, true] {
        let mut options = UseLightboxOptions::new(LightboxItem {
            media_type: LightboxMediaType::Video,
            ..LightboxItem::image("/caller-video.mp4", "Caller video")
        });
        options.has_auto_play = has_auto_play;
        options.has_zoom = true;
        let (mut dom, slot) = mount(options);
        assert!(!render(&dom).contains("<video"));
        act(&mut dom, &slot, |hook| hook.open(None));
        let html = render(&dom);
        assert!(html.contains("src=\"/caller-video.mp4\""), "{html}");
        assert!(html.contains("aria-label=\"Caller video\""), "{html}");
        assert!(html.contains(" controls"), "{html}");
        assert!(html.contains(" playsinline"), "{html}");
        assert_eq!(html.contains(" autoplay"), has_auto_play, "{html}");
        assert!(html.contains("data-zoom=\"false\""), "{html}");
        act(&mut dom, &slot, |hook| hook.close());
        assert!(!render(&dom).contains("<video"));
    }
}

#[test]
fn hook_trigger_contract_has_button_semantics_and_indexed_wiring() {
    fn app() -> Element {
        let hook = use_lightbox(UseLightboxOptions::new([
            LightboxItem::image("/first.png", "First"),
            LightboxItem::image("/second.png", "Second"),
        ]));
        let triggers = [hook.trigger_props(), hook.get_trigger_props(1)];
        let viewer = hook.element;
        rsx! {
            for (index, trigger) in triggers.into_iter().enumerate() {
                div {
                    id: "trigger-{index}",
                    role: trigger.role,
                    tabindex: trigger.tab_index,
                    "aria-haspopup": trigger.has_popup,
                    onclick: trigger.onclick,
                    onkeydown: trigger.onkeydown,
                    "Open media"
                }
            }
            {viewer}
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("role=\"button\"").count(), 2, "{html}");
    let tab_stops = html
        .split_ascii_whitespace()
        .filter_map(|attribute| attribute.strip_prefix("tabindex="))
        .filter(|value| value.trim_matches('"') == "0")
        .count();
    assert_eq!(tab_stops, 2, "{html}");
    assert_eq!(
        html.matches("aria-haspopup=\"dialog\"").count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches("<dialog").count(), 1, "{html}");
    assert!(!html.contains("<img"), "{html}");
}
