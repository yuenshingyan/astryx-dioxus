use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Button, ButtonSize, SideNav, SideNavControlledCollapsible};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn five_zones_preserve_order_and_footer_icon_size_overrides() {
    let html = render_app(|| {
        rsx! {
            SideNav {
                header: rsx! { span { "Header marker" } },
                top_content: rsx! { span { "Top marker" } },
                footer: rsx! { span { "Footer marker" } },
                footer_icons: rsx! {
                    Button { label: "Inherited control" }
                    Button { label: "Explicit control", size: ButtonSize::Large }
                },
                "Children marker"
            }
        }
    });
    let (top, rest) = html.split_once("astryx-side-nav__scrollable").unwrap();
    let (middle, bottom) = rest.split_once("astryx-side-nav__bottom").unwrap();
    assert!(
        top.contains("Header marker") && top.contains("Top marker"),
        "{top}"
    );
    assert!(top.find("Header marker").unwrap() < top.find("Top marker").unwrap());
    assert!(middle.contains("Children marker"), "{middle}");
    assert!(middle.contains("data-has-top=\"true\""), "{middle}");
    assert!(middle.contains("data-has-bottom=\"true\""), "{middle}");
    let (footer, icons) = bottom.split_once("astryx-side-nav__footer-row").unwrap();
    assert!(footer.contains("Footer marker"), "{footer}");
    let buttons: Vec<_> = icons.split("<button").skip(1).collect();
    assert_eq!(buttons.len(), 2, "{icons}");
    assert!(buttons[0].contains("data-size=\"sm\""), "{}", buttons[0]);
    assert!(buttons[0].contains("Inherited control"), "{}", buttons[0]);
    assert!(buttons[1].contains("data-size=\"lg\""), "{}", buttons[1]);
    assert!(buttons[1].contains("Explicit control"), "{}", buttons[1]);
}

#[test]
fn default_and_false_are_fixed_while_true_supplies_an_expanded_toggle() {
    let html = render_app(|| {
        rsx! {
            SideNav { "Default fixed" }
            SideNav { collapsible: false, "Explicit fixed" }
            SideNav { collapsible: true, "Collapsible" }
        }
    });
    let rails: Vec<_> = html.split("<nav").skip(1).collect();
    assert_eq!(rails.len(), 3, "{html}");
    for rail in &rails[..2] {
        assert!(!rail.contains("<button"), "{rail}");
        assert!(!rail.contains("data-collapsed"), "{rail}");
        assert!(!rail.contains("astryx-side-nav__bottom"), "{rail}");
    }
    assert_eq!(rails[2].matches("<button").count(), 1, "{}", rails[2]);
    assert!(
        rails[2].contains("aria-label=\"Collapse sidebar\""),
        "{}",
        rails[2]
    );
    assert!(!rails[2].contains("data-collapsed"), "{}", rails[2]);
}

#[test]
fn controlled_collapsed_state_wins_default_and_has_button_can_hide_toggle() {
    let html = render_app(|| {
        let binding = SideNavControlledCollapsible {
            is_collapsed: true,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        let config = binding.with_options(|config| {
            config.default_is_collapsed = Some(false);
            config.has_button = Some(false);
        });
        rsx! { SideNav { collapsible: config, "Controlled collapsed" } }
    });
    let root = html.split_once('>').unwrap().0;
    assert!(root.contains("data-collapsed=\"true\""), "{root}");
    assert!(!html.contains("<button"), "{html}");
    assert!(html.contains("Controlled collapsed"), "{html}");
}
