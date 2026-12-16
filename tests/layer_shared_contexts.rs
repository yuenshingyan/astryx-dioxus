use astryx_dioxus::{
    Avatar, AvatarPixelSize, AvatarSize, AvatarStatusDot, AvatarTooltip, LayerContentBoundary,
    Layout, LayoutHeader, LayoutPanel,
};
use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

#[path = "../examples/showcase/layer_shared_contexts.rs"]
mod source_showcase;

fn tag<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html.find(&format!("id=\"{id}\"")).expect("element ID");
    let start = html[..at].rfind('<').expect("tag start");
    let end = at + html[at..].find('>').expect("tag end");
    &html[start..=end]
}

#[test]
fn semantic_side_ownership_crosses_the_boundary_without_inheriting_surface_slots() {
    let html = render_element(rsx! {
        Layout {
            header: rsx! { LayoutHeader { "Outer header" } },
            start: rsx! { LayerContentBoundary { LayoutPanel { id: "shared-start", has_divider: true, "Start" } } },
            end: rsx! { LayerContentBoundary { LayoutPanel { id: "shared-end", has_divider: true, "End" } } },
        }
    });
    assert!(
        tag(&html, "shared-start").contains("astryx-layout-panel--start"),
        "{html}"
    );
    assert!(
        tag(&html, "shared-end").contains("astryx-layout-panel--end"),
        "{html}"
    );
    for id in ["shared-start", "shared-end"] {
        assert!(
            tag(&html, id).contains("astryx-layout-panel--open-header"),
            "scoped slot flags must still reset: {html}"
        );
    }
}

#[test]
fn avatar_status_reporting_crosses_the_boundary_but_avatar_size_still_resets() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Avatar { id: "shared-avatar", name: "Owner", size: AvatarSize::Pixels(AvatarPixelSize::Px96), tooltip: AvatarTooltip::None,
                status: rsx! { LayerContentBoundary { AvatarStatusDot { label: "Online" } } }
            }
        }
    });
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate_to_vec();
    }
    let html = render(&dom);
    assert!(
        tag(&html, "shared-avatar").contains("aria-label=\"Owner, Online\""),
        "{html}"
    );
    assert!(
        html.contains("--_avatar-dot-size:10px"),
        "scoped avatar size must still reset: {html}"
    );
}

#[test]
fn nested_layout_replaces_area_and_a_boundary_does_not_fall_through_it() {
    let html = render_element(rsx! {
        Layout { end: rsx! {
            LayerContentBoundary {
                LayoutPanel { id: "retained-end", "End" }
                Layout {
                    start: rsx! { LayerContentBoundary { LayoutPanel { id: "local-start", "Local start" } } },
                    LayerContentBoundary { LayoutPanel { id: "local-no-area", "Local content" } }
                }
            }
        } }
    });
    assert!(tag(&html, "retained-end").contains("astryx-layout-panel--end"));
    assert!(tag(&html, "local-start").contains("astryx-layout-panel--start"));
    let local = tag(&html, "local-no-area");
    assert!(!local.contains("astryx-layout-panel--end"));
    assert!(!local.contains("astryx-layout-panel--start"));
}

#[test]
fn actual_showcase_uses_the_same_shared_and_scoped_owner_contracts() {
    let mut dom = VirtualDom::new(source_showcase::LayerSharedContextExamples);
    dom.rebuild_in_place();
    // Each reporting effect can dirty its owner and defer the next effect.
    // Pump bounded local work until the nested owner has composed its name.
    for _ in 0..16 {
        dom.render_immediate_to_vec();
        if tag(&render(&dom), "shared-context-inner").contains("aria-label=\"Inner, Online\"") {
            break;
        }
    }
    let html = render(&dom);
    for (id, expected) in [
        ("shared-context-start", "start"),
        ("shared-context-end", "end"),
        ("shared-context-local-start", "start"),
    ] {
        assert!(
            tag(&html, id).contains(&format!("astryx-layout-panel--{expected}")),
            "{html}"
        );
    }
    let local = tag(&html, "shared-context-local-none");
    assert!(!local.contains("astryx-layout-panel--end"));
    assert!(!local.contains("astryx-layout-panel--start"));
    for (id, name) in [
        ("shared-context-avatar", "Profile, Online"),
        ("shared-context-outer", "Outer"),
        ("shared-context-inner", "Inner, Online"),
        ("shared-context-explicit", "Explicit, Pinned"),
        ("shared-context-caller", "Caller override"),
    ] {
        assert!(
            tag(&html, id).contains(&format!("aria-label=\"{name}\"")),
            "{html}"
        );
    }
}

type StatusSettings = (Option<&'static str>, bool);

#[component]
fn WrappedReporter(label: Option<&'static str>, is_shown: bool) -> Element {
    rsx! { if is_shown { LayerContentBoundary { span { if let Some(label) = label { AvatarStatusDot { label } } } } } }
}

#[component]
fn ReactiveLabelOwners() -> Element {
    let settings = use_context_provider(|| Signal::new((Some("Online"), true)));
    let (label, is_shown) = settings();
    rsx! {
        Avatar { id: "reporting-owner", alt: "Profile", tooltip: AvatarTooltip::None,
            status: rsx! { WrappedReporter { label, is_shown } }
        }
        Avatar { id: "explicit-owner", name: "Explicit", status_label: "Pinned", tooltip: AvatarTooltip::None,
            status: rsx! { WrappedReporter { label, is_shown } }
        }
        Avatar { id: "caller-owner", name: "Caller", "aria-label": "Caller override", tooltip: AvatarTooltip::None,
            status: rsx! { WrappedReporter { label, is_shown } }
        }
        Avatar { id: "outer-label-owner", name: "Outer", tooltip: AvatarTooltip::None,
            status: rsx! { LayerContentBoundary {
                Avatar { id: "inner-label-owner", name: "Inner", tooltip: AvatarTooltip::None,
                    status: rsx! { WrappedReporter { label, is_shown } }
                }
            } }
        }
        LayerContentBoundary { AvatarStatusDot { id: "standalone-layer-status", label: "Standalone" } }
    }
}

#[test]
fn shared_reporting_updates_and_cleans_up_without_crossing_inner_avatar_ownership() {
    let mut dom = VirtualDom::new(ReactiveLabelOwners);
    dom.rebuild_in_place();
    let mut settings = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<StatusSettings>>(ScopeId::APP).expect("settings")
    });
    for (label, is_shown, expected) in [
        (Some("Online"), true, Some("Online")),
        (Some("Away"), true, Some("Away")),
        (Some("  "), true, None),
        (None, true, None),
        (Some("Busy"), true, Some("Busy")),
        (Some("Unmounted"), false, None),
        (Some("Back"), true, Some("Back")),
    ] {
        dom.in_runtime(|| settings.set((label, is_shown)));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        let profile = expected.map_or_else(
            || "Profile".to_string(),
            |status| format!("Profile, {status}"),
        );
        let inner =
            expected.map_or_else(|| "Inner".to_string(), |status| format!("Inner, {status}"));
        for (id, name) in [
            ("reporting-owner", profile.as_str()),
            ("inner-label-owner", inner.as_str()),
            ("outer-label-owner", "Outer"),
            ("explicit-owner", "Explicit, Pinned"),
            ("caller-owner", "Caller override"),
        ] {
            assert!(
                tag(&html, id).contains(&format!("aria-label=\"{name}\"")),
                "{html}"
            );
        }
        assert!(tag(&html, "standalone-layer-status").contains("aria-label=\"Standalone\""));
    }
}
