use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Avatar, AvatarGroup, AvatarGroupOverflow, AvatarPixelSize, AvatarShape, AvatarSize,
};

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
fn static_overflow_inherits_each_group_shape_and_numeric_size() {
    for (shape, selector) in [
        (AvatarShape::Circle, "circle"),
        (AvatarShape::Rounded, "rounded"),
        (AvatarShape::Square, "square"),
    ] {
        let html = render_element(rsx! {
            AvatarGroup { size: AvatarSize::Pixels(AvatarPixelSize::Px64), shape,
                AvatarGroupOverflow { count: 5 }
            }
        });
        let (_, overflow) = html.split_once("<span").expect("static overflow span");
        for expected in [
            format!("data-shape=\"{selector}\""),
            "--_avatar-overflow-size:64px".to_string(),
            "--_avatar-group-overlap:-16px".to_string(),
            "aria-label=\"5 more\"".to_string(),
            "+5".to_string(),
        ] {
            assert!(overflow.contains(&expected), "{overflow}");
        }
        assert!(!overflow.contains("tabindex="));
        assert!(!overflow.contains("data-avatar-item"));
    }
}

#[test]
fn consistent_localized_label_is_independent_of_short_custom_text() {
    let html = render_element(rsx! {
        AvatarGroupOverflow { count: 12, label: "12 additional members", "12+" }
    });
    assert!(
        html.contains("aria-label=\"12 additional members\""),
        "{html}"
    );
    assert!(html.contains("12+"), "{html}");
    assert!(!html.contains("+12"));
}

#[test]
fn caller_slice_computes_default_hidden_count_and_preserves_order() {
    let names = ["Alex", "Ann", "Carol", "Gina", "Eve"];
    let (visible, hidden) = names.split_at(3);
    let html = render_element(rsx! {
        AvatarGroup {
            for &name in visible {
                Avatar { name }
            }
            AvatarGroupOverflow { count: hidden.len() as i64 }
        }
    });
    assert_eq!(html.matches("astryx-avatar--public").count(), 3, "{html}");
    let alex = html.find("aria-label=\"Alex\"").expect("first avatar");
    let ann = html.find("aria-label=\"Ann\"").expect("second avatar");
    let carol = html.find("aria-label=\"Carol\"").expect("third avatar");
    let overflow = html.find("aria-label=\"2 more\"").expect("computed count");
    assert!(alex < ann && ann < carol && carol < overflow, "{html}");
    assert!(html.contains("+2"), "{html}");
    assert!(!html.contains("Gina") && !html.contains("Eve"), "{html}");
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
