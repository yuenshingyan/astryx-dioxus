use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    BreadcrumbItem, Breadcrumbs, BreadcrumbsVariant, LinkProvider, LinkRenderProps,
};

fn router_link(props: LinkRenderProps, renderer: &'static str) -> Element {
    rsx! {
        a { "data-renderer": renderer, href: props.href, target: props.target, rel: props.rel,
            onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
            ..props.attributes, {props.children}
        }
    }
}

#[test]
fn current_page_is_a_nonlink_and_attributes_reach_the_item() {
    let html = render_element(rsx! { ol {
        BreadcrumbItem { href: "/settings", "Settings" }
        BreadcrumbItem { href: "/profile", is_current: true, id: "profile", "Profile" }
    } });
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    assert!(html.contains("href=\"/settings\"") && !html.contains("href=\"/profile\""));
    assert!(html.contains("id=\"profile\"") && html.contains("aria-current=\"page\">Profile"));
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 2);
}

#[test]
fn only_bare_slash_separators_use_the_rtl_mirror_hook() {
    let slash = "/";
    for (separator, expected) in [
        (
            rsx! { "/" },
            r#"<span class="astryx-breadcrumb-item__slash">/</span>"#,
        ),
        (
            rsx! { "{slash}" },
            r#"<span class="astryx-breadcrumb-item__slash">/</span>"#,
        ),
        (rsx! { span { "/" } }, "<span>/</span>"),
    ] {
        let html = render_element(rsx! {
            Breadcrumbs { separator, dir: "rtl",
                BreadcrumbItem { href: "/settings", "Settings" }
                BreadcrumbItem { is_current: true, "Profile" }
            }
        });
        let decorative = format!(
            r#"<span class="astryx-breadcrumb-item__separator" aria-hidden="true">{expected}</span>"#
        );
        assert_eq!(html.matches(&decorative).count(), 2, "{html}");
    }
}

#[component]
fn ActionFixture() -> Element {
    rsx! {
        Breadcrumbs { variant: BreadcrumbsVariant::SUPPORTING,
            BreadcrumbItem { class: "custom-item", style: "color:red", "data-testid": "action",
                on_click: |_| {}, start_icon: rsx! { svg { "aria-hidden": "true" } }, strong { "Action" } }
            BreadcrumbItem { is_current: false, "Plain" }
        }
    }
}

#[test]
fn action_and_plain_content_keep_native_roles_and_root_styling() {
    let html = render_element(rsx! { ActionFixture {} });
    let action = html.split("<li ").nth(1).unwrap();
    let root = action.split('>').next().unwrap();
    for attr in [
        "custom-item",
        "style=\"color:red\"",
        "data-testid=\"action\"",
        "data-variant=\"supporting\"",
    ] {
        assert!(root.contains(attr), "{action}");
    }
    let button = action.split("<button ").nth(1).unwrap();
    assert!(button.contains("type=\"button\""), "{button}");
    assert!(button.find("<svg").unwrap() < button.find("<strong>Action").unwrap());
    assert!(html.contains(">Plain</span>"), "{html}");
    assert!(!html.contains("aria-current="), "{html}");
}

#[component]
fn RouterFixture() -> Element {
    rsx! {
        Breadcrumbs {
            BreadcrumbItem { href: "/native", "Native" }
            LinkProvider { component: |props| router_link(props, "provider"),
                BreadcrumbItem { href: "/provider", "Provider" }
                BreadcrumbItem { href: "/override", render_link: |props| router_link(props, "override"), "Override" }
                BreadcrumbItem { href: "/current", is_current: true, on_click: |_| {},
                    render_link: |props| router_link(props, "ignored"), "Current" }
                BreadcrumbItem { href: "javascript:void(0)", render_link: |props| router_link(props, "invalid"), "Blocked" }
            }
        }
    }
}

#[test]
fn renderer_override_wins_only_for_accepted_noncurrent_links() {
    let html = render_element(rsx! { RouterFixture {} });
    assert_eq!(html.matches("data-renderer=").count(), 2, "{html}");
    assert!(
        html.contains("data-renderer=\"provider\" href=\"/provider\""),
        "{html}"
    );
    assert!(
        html.contains("data-renderer=\"override\" href=\"/override\""),
        "{html}"
    );
    assert!(html.contains("href=\"/native\""), "{html}");
    assert!(html.contains("aria-current=\"page\">Current"), "{html}");
    assert!(
        !html.contains("href=\"/current\"") && !html.contains("javascript:"),
        "{html}"
    );
}

#[test]
fn unsafe_destination_is_not_emitted() {
    let html = render_element(
        rsx! { BreadcrumbItem { href: "javascript:void(0)", is_current: false, "Invalid" } },
    );
    assert!(
        !html.contains("href=") && html.contains("aria-disabled=\"true\""),
        "{html}"
    );
}
