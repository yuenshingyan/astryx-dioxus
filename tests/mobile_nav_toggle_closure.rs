use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::Mutation;
use dioxus::html::{self as html, PlatformEventData, set_event_converter};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellMobileConfig, AppShellMobileNav, AppShellMobileProvider, AppShellMobileState,
    MobileNavToggle,
};

// Only clicks and mount notifications are dispatched here; fail loudly for
// other platform events. This does not require the optional serialize feature.
struct ClickEventConverter;

macro_rules! unsupported_events {
    ($($method:ident => $data:ident),* $(,)?) => {
        $(fn $method(&self, _: &PlatformEventData) -> html::$data {
            panic!("unexpected event conversion: {}", stringify!($method));
        })*
    };
}

impl html::HtmlEventConverter for ClickEventConverter {
    fn convert_mouse_data(&self, event: &PlatformEventData) -> MouseData {
        event
            .downcast::<TestMouseData>()
            .expect("test click payload")
            .clone()
            .into()
    }

    fn convert_mounted_data(&self, event: &PlatformEventData) -> MountedData {
        assert!(event.downcast::<()>().is_some(), "test mounted payload");
        MountedData::new(())
    }

    unsupported_events! {
        convert_animation_data => AnimationData,
        convert_cancel_data => CancelData,
        convert_clipboard_data => ClipboardData,
        convert_composition_data => CompositionData,
        convert_drag_data => DragData,
        convert_focus_data => FocusData,
        convert_form_data => FormData,
        convert_image_data => ImageData,
        convert_keyboard_data => KeyboardData,
        convert_media_data => MediaData,
        convert_pointer_data => PointerData,
        convert_resize_data => ResizeData,
        convert_scroll_data => ScrollData,
        convert_selection_data => SelectionData,
        convert_toggle_data => ToggleData,
        convert_touch_data => TouchData,
        convert_transition_data => TransitionData,
        convert_visible_data => VisibleData,
        convert_wheel_data => WheelData,
    }
}

#[derive(Clone)]
struct TestMouseData;

impl html::HasMouseData for TestMouseData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl html::InteractionLocation for TestMouseData {
    fn client_coordinates(&self) -> html::geometry::ClientPoint {
        Default::default()
    }
    fn page_coordinates(&self) -> html::geometry::PagePoint {
        Default::default()
    }
    fn screen_coordinates(&self) -> html::geometry::ScreenPoint {
        Default::default()
    }
}

impl html::InteractionElementOffset for TestMouseData {
    fn element_coordinates(&self) -> html::geometry::ElementPoint {
        Default::default()
    }
}

impl html::ModifiersInteraction for TestMouseData {
    fn modifiers(&self) -> html::Modifiers {
        html::Modifiers::empty()
    }
}

impl html::PointerInteraction for TestMouseData {
    fn held_buttons(&self) -> html::input_data::MouseButtonSet {
        Default::default()
    }
    fn trigger_button(&self) -> Option<html::input_data::MouseButton> {
        Some(html::input_data::MouseButton::Primary)
    }
}

#[test]
fn click_toggles_context_before_calling_the_caller_and_updates_owned_aria() {
    // SSR has no renderer to install the platform-to-HTML event conversion.
    set_event_converter(Box::new(ClickEventConverter));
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
        let click = Event::new(
            Rc::new(PlatformEventData::new(Box::new(TestMouseData))),
            true,
        );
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
fn mounted_ref_and_host_props_reach_the_same_native_button() {
    set_event_converter(Box::new(ClickEventConverter));
    let mounted_count = Rc::new(RefCell::new(0));
    let mut dom = VirtualDom::new_with_props(
        |mounted_count: Rc<RefCell<usize>>| {
            rsx! {
                AppShellMobileProvider { state: AppShellMobileState {
                    is_mobile: true,
                    is_mobile_nav_enabled: true,
                    ..Default::default()
                },
                    MobileNavToggle {
                        id: "mounted-toggle",
                        class: "toolbar-toggle",
                        style: "margin-inline-start:4px",
                        title: "Navigation action",
                        "data-host-probe": "forwarded",
                        onmounted: move |_| *mounted_count.borrow_mut() += 1,
                    }
                }
            }
        },
        mounted_count.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let listener = |event_name: &str| {
        mutations.edits.iter().find_map(|mutation| match mutation {
            Mutation::NewEventListener { name, id } if name == event_name => Some(*id),
            _ => None,
        })
    };
    let mounted = listener("mounted").expect("forwarded mounted listener");
    assert_eq!(Some(mounted), listener("click"));
    assert_eq!(*mounted_count.borrow(), 0);
    let event = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), false);
    dom.runtime()
        .handle_event("mounted", event.into_any(), mounted);
    assert_eq!(*mounted_count.borrow(), 1);

    let html = render(&dom);
    assert_eq!(html.matches("<button ").count(), 1, "{html}");
    let (button, _) = html.split_once('>').expect("native button opening tag");
    assert!(button.starts_with("<button "), "{html}");
    for expected in [
        "id=\"mounted-toggle\"",
        "toolbar-toggle",
        "style=\"margin-inline-start:4px\"",
        "title=\"Navigation action\"",
        "data-host-probe=\"forwarded\"",
    ] {
        assert!(button.contains(expected), "missing {expected}: {html}");
    }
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
