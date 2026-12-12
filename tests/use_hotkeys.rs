use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Hotkey, use_hotkeys};

#[path = "../examples/showcase/use_hotkeys.rs"]
mod showcase;
use showcase::UseHotkeysExamples;

#[test]
fn registration_defaults_to_enabled_but_skips_typing_targets() {
    let registration = Hotkey::new("mod+k", |_| {});
    assert_eq!(registration.keys, "mod+k");
    assert!(!registration.allow_in_inputs);
    assert!(!registration.is_disabled);
}

#[test]
fn registrations_keep_independent_keys_and_policies() {
    let palette = Hotkey::new("mod+k", |_| {});
    let mut close = Hotkey::new("escape", |_| {});
    close.allow_in_inputs = true;
    close.is_disabled = true;

    assert_eq!(palette.keys, "mod+k");
    assert!(!palette.allow_in_inputs);
    assert!(!palette.is_disabled);
    assert_eq!(close.keys, "escape");
    assert!(close.allow_in_inputs);
    assert!(close.is_disabled);
    close.is_disabled = false;
    assert!(!close.is_disabled);
    assert!(close.allow_in_inputs);
}

#[test]
fn server_render_neither_activates_nor_renders_hotkeys() {
    fn app() -> Element {
        use_hotkeys([
            Hotkey::new("mod+k", |_| {
                panic!("a server render cannot produce a keydown")
            }),
            Hotkey::new("?", |_| panic!("a server render cannot produce a keydown")),
        ]);
        rsx! { p { "Caller markup only" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<p>Caller markup only</p>");
}

#[test]
fn named_example_exposes_search_and_a_single_key_opt_out() {
    let mut dom = VirtualDom::new(UseHotkeysExamples);
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("useHotkeys — Search and Help Shortcuts"));
    assert!(html.contains("placeholder=\"Search projects\""));
    assert!(html.contains("role=\"switch\""));
    assert!(html.contains("Single-key shortcuts"));
    assert!(html.contains("aria-labelledby=\"hotkeys-help-title\""));
    assert!(html.contains("aria-label=\"Control + K\""));
    assert!(html.contains("Project: Atlas"));
    assert!(html.contains("Command Palette and Project Navigation"));
    assert!(html.contains("aria-label=\"Project command palette\""));
    assert!(html.contains("aria-label=\"Alt + Up arrow\""));
    assert!(html.contains("aria-label=\"Alt + Down arrow\""));
}
