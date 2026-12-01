use astryx_dioxus::{UseMenuPressOptions, is_menu_press_activation, use_menu_press};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/use_menu_press.rs"]
mod showcase;

use showcase::UseMenuPressExamples;

#[test]
fn options_default_to_enabled_with_no_trigger_or_delay_override() {
    let options = UseMenuPressOptions::new("[role=menuitem]:not(:disabled)");
    assert_eq!(options.item_selector, "[role=menuitem]:not(:disabled)");
    assert!(options.is_enabled);
    assert!(options.on_trigger_press.is_none());
    assert!(options.long_press_delay_ms.is_none());
}

#[test]
fn the_surface_marker_renders_even_without_a_browser_or_trigger() {
    fn standalone() -> Element {
        let press = use_menu_press(UseMenuPressOptions::new("[role=menuitem]"));
        assert!(!press.is_trigger_click_from_press());
        assert!(!is_menu_press_activation());
        press.cancel();
        rsx! { div { role: "menu", aria_label: "Actions", ..press.menu_props() } }
    }

    let mut dom = VirtualDom::new(standalone);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-astryx-menu-press").count(), 1);
    assert!(html.contains(r#"aria-label="Actions""#));
    assert!(!html.contains("onpointerdown"));
}

#[test]
fn examples_render_menu_and_listbox_semantics_and_their_touch_action_patterns() {
    let mut dom = VirtualDom::new(UseMenuPressExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-astryx-menu-press").count(), 2);
    for expected in [
        r#"aria-controls="press-demo-menu""#,
        r#"aria-labelledby="press-demo-trigger""#,
        r#"role="menu""#,
        r#"role="separator""#,
        r#"role="combobox""#,
        r#"aria-controls="press-demo-listbox""#,
        r#"role="listbox""#,
        r#"role="option""#,
        "touch-action: pinch-zoom",
        "touch-action: pan-y pinch-zoom",
    ] {
        assert!(html.contains(expected), "missing {expected}");
    }
    assert_eq!(html.matches(r#"aria-expanded="false""#).count(), 2);
    assert!(!html.contains("aria-activedescendant"));
}
