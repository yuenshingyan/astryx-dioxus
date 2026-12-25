use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    MenuPressElement, MenuPressPointerType, MenuPressRelease, UseMenuPressOptions,
    is_menu_press_activation, use_menu_press,
};

#[test]
fn ssr_keeps_trigger_and_menu_semantics_without_running_dom_callbacks() {
    fn app(is_enabled: bool) -> Element {
        let mut options = UseMenuPressOptions::new("[role=menuitem]:not([aria-disabled=true])");
        options.is_enabled = is_enabled;
        options.long_press_delay_ms = Some(150);
        options.on_trigger_press = Some(use_callback(|_: MenuPressPointerType| -> bool {
            panic!("SSR cannot open from a native pointer press");
        }));
        options.on_highlight = Some(use_callback(|_: Option<MenuPressElement>| {
            panic!("SSR cannot move native focus");
        }));
        options.on_activate = Some(use_callback(|_: (MenuPressElement, MenuPressRelease)| {
            panic!("SSR cannot activate a native release row");
        }));
        options.on_dismiss = Some(use_callback(|()| {
            panic!("SSR cannot dismiss from a native release");
        }));
        options.get_scroller = Some(use_callback(|()| -> Option<MenuPressElement> {
            panic!("SSR cannot measure a native scroll target");
        }));

        let press = use_menu_press(options);
        press.cancel();
        assert!(!press.is_trigger_click_from_press());
        assert!(!is_menu_press_activation());
        let trigger = press.trigger_props();
        let menu = press.menu_props();
        assert_eq!(trigger.len(), 1);
        assert_eq!(trigger[0].name, "onmounted");
        assert_eq!(menu.len(), 2);
        assert!(menu.iter().any(|attribute| attribute.name == "onmounted"));

        rsx! {
            button {
                id: "actions-trigger",
                aria_haspopup: "menu",
                aria_controls: "actions-menu",
                onclick: |_| (),
                ..trigger,
                "Actions"
            }
            div {
                id: "actions-menu",
                role: "menu",
                aria_labelledby: "actions-trigger",
                ..menu,
                button { role: "menuitem", aria_disabled: "true", "Disabled action" }
            }
        }
    }

    for is_enabled in [true, false] {
        let mut dom = VirtualDom::new_with_props(app, is_enabled);
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(html.matches("data-astryx-menu-press").count(), 1);
        for expected in [
            r#"aria-controls="actions-menu""#,
            r#"role="menu""#,
            r#"aria-labelledby="actions-trigger""#,
            r#"role="menuitem""#,
            r#"aria-disabled="true""#,
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert!(!html.contains("onpointerdown"));
        assert!(!html.contains("oncontextmenu"));
    }
}
