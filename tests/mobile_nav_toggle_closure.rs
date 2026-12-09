use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::Mutation;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellMobileConfig, AppShellMobileNav, AppShellMobileProvider, AppShellMobileState,
    MobileNavToggle,
};

#[test]
fn click_toggles_context_before_calling_the_caller_and_updates_owned_aria() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |calls: Rc<RefCell<Vec<&'static str>>>| {
            let mut is_open = use_signal(|| false);
            let toggle_calls = calls.clone();
            let toggle = use_callback(move |()| {
                is_open.toggle();
                toggle_calls.borrow_mut().push("toggle");
            });
            rsx! {
                AppShellMobileProvider { state: AppShellMobileState {
                    is_mobile: true,
                    is_mobile_nav_enabled: true,
                    is_mobile_nav_open: is_open(),
                    mobile_nav_id: Some("managed-navigation".into()),
                    toggle_mobile_nav: Some(toggle),
                },
                    MobileNavToggle {
                        "aria-expanded": "wrong",
                        "aria-controls": "wrong",
                        onclick: move |_| calls.borrow_mut().push(if is_open() {
                            "caller sees open"
                        } else {
                            "caller sees closed"
                        }),
                    }
                }
            }
        },
        calls.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let button = mutations
        .edits
        .iter()
        .find_map(|mutation| match mutation {
            Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
            _ => None,
        })
        .expect("the toggle button listens for click");

    for is_open in [true, false] {
        let click = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
        dom.runtime()
            .handle_event("click", click.into_any(), button);
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert!(
            html.contains(&format!("aria-expanded=\"{is_open}\"")),
            "{html}"
        );
        assert!(
            html.contains("aria-controls=\"managed-navigation\""),
            "{html}"
        );
        assert!(!html.contains("wrong"), "{html}");
    }
    assert_eq!(
        calls.borrow().as_slice(),
        ["toggle", "caller sees open", "toggle", "caller sees closed"]
    );
}

#[test]
fn app_shell_gates_explicit_toggle_for_desktop_absent_disabled_and_custom_navigation() {
    for (mobile_nav, has_nav, should_render) in [
        (AppShellMobileNav::Auto, true, false),
        (
            AppShellMobileNav::Config(AppShellMobileConfig {
                default_is_mobile: true,
                ..Default::default()
            }),
            false,
            false,
        ),
        (AppShellMobileNav::Disabled, true, false),
        (
            AppShellMobileNav::Custom(rsx! { aside { "Caller-owned navigation" } }),
            true,
            false,
        ),
        (
            AppShellMobileNav::Config(AppShellMobileConfig {
                default_is_mobile: true,
                has_toggle: false,
                ..Default::default()
            }),
            true,
            true,
        ),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(mobile_nav, has_nav): (AppShellMobileNav, bool)| {
                let side_nav = has_nav.then(|| rsx! { nav { "Destinations" } });
                rsx! {
                    AppShell { mobile_nav, side_nav,
                        MobileNavToggle { id: "explicit-toggle" }
                    }
                }
            },
            (mobile_nav, has_nav),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(
            html.contains("id=\"explicit-toggle\""),
            should_render,
            "{html}"
        );
        assert_eq!(
            html.matches("data-testid=\"mobile-nav-toggle\"").count(),
            usize::from(should_render),
            "{html}"
        );
    }
}
