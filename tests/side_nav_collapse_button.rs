use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShellMobileProvider, AppShellMobileState, ButtonSize, InternationalizationProvider,
    MessagesByLocale, SideNav, SideNavCollapseButton, SideNavControlledCollapsible,
};

#[path = "../examples/showcase/side_nav_collapse_button.rs"]
mod showcase;

use showcase::SideNavCollapseButtonExamples;

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn no_state_source_renders_no_button() {
    let mut dom = VirtualDom::new(|| rsx! { SideNavCollapseButton {} });
    dom.rebuild_in_place();
    assert!(!render(&dom).contains("<button"));
}

#[test]
fn controlled_state_renders_custom_named_icon_only_button() {
    fn app() -> Element {
        let config = SideNavControlledCollapsible {
            is_collapsed: true,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        rsx! { SideNavCollapseButton { collapsible: config, label: "Toggle navigation", span { "Custom glyph" } } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "aria-label=\"Toggle navigation\"",
        "data-variant=\"ghost\"",
        "data-icon-only=\"true\"",
        "Custom glyph",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("__chevron"), "{html}");
    assert!(!html.contains(">Toggle navigation<"), "{html}");
}

#[test]
fn default_action_names_are_localized_and_explicit_size_overrides_default() {
    let html = render_app(|| {
        let messages: MessagesByLocale = [(
            "fr".into(),
            [
                (
                    "@astryx.sideNavCollapseButton.collapseSidebar".into(),
                    "Replier".into(),
                ),
                (
                    "@astryx.sideNavCollapseButton.expandSidebar".into(),
                    "Déplier".into(),
                ),
            ]
            .into_iter()
            .collect(),
        )]
        .into_iter()
        .collect();
        let expanded = SideNavControlledCollapsible {
            is_collapsed: false,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        let collapsed = SideNavControlledCollapsible {
            is_collapsed: true,
            ..expanded
        };
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                SideNavCollapseButton { collapsible: expanded }
                SideNavCollapseButton { collapsible: collapsed, size: ButtonSize::Large }
            }
        }
    });
    let mut buttons = html.split("<button").skip(1);
    let expanded = buttons.next().unwrap();
    let collapsed = buttons.next().unwrap();
    for (button, name, size) in [(expanded, "Replier", "md"), (collapsed, "Déplier", "lg")] {
        assert!(
            button.contains(&format!("aria-label=\"{name}\"")),
            "{button}"
        );
        assert!(
            button.contains(&format!("data-size=\"{size}\"")),
            "{button}"
        );
    }
    assert!(!expanded.contains("data-collapsed"), "{expanded}");
    assert!(collapsed.contains("data-collapsed=\"true\""), "{collapsed}");
}

#[test]
fn app_shell_mobile_scope_hides_the_control() {
    let html = render_app(|| {
        let config = SideNavControlledCollapsible {
            is_collapsed: false,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState { is_mobile: true, ..Default::default() },
                SideNavCollapseButton { collapsible: config, id: "mobile" }
            }
            AppShellMobileProvider { state: AppShellMobileState { is_mobile_nav_enabled: true, ..Default::default() },
                SideNavCollapseButton { collapsible: config, id: "desktop" }
            }
        }
    });
    assert!(!html.contains("id=\"mobile\""), "{html}");
    assert!(html.contains("id=\"desktop\""), "{html}");
}

#[test]
fn configured_default_collapses_the_rail_and_names_its_built_in_button() {
    let html = render_app(|| {
        let config = SideNavControlledCollapsible {
            is_collapsed: false,
            on_collapsed_change: EventHandler::new(|_| {}),
        }
        .with_options(|config| {
            *config = Default::default();
            config.default_is_collapsed = Some(true);
            config.button_label = Some("Toggle rail".into());
        });
        rsx! {
            SideNav { collapsible: config, "Items" }
            SideNav { footer_icons: rsx! { SideNavCollapseButton {} }, "Fixed" }
        }
    });
    let (rail, _) = html.split_once('>').unwrap();
    assert!(rail.contains("data-collapsed=\"true\""), "{rail}");
    assert_eq!(html.matches("<button").count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Toggle rail\""), "{html}");
    assert!(html.contains("data-size=\"sm\""), "{html}");
}

#[test]
fn named_examples_use_real_side_nav_footers_and_inherit_their_small_size() {
    let html = render_app(SideNavCollapseButtonExamples);
    let mut rails = html.split("<nav").skip(1);
    let basic = rails.next().unwrap();
    let showcase = rails.next().unwrap();
    let basic = basic.split_once("</nav>").unwrap().0;
    let showcase = showcase.split_once("</nav>").unwrap().0;
    assert!(!basic.contains("Workspace"));
    assert!(showcase.contains(">Workspace<"));
    assert!(showcase.contains(">Main<"));
    for (rail, id) in [(basic, "collapse-basic"), (showcase, "collapse-workspace")] {
        let (items, footer) = rail
            .split_once("class=\"astryx-side-nav__footer-row\"")
            .unwrap();
        for expected in ["aria-current=\"page\"", ">Home<", ">Projects<"] {
            assert!(items.contains(expected), "{items}");
        }
        assert_eq!(rail.matches("<button").count(), 1, "{rail}");
        assert!(footer.contains(&format!("id=\"{id}\"")), "{footer}");
        assert!(footer.contains("data-size=\"sm\""), "{footer}");
    }
}
