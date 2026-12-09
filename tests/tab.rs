use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Badge, Icon, LinkRenderProps, StatusDot, StatusDotVariant, Tab, TabList, TabMode,
};

fn button_markup<'a>(html: &'a str, value: &str) -> &'a str {
    let marker = html.find(&format!("data-tab-value=\"{value}\"")).unwrap();
    let start = html[..marker].rfind('<').unwrap();
    html[start..].split_once("</button>").unwrap().0
}

fn router_link(props: LinkRenderProps) -> Element {
    rsx! { a { href: props.href, onclick: props.onclick, onkeydown: props.onkeydown,
        onmounted: props.onmounted, "data-router": "custom", ..props.attributes, {props.children}
    } }
}

#[test]
fn panel_mode_ignores_href_and_associates_its_panel() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Tab { label: "Inbox", value: "inbox", is_selected: true, href: "/elsewhere",
                mode: TabMode::Panel { panel_id: "inbox-panel".into() } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "<button",
        "role=\"tab\"",
        "aria-selected=\"true\"",
        "aria-controls=\"inbox-panel\"",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(
        !html.contains("href=") && !html.contains("aria-current"),
        "{html}"
    );
}

#[test]
fn owning_list_controls_selection_and_hidden_labels_do_not_require_an_icon() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { value: "hidden", on_change: |_| {}, overflow: "visible",
                Tab { value: "visible", label: "Visible label", is_selected: true }
                Tab { value: "hidden", label: "Hidden label", is_label_hidden: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let visible = button_markup(&html, "visible");
    assert!(visible.contains(">Visible label</span>"), "{visible}");
    assert!(
        !visible.contains("aria-label=") && !visible.contains("aria-current="),
        "{visible}"
    );
    let hidden = button_markup(&html, "hidden");
    assert!(
        hidden.contains("aria-label=\"Hidden label\"") && hidden.contains("aria-current=\"true\""),
        "{hidden}"
    );
    assert!(!hidden.contains(">Hidden label<"), "{hidden}");
    // Dioxus SSR emits numeric attribute values without quotes.
    assert!(visible.contains("tabindex=-1"), "{visible}");
    assert!(hidden.contains("tabindex=0"), "{hidden}");
}

#[test]
fn list_pattern_controls_link_rendering_and_panel_association() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { value: "native", on_change: |_| {}, overflow: "visible",
                Tab { value: "native", label: "Native", href: "/native", panel_id: "ignored-panel" }
                Tab { value: "custom", label: "Custom", href: "/custom", render_link: router_link }
            }
            TabList { value: "general", on_change: |_| {}, role: "tablist", overflow: "visible",
                Tab { value: "general", label: "General", href: "/ignored", render_link: router_link, panel_id: "general-panel" }
                Tab { value: "advanced", label: "Advanced", is_selected: true, panel_id: "advanced-panel" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<a href=\"/native\"") && html.contains("<a href=\"/custom\""),
        "{html}"
    );
    assert_eq!(html.matches("data-router=\"custom\"").count(), 1, "{html}");
    assert!(
        !html.contains("ignored-panel") && !html.contains("href=\"/ignored\""),
        "{html}"
    );
    let navigation = html.split("</nav>").next().unwrap();
    assert!(!navigation.contains("aria-controls="), "{navigation}");
    assert!(!navigation.contains("aria-selected="), "{navigation}");
    for (value, is_selected) in [("general", true), ("advanced", false)] {
        let tab = button_markup(&html, value);
        assert!(
            tab.starts_with("<button") && tab.contains("role=\"tab\""),
            "{tab}"
        );
        assert!(
            tab.contains(&format!("aria-selected=\"{is_selected}\"")),
            "{tab}"
        );
        assert!(
            tab.contains(&format!("aria-controls=\"{value}-panel\"")),
            "{tab}"
        );
        assert!(!tab.contains("aria-current="), "{tab}");
    }
}

fn icon_matrix(value: String) -> Element {
    rsx! {
        TabList { value, on_change: |_| {}, overflow: "visible",
            Tab { value: "swap", label: "Saved", is_label_hidden: true,
                icon: rsx! { span { "Default glyph" } },
                selected_icon: rsx! { span { "Selected glyph" } },
            }
            Tab { value: "empty", label: "Empty selected icon",
                icon: rsx! { span { "Fallback glyph" } }, selected_icon: rsx! {},
            }
        }
    }
}

#[test]
fn owning_value_selects_icon_and_empty_selected_icon_falls_back() {
    for value in ["swap", "empty"] {
        let mut dom = VirtualDom::new_with_props(icon_matrix, value.to_owned());
        dom.rebuild_in_place();
        let html = render(&dom);
        let swap = button_markup(&html, "swap");
        let (shown, absent) = if value == "swap" {
            ("Selected glyph", "Default glyph")
        } else {
            ("Default glyph", "Selected glyph")
        };
        assert!(swap.contains(shown), "{swap}");
        assert!(!swap.contains(absent), "{swap}");
        assert!(swap.contains("aria-label=\"Saved\""), "{swap}");
        assert!(!swap.contains("astryx-tab__label"), "{swap}");
        assert!(swap.contains("aria-hidden=\"true\""), "{swap}");
        let fallback = button_markup(&html, "empty");
        assert!(fallback.contains("Fallback glyph"), "{fallback}");
    }
}

#[test]
fn passive_badge_status_and_decorative_info_remain_in_end_slot() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { value: "badge", on_change: |_| {}, overflow: "visible",
                Tab { value: "badge", label: "Inbox", end_content: rsx! { Badge { label: "3" } } }
                Tab { value: "status", label: "Archive", end_content: rsx! { StatusDot { label: "Synced", variant: StatusDotVariant::SUCCESS } } }
                Tab { value: "info", label: "Settings", end_content: rsx! { Icon { icon: "info" } } }
                Tab { value: "plain", label: "Plain" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (value, marker) in [
        ("badge", "astryx-badge"),
        ("status", "astryx-status-dot"),
        ("info", "astryx-icon"),
    ] {
        let tab = button_markup(&html, value);
        let end = tab.split_once("astryx-tab__end").unwrap().1;
        assert!(end.contains(marker), "{tab}");
        for interactive in [
            "<button",
            "<a ",
            "<input",
            "<select",
            "<textarea",
            "tabindex=",
        ] {
            assert!(!end.contains(interactive), "{tab}");
        }
        if value == "info" {
            assert!(end.contains("aria-hidden=\"true\""), "{tab}");
        }
    }
    assert!(html.contains("Synced"), "{html}");
    assert!(!button_markup(&html, "plain").contains("astryx-tab__end"));
}

#[test]
fn selected_tab_without_a_selected_icon_keeps_its_default_icon_and_end_content() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TabList { value: "all", on_change: |_| {}, overflow: "visible",
                Tab { value: "all", label: "All items", icon: rsx! { span { "Default icon" } },
                    end_content: rsx! { span { "3 items" } },
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let tab = button_markup(&html, "all");
    assert!(tab.contains("aria-current=\"true\""), "{tab}");
    assert!(
        tab.contains(">Default icon</span>") && tab.contains(">3 items</span>"),
        "{tab}"
    );
}
