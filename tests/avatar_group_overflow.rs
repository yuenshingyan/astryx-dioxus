use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{AvatarGroup, AvatarGroupOverflow, AvatarShape, AvatarSize};

#[test]
fn negative_count_is_clamped_and_owned_name_wins() {
    let html = render_element(
        rsx! { AvatarGroupOverflow { count: -3, "aria-label": "Ignored", id: "overflow" } },
    );
    for expected in [
        "<span",
        "role=\"img\"",
        "aria-label=\"0 more\"",
        "data-size=\"md\"",
        "data-shape=\"circle\"",
        "id=\"overflow\"",
        "+0",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("Ignored"));
    assert!(!html.contains("tabindex=") && !html.contains("data-avatar-item"));
}

#[test]
fn custom_content_keeps_count_name_and_caller_role() {
    let html = render_element(rsx! { AvatarGroupOverflow { count: 4912, role: "note", "Custom" } });
    assert!(
        html.contains("aria-label=\"4,912 more\"")
            && html.contains("role=\"note\"")
            && html.contains("Custom"),
        "{html}"
    );
    assert!(!html.contains("+4912"));
}

#[test]
fn custom_text_button_inherits_group_geometry_and_keeps_count_name() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AvatarGroup { size: AvatarSize::Small, shape: AvatarShape::Square,
                AvatarGroupOverflow { count: 12, on_click: |_| {}, "aria-label": "Ignored", "12+" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, button) = html
        .split_once("<button")
        .expect("clickable overflow should render a button");
    for expected in [
        "type=\"button\"",
        "data-avatar-item",
        "data-size=\"sm\"",
        "data-shape=\"square\"",
        "aria-label=\"12 more\"",
        "12+",
    ] {
        assert!(button.contains(expected), "{button}");
    }
    assert!(!button.contains("Ignored"));
}
