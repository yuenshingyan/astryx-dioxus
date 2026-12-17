use std::thread::spawn;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Icon, IconEntry, IconFactory, IconRequest, IconSize, Theme, ThemeName, register_icons, use_icon,
};

fn outer(request: IconRequest) -> Element {
    rsx! { svg { "data-factory": "outer", "data-size": request.size.as_str(), "data-variant": request.variant, path { d: "M1 1L2 2" } } }
}
fn inner(request: IconRequest) -> Element {
    rsx! { svg { "data-factory": "inner", "data-size": request.size.as_str(), path { d: "M3 3L4 4" } } }
}
fn empty(_: IconRequest) -> Element {
    VNode::empty()
}

#[component]
fn Readers() -> Element {
    let raw = use_icon("theme-factory-test:priority");
    rsx! { Icon { icon: "theme-factory-test:priority", size: IconSize::Small } {raw} }
}

#[test]
fn provider_artwork_precedes_global_entries_and_nearest_same_name_provider_wins() {
    assert!(
        register_icons([(
            "theme-factory-test:priority".into(),
            IconEntry::Node(rsx! { "GLOBAL" })
        )])
        .is_ok()
    );
    let outer_theme = ThemeName::CORE
        .with_icon_factories([("theme-factory-test:priority".into(), outer as IconFactory)])
        .unwrap();
    let inner_theme = ThemeName::CORE
        .with_icon_factories([("theme-factory-test:priority".into(), inner as IconFactory)])
        .unwrap();
    let html = render_element(rsx! { Theme { theme: outer_theme,
        Readers {}
        Theme { theme: inner_theme, Readers {} }
        Readers {}
    } });
    assert!(!html.contains("GLOBAL"));
    assert_eq!(html.matches("data-factory=\"outer\"").count(), 4);
    assert_eq!(html.matches("data-factory=\"inner\"").count(), 2);
    assert_eq!(
        html.matches("data-size=\"md\"").count(),
        3,
        "raw hook uses medium size"
    );
    assert!(html.contains("data-factory=\"outer\" data-size=\"sm\""));
    let first_inner = html.find("data-factory=\"inner\"").unwrap();
    assert!(html[..first_inner].contains("data-factory=\"outer\""));
    assert!(
        html[html.rfind("data-factory=\"inner\"").unwrap()..].contains("data-factory=\"outer\"")
    );
}

#[test]
fn explicit_empty_theme_artwork_is_final_and_does_not_fall_back() {
    let theme = ThemeName::CORE
        .with_icon_factories([("check".into(), empty as IconFactory)])
        .unwrap();
    let html = render_element(rsx! { Theme { theme, Icon { icon: "check" } } });
    assert!(!html.contains("<svg"));
}

#[test]
fn missing_nearest_entry_falls_through_global_not_unrelated_outer_theme() {
    let theme = ThemeName::CORE
        .with_icon_factories([("theme-factory-test:fallback".into(), outer as IconFactory)])
        .unwrap();
    assert!(
        register_icons([(
            "theme-factory-test:fallback".into(),
            IconEntry::Node(rsx! { span { "GLOBAL-FALLBACK" } })
        )])
        .is_ok()
    );
    let html = render_element(rsx! { Theme { theme,
        Theme { theme: ThemeName::CORE, Icon { icon: "theme-factory-test:fallback" } }
    } });
    assert!(html.contains("GLOBAL-FALLBACK") && !html.contains("data-factory=\"outer\""));
}

#[test]
fn invalid_factory_keys_are_rejected_and_clones_keep_factory_identity() {
    let base = ThemeName::CORE;
    for key in ["", "invalid\nkey"] {
        assert!(
            base.clone()
                .with_icon_factories([(key.into(), outer as IconFactory)])
                .is_err()
        );
    }
    let theme = base
        .with_icon_factories([("success".into(), outer as IconFactory)])
        .unwrap();
    assert_eq!(theme, theme.clone());
    let changed = theme
        .clone()
        .with_icon_factories([("success".into(), inner as IconFactory)])
        .unwrap();
    assert_ne!(theme, changed);
}

#[test]
fn factory_theme_can_move_to_another_thread_and_build_artwork_there() {
    let theme = ThemeName::CORE
        .with_icon_factories([("theme-factory-test:thread".into(), outer as IconFactory)])
        .unwrap();
    let html = spawn(move || {
        render_element(rsx! { Theme { theme,
            Icon { icon: "theme-factory-test:thread", size: IconSize::Large }
        } })
    })
    .join()
    .unwrap();
    assert!(html.contains("data-factory=\"outer\" data-size=\"lg\""));
}

#[test]
fn theme_name_retains_send_sync_and_default_lookup_remains_safe_outside_runtime() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ThemeName>();
    assert!(use_icon("check").is_ok());
    let dom = VirtualDom::new(|| rsx! {});
    assert!(dom.in_runtime(|| use_icon("check")).is_ok());
}
