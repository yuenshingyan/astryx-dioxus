use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Collapsible;

#[test]
fn standalone_value_without_a_group_keeps_the_default_open_and_enabled() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Collapsible { trigger: rsx! { "Details" }, value: "details", "Visible content" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("data-chevron-position=\"end\""), "{html}");
    assert!(html.contains("Visible content"), "{html}");
    for unexpected in ["aria-disabled", "tabindex", " hidden"] {
        assert!(!html.contains(unexpected), "{html}");
    }
}

#[test]
fn renders_closed_content_without_unmounting_it() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Collapsible { trigger: rsx! { "Details" }, is_open: false, is_disabled: true,
                input { value: "Retained" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let panel_id = html
        .split("aria-controls=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("controls ID");
    assert!(html.contains(&format!("id=\"{panel_id}\"")), "{html}");
    let trigger = html
        .split_once("<button ")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(attributes, _)| attributes)
        .expect("trigger opening tag");
    // Dioxus SSR can serialize numeric attributes without quotes.
    assert!(
        trigger
            .split_ascii_whitespace()
            .any(|attr| matches!(attr, "tabindex=-1" | "tabindex=\"-1\"")),
        "expected the disabled trigger to be out of the tab order: {trigger}"
    );
    for attribute in [
        "aria-expanded=\"false\"",
        "aria-disabled=\"true\"",
        " hidden",
        "Retained",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
}
