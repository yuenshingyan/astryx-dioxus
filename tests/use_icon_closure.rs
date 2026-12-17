use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread::spawn;

use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    IconEntry, IconFactory, IconRequest, Theme, ThemeName, get_registered_theme,
    get_registered_themes, register_icons, register_theme, use_icon,
};

fn first(request: IconRequest) -> Element {
    rsx! { svg { "data-registry-artwork": "first", "data-request-size": request.size.as_str(), "data-request-variant": request.variant } }
}
fn second(_: IconRequest) -> Element {
    rsx! { svg { "data-registry-artwork": "second" } }
}

#[test]
fn registered_definitions_replace_same_name_and_snapshots_are_detached() {
    let name = "use-icon-registry-snapshot";
    assert!(get_registered_theme("").is_none());
    assert!(get_registered_theme("use-icon-unregistered").is_none());
    let theme = ThemeName::new(name)
        .unwrap()
        .with_icon_factories([("success".into(), first as IconFactory)])
        .unwrap();
    register_theme(theme.clone());
    assert_eq!(get_registered_theme(name), Some(theme.clone()));
    let mut snapshot = get_registered_themes();
    snapshot.remove(name);
    assert_eq!(get_registered_theme(name), Some(theme));
    let replacement = ThemeName::new(name)
        .unwrap()
        .with_icon_factories([("success".into(), second as IconFactory)])
        .unwrap();
    register_theme(replacement.clone());
    assert_eq!(get_registered_theme(name), Some(replacement));
}

#[test]
fn registration_and_resolution_are_server_safe_across_threads() {
    let theme = ThemeName::new("use-icon-registry-thread")
        .unwrap()
        .with_icon_factories([("success".into(), first as IconFactory)])
        .unwrap();
    register_theme(theme);
    let html = spawn(|| {
        let theme = get_registered_theme("use-icon-registry-thread").unwrap();
        render_element(rsx! { Theme { theme, Raw {} } })
    })
    .join()
    .unwrap();
    assert!(html.starts_with("<div"));
    assert!(html.contains("data-registry-artwork=\"first\" data-request-size=\"md\""));
    assert!(!html.contains("data-request-variant="));
}

#[path = "../examples/showcase/use_icon.rs"]
mod recipe;
use recipe::UseIconHookUsage;

#[test]
fn named_source_recipe_has_both_status_rows_with_actual_theme_artwork() {
    let html = render_element(rsx! { UseIconHookUsage {} });
    for label in ["Current theme", "Theme with its own status icons"] {
        assert!(html.contains(label));
    }
    for label in ["Passed", "Flaky", "Failed"] {
        assert_eq!(html.matches(&format!(">{label}</span>")).count(), 2);
    }
    assert_eq!(html.matches("<svg").count(), 6);
    assert_eq!(html.matches("data-slot=\"icon\"").count(), 3);
    assert!(!html.contains("role=\"img\""));
}

#[component]
fn Raw() -> Element {
    use_icon("success")
}

#[test]
fn explicit_registration_does_not_mutate_mounted_provider_identity_or_ssr_root() {
    let provider = ThemeName::new("use-icon-same-provider")
        .unwrap()
        .with_icon_factories([("success".into(), first as IconFactory)])
        .unwrap();
    register_theme(
        provider
            .clone()
            .with_icon_factories([("success".into(), second as IconFactory)])
            .unwrap(),
    );
    let html = render_element(rsx! { Theme { theme: provider, Raw {} } });
    assert!(html.contains("data-registry-artwork=\"first\""));
    assert!(!html.contains("data-registry-artwork=\"second\""));
    // There is no document root in SSR; merely registering a theme cannot select it.
    let outside = render_element(rsx! { Raw {} });
    assert!(outside.starts_with("<svg"));
    assert!(!outside.contains("data-registry-artwork="));
}

#[component]
fn CallbackConstruction() -> Element {
    let mut visible = use_signal(|| false);
    let mut node = use_signal(|| rsx! {});
    rsx! { button { onclick: move |_| { node.set(use_icon("success")); visible.set(true); }, "Create raw artwork" }
        if visible() { {node()} }
    }
}

#[test]
fn helper_construction_keeps_no_runtime_no_scope_and_event_paths_safe() {
    let unscoped = use_icon("check");
    let html = render_element(unscoped);
    assert!(html.starts_with("<svg") && html.contains("M5 13l4 4L19 7"));
    let raw = {
        let dom = VirtualDom::new(|| rsx! {});
        dom.in_runtime(|| use_icon("clock"))
    };
    let after_runtime_drop = render_element(raw);
    assert!(after_runtime_drop.starts_with("<svg") && after_runtime_drop.contains("<circle"));
    let html = render_element(rsx! { CallbackConstruction {} });
    assert!(html.contains("Create raw artwork"));
}

#[test]
fn callsite_not_eventual_placement_selects_the_provider() {
    fn root_caller() -> Element {
        let node = use_icon("success");
        let theme = ThemeName::CORE
            .with_icon_factories([("success".into(), first as IconFactory)])
            .unwrap();
        rsx! { Theme { theme, {node} } }
    }
    let mut dom = VirtualDom::new(root_caller);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("data-registry-artwork"));
    assert!(html.contains("<svg"));
}

struct Retained(Rc<RefCell<Option<Element>>>);
impl Clone for Retained {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}
impl PartialEq for Retained {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
#[component]
fn CaptureProviderNode(retained: Retained) -> Element {
    let node = use_icon("success");
    retained.0.replace(Some(node.clone()));
    node
}

#[test]
fn retained_provider_node_does_not_borrow_a_disposed_scope() {
    let retained = Retained(Rc::new(RefCell::new(None)));
    let theme = ThemeName::CORE
        .with_icon_factories([("success".into(), first as IconFactory)])
        .unwrap();
    let html = render_element(
        rsx! { Theme { theme, CaptureProviderNode { retained: retained.clone() } } },
    );
    assert!(html.contains("data-registry-artwork=\"first\""));
    let node = retained.0.borrow_mut().take().unwrap();
    let after_drop = render_element(node);
    assert!(
        after_drop.starts_with("<svg") && after_drop.contains("data-registry-artwork=\"first\"")
    );
}

#[test]
fn ordinary_caller_render_re_evaluates_same_name_without_remounting_lookup() {
    #[derive(Clone, PartialEq)]
    struct Caller(Rc<Cell<u32>>);
    fn caller(props: Caller) -> Element {
        let count = props.0.get();
        rsx! { output { "{count}" } {use_icon("use-icon-late-global")} }
    }
    let count = Rc::new(Cell::new(1_u32));
    let render_count = Rc::clone(&count);
    assert!(
        register_icons([(
            "use-icon-late-global".into(),
            IconEntry::Renderer(Rc::new(move |_| {
                let value = render_count.get();
                rsx! { svg { "data-current-value": "{value}" } }
            }))
        )])
        .is_ok()
    );
    let mut dom = VirtualDom::new_with_props(caller, Caller(Rc::clone(&count)));
    dom.rebuild_in_place();
    assert!(render(&dom).contains("data-current-value=\"1\""));
    count.set(2);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(render(&dom).contains("data-current-value=\"2\""));
}
