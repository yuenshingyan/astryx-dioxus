use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ElementSize, Tab, TabList, TabListMode, TabMenu, TabMenuOption, TabMode};

#[test]
fn navigation_strip_has_no_extra_tab_stop_or_server_guessed_fades() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { label: "Project sections", value: "settings", has_divider: true, on_change: |_| {},
                Tab { value: "summary", label: "Summary", href: "/summary" }
                Tab { value: "settings", label: "Settings", href: "/settings" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.starts_with("<nav "), "{html}");
    assert!(html.contains("aria-label=\"Project sections\""), "{html}");
    assert!(html.contains("data-divider=\"true\""), "{html}");
    assert!(html.contains("data-scroll=\"true\""), "{html}");
    assert!(html.contains("data-size=\"md\""), "{html}");
    assert!(!html.contains("data-layout="), "{html}");
    assert!(!html.contains("data-full-bleed="), "{html}");
    assert!(html.contains("aria-current=\"true\""), "{html}");
    assert_eq!(html.matches("tabindex=0").count(), 1, "{html}");
    assert!(!html.contains("data-tab-overflow"), "{html}");
}

#[test]
fn panel_strip_keeps_the_widget_role_on_the_named_element() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { role: "tablist", label: "Project views", value: "activity", on_change: |_| {},
                Tab { value: "overview", label: "Overview" }
                Tab { value: "activity", label: "Activity", href: "/activity", mode: TabMode::Panel { panel_id: "activity-panel".into() } }
                TabMenu { label: "More", options: vec![TabMenuOption { value: "reports".into(), label: "Reports".into(), icon: None }] }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (strip, rest) = html
        .split_once("class=\"astryx-tab-strip\"")
        .unwrap()
        .1
        .split_once('>')
        .unwrap();
    assert!(strip.contains("role=\"tablist\""), "{html}");
    assert!(strip.contains("aria-label=\"Project views\""), "{html}");
    assert_eq!(html.matches("role=\"tab\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1, "{html}");
    assert!(rest.contains("aria-controls=\"activity-panel\""), "{html}");
    assert!(!rest.contains("href=\"/activity\""), "{html}");
    assert!(!rest.contains("aria-haspopup=\"menu\""), "{html}");
    assert!(
        rest.find("</div>").unwrap() < rest.find("data-scroll-edge").unwrap(),
        "{html}"
    );
    assert_eq!(html.matches("tabindex=0").count(), 1, "{html}");
}

#[test]
fn explicit_roles_override_legacy_mode_and_keep_navigation_semantics() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { mode: TabListMode::Panels, role: "group", label: "Project sections", value: "summary", on_change: |_| {},
                Tab { value: "summary", label: "Summary", href: "/summary" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.starts_with("<nav "), "{html}");
    assert!(html.contains("role=\"group\""), "{html}");
    assert!(html.contains("aria-current=\"true\""), "{html}");
    assert!(html.contains("href=\"/summary\""), "{html}");
    assert!(!html.contains("aria-selected="), "{html}");
}

#[test]
fn visible_fill_strip_omits_paging_controls_and_inherits_the_list_size() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { value: "summary", on_change: |_| {}, size: ElementSize::Small,
                layout: "fill", overflow: "visible", is_full_bleed: true,
                Tab { value: "summary", label: "Summary" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-size=\"sm\"").count(), 2, "{html}");
    assert!(html.contains("data-layout=\"fill\""), "{html}");
    assert!(html.contains("data-full-bleed=\"true\""), "{html}");
    assert!(!html.contains("data-scroll"), "{html}");
    assert!(!html.contains("data-divider="), "{html}");
}
