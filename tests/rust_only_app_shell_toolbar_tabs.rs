use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileNav, LayoutHeight, Tab,
    TabList, TabMenu, TabMenuOption, TabMode, Toolbar, ToolbarOrientation,
};

fn markup(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    render(&dom)
}

fn tag_with<'a>(html: &'a str, attribute: &str) -> &'a str {
    html.split('<')
        .filter_map(|element| element.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(attribute))
        .unwrap_or_else(|| panic!("missing tag with {attribute}: {html}"))
}

#[test]
fn nested_tab_list_keeps_its_role_and_paging_buttons_out_of_the_tab_order_on_ssr() {
    let html = markup(|| {
        rsx! {
            Toolbar { label: "Document controls", orientation: ToolbarOrientation::Vertical,
                start_content: rsx! {
                    select { id: "native-choice", "aria-label": "Status", option { "Draft" } }
                },
                center_content: rsx! {
                    TabList { role: "tablist", label: "Document views", value: "summary", overflow: "scroll", on_change: |_| {},
                        Tab { value: "summary", label: "Summary", mode: TabMode::Panel { panel_id: "summary-panel".into() } }
                        Tab { value: "history", label: "History", is_disabled: true }
                    }
                }
            }
        }
    });
    let toolbar = tag_with(&html, "aria-label=\"Document controls\"");
    assert!(toolbar.contains("role=\"toolbar\""));
    assert!(toolbar.contains("aria-orientation=\"vertical\""));
    let select = tag_with(&html, "id=\"native-choice\"");
    assert!(select.starts_with("select "));
    assert!(!select.contains("tabindex"));
    assert!(tag_with(&html, "aria-label=\"Document views\"").contains("role=\"tablist\""));
    let selected = tag_with(&html, "data-tab-value=\"summary\"");
    assert!(selected.contains("aria-selected=\"true\""));
    assert!(selected.contains("aria-controls=\"summary-panel\""));
    let disabled = tag_with(&html, "data-tab-value=\"history\"");
    assert!(disabled.contains("aria-disabled=\"true\""));
    assert!(disabled.contains("aria-selected=\"false\""));
    for edge in ["left", "right"] {
        let button = tag_with(&html, &format!("data-scroll-edge=\"{edge}\""));
        assert!(button.contains("aria-hidden=\"true\""));
        assert!(button.contains("tabindex=-1") || button.contains("tabindex=\"-1\""));
    }
    assert!(!html.contains("data-tab-overflow-"));
    assert!(!html.contains("data-astryx-toolbar-wrapped"));
}

#[test]
fn visible_navigation_can_select_a_menu_option_without_paging_controls() {
    let html = markup(|| {
        rsx! {
            TabList { label: "Project sections", value: "archive", overflow: "visible", on_change: |_| {},
                Tab { value: "overview", label: "Overview", href: "/overview" }
                TabMenu { label: "More", options: vec![TabMenuOption { value: "archive".into(), label: "Archive".into(), icon: None }] }
            }
        }
    });
    let nav = tag_with(&html, "aria-label=\"Project sections\"");
    assert!(nav.starts_with("nav "));
    assert!(!nav.contains("data-scroll="));
    assert!(!html.contains("data-scroll-edge="));
    let trigger = tag_with(&html, "aria-haspopup=\"menu\"");
    assert!(trigger.contains("aria-current=\"true\""));
    let selected = tag_with(&html, "role=\"menuitemradio\"");
    assert!(selected.contains("aria-label=\"Archive\""));
    assert!(selected.contains("aria-checked=\"true\""));
}

#[test]
fn app_shell_keeps_its_breakpoint_hint_and_focusable_skip_target_without_a_viewport() {
    let html = markup(|| {
        rsx! {
            AppShell { height: LayoutHeight::Auto, skip_label: "Jump to results",
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    breakpoint: AppShellBreakpoint::Lg,
                    ..AppShellMobileConfig::default()
                }),
                banner: rsx! { "Search workspace" },
                h1 { "Results" }
            }
        }
    });
    let root = tag_with(&html, "data-astryx-shell=");
    assert!(root.contains("data-height=\"auto\""));
    assert!(root.contains("data-mobile-width=1024") || root.contains("data-mobile-width=\"1024\""));
    let skip = tag_with(&html, "class=\"astryx-app-shell-skip\"");
    let target = skip
        .split_once("href=\"#")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let main = tag_with(&html, "role=\"main\"");
    assert!(main.contains(&format!("id=\"{target}\"")));
    assert!(main.contains("tabindex=-1") || main.contains("tabindex=\"-1\""));
    assert!(html.contains("Jump to results"));
}
