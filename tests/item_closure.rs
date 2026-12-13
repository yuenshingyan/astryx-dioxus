use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    ClickableContainerRef, Item, ItemAlign, ItemDensity, ItemLabel, ItemLayout, ItemTag,
};

// Build callback props inside the runtime, not while constructing the test's RSX.
fn render_component(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn delegated_row_ignores_own_actions_and_adds_no_control_or_tab_stop() {
    fn fixture() -> Element {
        let reference = use_signal(ClickableContainerRef::default);
        rsx! {
            Item { label: "Choose", interactive_ref: reference,
                onclick: |_| {}, href: "https://example.com/ignored",
                start_content: rsx! { input { r#type: "checkbox", "aria-label": "Choose" } },
            }
        }
    }
    let html = render_component(fixture);
    assert_eq!(html.matches("<input").count(), 1, "{html}");
    assert!(html.contains("data-pressable-container=\"true\""), "{html}");
    assert!(html.contains("class=\"astryx-item__content\""), "{html}");
    for forbidden in [
        "<button",
        "<a ",
        "href=",
        "tabindex=",
        "astryx-item__action",
    ] {
        assert!(!html.contains(forbidden), "{forbidden}: {html}");
    }
}

#[test]
fn state_flags_default_false_and_true_publish_selection_and_disabled_semantics() {
    let default = render_element(rsx! { Item { label: "Default" } });
    for attribute in [
        "data-highlighted=",
        "data-selected=",
        "data-disabled=",
        "aria-disabled=",
        "aria-current=",
        "aria-selected=",
    ] {
        assert!(!default.contains(attribute), "{default}");
    }
    for (name, html) in [
        (
            "highlighted",
            render_element(rsx! { Item { label: "Highlighted", is_highlighted: true } }),
        ),
        (
            "selected",
            render_element(rsx! { Item { label: "Selected", is_selected: true } }),
        ),
        (
            "disabled",
            render_element(rsx! { Item { label: "Disabled", is_disabled: true } }),
        ),
    ] {
        assert!(html.contains(&format!("data-{name}=\"{name}\"")), "{html}");
    }
    let selected = render_element(rsx! { Item { label: "Selected", is_selected: true } });
    assert!(selected.contains("aria-current=\"true\""), "{selected}");
    assert!(!selected.contains("aria-selected"), "{selected}");
    let option =
        render_element(rsx! { Item { label: "Option", role: "option", is_selected: true } });
    assert!(option.contains("aria-selected=\"true\""), "{option}");
    assert!(!option.contains("aria-current"), "{option}");
    let current =
        render_element(rsx! { Item { label: "Page", is_selected: true, "aria-current": "page" } });
    assert!(current.contains("aria-current=\"page\""), "{current}");
}

#[test]
fn arbitrary_line_counts_apply_to_both_plain_and_rich_content() {
    for count in [2_u32, 7, 19, 127] {
        for is_rich in [false, true] {
            let label = if is_rich {
                ItemLabel::Rich(rsx! { strong { "Title" } })
            } else {
                "Title".into()
            };
            let description = if is_rich {
                ItemLabel::Rich(rsx! { em { "Details" } })
            } else {
                "Details".into()
            };
            let html = render_element(
                rsx! { Item { label, description: Some(description), label_lines: count, description_lines: count + 1 } },
            );
            assert_eq!(html.matches("data-clamp=\"multi\"").count(), 2, "{html}");
            assert!(
                html.contains(&format!("-webkit-line-clamp:{count};")),
                "{html}"
            );
            assert!(
                html.contains(&format!("-webkit-line-clamp:{};", count + 1)),
                "{html}"
            );
        }
    }
}

#[test]
fn plain_text_auto_truncates_but_rich_content_keeps_its_markup() {
    let plain =
        render_element(rsx! { Item { label: "Title", description: Some("Details".into()) } });
    assert_eq!(plain.matches("data-clamp=\"single\"").count(), 2, "{plain}");
    let rich = render_element(
        rsx! { Item { label: rsx! { strong { "Title" } }, description: Some(rsx! { em { "Details" } }.into()) } },
    );
    assert!(rich.contains("<strong>Title</strong>"), "{rich}");
    assert!(rich.contains("<em>Details</em>"), "{rich}");
    assert!(!rich.contains("data-clamp"), "{rich}");
}

#[test]
fn static_button_and_anchor_surfaces_and_safe_link_relationships() {
    let action = render_component(|| rsx! { Item { label: "Action", onclick: |_| {} } });
    assert_eq!(action.matches("<button").count(), 1, "{action}");
    assert!(action.contains("type=\"button\""), "{action}");
    assert!(!action.contains("<a "), "{action}");
    let link = render_component(|| {
        rsx! {
            Item { label: "Link", href: "/destination", onclick: |_| {}, target: "_blank", rel: "nofollow NOOPENER" }
        }
    });
    assert_eq!(link.matches("<a ").count(), 1, "{link}");
    assert!(!link.contains("<button"), "{link}");
    assert!(link.contains("href=\"/destination\""), "{link}");
    assert!(link.contains("target=\"_blank\""), "{link}");
    // The pinned Link helper compares exact tokens, not case-folded HTML keywords.
    assert!(
        link.contains("rel=\"nofollow NOOPENER noopener noreferrer\""),
        "{link}"
    );
    let same = render_element(
        rsx! { Item { label: "Link", href: "/destination", target: "_self", rel: "author" } },
    );
    assert!(same.contains("target=\"_self\""), "{same}");
    assert!(same.contains("rel=\"author\""), "{same}");
    let invalid =
        render_element(rsx! { Item { label: "Link", href: "/destination", target: "other" } });
    assert!(!invalid.contains("target="), "{invalid}");
}

#[test]
fn disabled_native_actions_remain_focusable_without_a_destination_or_disabled_attribute() {
    let button = render_component(|| {
        rsx! {
            Item { label: "Disabled action", onclick: |_| {}, is_disabled: true }
        }
    });
    assert!(button.contains("<button"), "{button}");
    assert!(button.contains("aria-disabled=\"true\""), "{button}");
    assert!(
        !button.contains(" disabled=") && !button.contains("tabindex="),
        "{button}"
    );
    for href in ["/destination", "javascript:alert(1)"] {
        let link = render_element(
            rsx! { Item { label: "Disabled link", href, is_disabled: true, target: "_blank", rel: "author" } },
        );
        assert!(link.contains("<a "), "{link}");
        assert!(
            link.contains("role=\"link\"") && link.contains("tabindex=0"),
            "{link}"
        );
        for attribute in [" href=", " target=", " rel="] {
            assert!(!link.contains(attribute), "{link}");
        }
    }
}

#[test]
fn parent_role_owns_keyboard_access_without_a_second_surface() {
    let html = render_component(|| {
        rsx! {
            Item { label: "Menu action", role: "menuitem", tabindex: 0, onclick: |_| {} }
        }
    });
    assert!(
        html.contains("role=\"menuitem\"") && html.contains("tabindex=0"),
        "{html}"
    );
    assert!(!html.contains("<button") && !html.contains("<a "), "{html}");
}

#[test]
fn unsafe_destination_is_inert_even_without_explicit_disabled_state() {
    let html = render_element(
        rsx! { Item { label: "Unsafe link", href: "javascript:alert(1)", target: "_blank" } },
    );
    assert!(
        html.contains("role=\"link\"") && html.contains("tabindex=0"),
        "{html}"
    );
    assert!(html.contains("aria-disabled=\"true\""), "{html}");
    assert!(
        !html.contains(" href=") && !html.contains(" target="),
        "{html}"
    );
}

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
