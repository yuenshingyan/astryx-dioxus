use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LinkRenderProps, Tab, TabList, TabMode};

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
