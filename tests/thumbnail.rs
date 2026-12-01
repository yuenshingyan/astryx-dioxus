use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{Thumbnail, ThumbnailRemoveVisibility};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn decorative_image_and_separate_disabled_actions() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Thumbnail {
            src: "/image.png", label: "Receipt", is_disabled: true, on_click: |_| {}, on_remove: |_| {},
        } }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for expected in [
        "role=\"group\"",
        "aria-label=\"Receipt\"",
        "aria-label=\"Open Receipt\"",
        "aria-label=\"Remove Receipt\"",
        "role=\"presentation\"",
        "alt=\"\"",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    let image = html
        .split("<img")
        .nth(1)
        .unwrap()
        .split('>')
        .next()
        .unwrap();
    assert!(image.contains("aria-hidden=\"true\""), "{html}");
    assert_eq!(html.matches("<button").count(), 2);
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2);
    assert!(
        !html.contains(" disabled=") && !html.contains(" disabled>"),
        "{html}"
    );
}

#[test]
fn caller_name_does_not_replace_group_role_or_action_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Thumbnail {
            label: "Receipt", role: "img", "aria-label": "Attachment", on_click: |_| {}, on_remove: |_| {},
        } }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let (root, _) = html.split_once('>').expect("thumbnail opening tag");
    assert!(root.contains("role=\"group\""), "{html}");
    assert_eq!(root.matches(" role=").count(), 1, "{html}");
    assert!(root.contains("aria-label=\"Attachment\""), "{html}");
    assert!(html.contains("aria-label=\"Open Receipt\""), "{html}");
    assert!(html.contains("aria-label=\"Remove Receipt\""), "{html}");
}

#[test]
fn caller_labelledby_reaches_the_group() {
    let html = render_element(rsx! { Thumbnail {
        alt: "A receipt", role: "presentation", "aria-labelledby": "attachment-caption",
    } });
    let (root, _) = html.split_once('>').expect("thumbnail opening tag");
    assert!(root.contains("role=\"group\""), "{html}");
    assert_eq!(root.matches(" role=").count(), 1, "{html}");
    assert!(
        root.contains("aria-labelledby=\"attachment-caption\""),
        "{html}"
    );
    assert!(!root.contains("aria-label="), "{html}");
}

#[test]
fn upload_keeps_named_image_and_hides_spinner_semantics() {
    let html = render_element(rsx! { Thumbnail {
        src: "/image.png", alt: "A receipt", label: "Receipt", is_loading: true,
    } });
    assert!(html.contains("aria-label=\"Receipt — A receipt\""));
    assert!(html.contains("alt=\"A receipt\"") && html.contains("astryx-thumbnail__upload"));
    assert!(html.contains("astryx-spinner") && !html.contains("astryx-skeleton"));
    assert!(!html.contains("role=\"presentation\"") && !html.contains("role=\"progressbar\""));
}

#[test]
fn no_source_displays_placeholder_or_skeleton() {
    let idle = render_element(rsx! { Thumbnail {} });
    assert!(idle.contains("astryx-thumbnail__placeholder") && idle.contains("<svg"));
    assert!(!idle.contains("astryx-skeleton") && !idle.contains("aria-disabled"));

    let loading = render_element(rsx! { Thumbnail { is_loading: true } });
    assert!(loading.contains("astryx-skeleton"));
    for unexpected in [
        "astryx-thumbnail__placeholder",
        "astryx-thumbnail__upload",
        "<img",
    ] {
        assert!(!loading.contains(unexpected), "{loading}");
    }
}

#[test]
fn remove_reveal_mode_requires_remove_action() {
    let no_action = render_element(rsx! { Thumbnail {
        src: "/image.png", alt: "A receipt", show_remove_on: ThumbnailRemoveVisibility::Always,
    } });
    assert!(!no_action.contains("<button") && !no_action.contains("data-reveal"));

    let hover = render_app(|| rsx! { Thumbnail { on_remove: |_| {} } });
    let explicit_hover = render_app(|| {
        rsx! { Thumbnail {
            on_remove: |_| {}, show_remove_on: ThumbnailRemoveVisibility::Hover,
        } }
    });
    for html in [hover, explicit_hover] {
        assert_eq!(html.matches("<button").count(), 1);
        assert!(html.contains("data-reveal=\"hover\"") && !html.contains("aria-disabled"));
    }

    let always = render_app(|| {
        rsx! { Thumbnail {
            on_remove: |_| {}, show_remove_on: ThumbnailRemoveVisibility::Always,
            is_loading: false, is_disabled: false,
        } }
    });
    assert_eq!(always.matches("<button").count(), 1);
    assert!(!always.contains("data-reveal") && !always.contains("aria-disabled"));
}
