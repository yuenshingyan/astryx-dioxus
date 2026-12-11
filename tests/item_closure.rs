use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Item, ItemAlign, ItemDensity, ItemLayout, ItemTag};

#[test]
fn defaults_are_center_balanced_stacked_div() {
    let html =
        render_element(rsx! { Item { label: "Label", description: Some("Details".into()) } });
    assert!(html.starts_with("<div "), "{html}");
    for attribute in [
        "data-align=\"center\"",
        "data-density=\"balanced\"",
        "data-layout=\"stacked\"",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    assert!(!html.contains("tabindex"), "{html}");
}

#[test]
fn alignment_and_density_variants_reach_the_row() {
    for (align, name) in [
        (ItemAlign::Center, "center"),
        (ItemAlign::Start, "start"),
        (ItemAlign::FirstLine, "first-line"),
    ] {
        let html = render_element(rsx! { Item { label: "Label", align } });
        assert!(html.contains(&format!("data-align=\"{name}\"")), "{html}");
    }
    for (density, name) in [
        (ItemDensity::Compact, "compact"),
        (ItemDensity::Balanced, "balanced"),
        (ItemDensity::Spacious, "spacious"),
    ] {
        let html = render_element(rsx! { Item { label: "Label", density } });
        assert!(html.contains(&format!("data-density=\"{name}\"")), "{html}");
    }
}

#[test]
fn inline_clamps_rich_text_and_empty_description_falls_back_to_stacked() {
    let html = render_element(rsx! {
        Item { label: rsx! { strong { "Label" } }, layout: ItemLayout::Inline,
            description: Some(rsx! { em { "Details" } }.into()),
            label_lines: 3, description_lines: 4,
        }
    });
    assert!(html.contains("data-layout=\"inline\""), "{html}");
    assert_eq!(html.matches("data-clamp=\"single\"").count(), 2, "{html}");
    assert!(!html.contains("-webkit-line-clamp"), "{html}");
    let empty = render_element(rsx! {
        Item { label: "Label", layout: ItemLayout::Inline, description: Some("".into()) }
    });
    assert!(empty.contains("data-layout=\"stacked\""), "{empty}");
    assert!(!empty.contains("astryx-item__description"), "{empty}");
}

#[test]
fn native_roots_preserve_semantics_without_adding_interaction() {
    for (tag, name) in [
        (ItemTag::Div, "div"),
        (ItemTag::Li, "li"),
        (ItemTag::Span, "span"),
    ] {
        let html = render_element(rsx! {
            Item { tag, id: "root", label: "Label", "aria-label": "Accessible row" }
        });
        assert!(html.starts_with(&format!("<{name} ")), "{html}");
        assert!(html.ends_with(&format!("</{name}>")), "{html}");
        assert!(html.contains("id=\"root\""), "{html}");
        assert!(html.contains("aria-label=\"Accessible row\""), "{html}");
        assert!(
            !html.contains("tabindex") && !html.contains("<button"),
            "{html}"
        );
    }
}
