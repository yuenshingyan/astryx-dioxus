use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::html::{ModifiersInteraction, PointerInteraction};
use dioxus::prelude::*;

use astryx_dioxus::{
    Button, Link, LinkComponent, LinkComponentType, LinkProvider, LinkRenderProps,
    LinkRouterDestination, LinkRouterDestinationValue,
};

struct ProfileRoute {
    pathname: String,
    view: String,
}

impl LinkRouterDestination for ProfileRoute {
    fn pathname(&self) -> Option<&str> {
        Some(&self.pathname)
    }
}

#[component]
pub(super) fn LinkProviderExamples() -> Element {
    let destination = use_signal(|| "Workspace: /dashboard".to_owned());
    let mut is_admin = use_signal(|| false);
    let workspace = use_callback(move |props| router_link(props, destination, "Workspace"));
    let admin = use_callback(move |props| router_link(props, destination, "Administration"));
    let native = use_hook(|| LinkComponentType::from(LinkComponent::Native));
    let profile = use_hook(|| {
        LinkRouterDestinationValue::new(Rc::new(ProfileRoute {
            pathname: "/profile".to_owned(),
            view: "activity".to_owned(),
        }))
    });
    let active = if is_admin() { admin } else { workspace };
    rsx! {
        section { id: "link-provider-examples",
            h2 { "Link Provider" }
            p { "The application owns navigation. Links keep their native targets, modified clicks, attributes, and handlers." }
            Button { label: "Switch the outer navigation provider", onclick: move |_| is_admin.set(!is_admin()) }
            LinkProvider { component: active,
                h3 { "Inherited navigation" }
                Link { href: "/dashboard", is_standalone: true, "Dashboard" }
                Button { label: "Settings", href: "/settings" }
                Link { href: "/dashboard", "to": "/profile", is_standalone: true, "Profile through an explicit router destination" }
                Link { href: "/profile?view=activity", attributes: vec![profile.clone().into_to_attribute()], is_standalone: true, "Profile activity through an application route object" }
                Link { href: "/locked", is_disabled: true, is_standalone: true, "Unavailable destination" }
                h3 { "Explicit control override" }
                Link { href: "/reports", render_link: Some(admin), is_standalone: true, "Administration reports" }
                Link { href: "#link-provider-notes", render_link: Some(native), is_standalone: true, "Native page link" }
                h3 { "Nearest provider" }
                LinkProvider { component: workspace,
                    Link { href: "/projects", is_standalone: true, "Workspace projects" }
                }
                h3 { "Native subtree" }
                LinkProvider { component: native,
                    Link { href: "#link-provider-notes", is_standalone: true, "Read the navigation notes" }
                }
                h3 { "Outer provider resumes" }
                Link { href: "/activity", is_standalone: true, "Activity" }
            }
            p { role: "status", "Current application route: {destination}" }
            p { id: "link-provider-notes", "Native page links remain ordinary anchors. Custom adapters receive the link's original destinations and own the routing decision." }
        }
    }
}

fn router_link(
    mut props: LinkRenderProps,
    mut destination: Signal<String>,
    area: &'static str,
) -> Element {
    let route = match props.take_router_destination() {
        Some(destination) => destination
            .get::<ProfileRoute>()
            .map(|route| format!("{}?view={}", route.pathname, route.view)),
        None => props.take_to(),
    };
    let can_route = route
        .as_deref()
        .is_some_and(|route| route.starts_with('/') && !route.starts_with("//"))
        && props
            .target
            .as_deref()
            .is_none_or(|target| target == "_self")
        && !props
            .attributes
            .iter()
            .any(|attribute| attribute.name.eq_ignore_ascii_case("download"));
    rsx! {
        a { href: props.href, target: props.target, rel: props.rel,
            onkeydown: props.onkeydown, onmounted: props.onmounted,
            onclick: move |event: MouseEvent| {
                props.onclick.call(event.clone());
                if can_route && event.default_action_enabled() && event.modifiers().is_empty()
                    && event.trigger_button() == Some(MouseButton::Primary)
                    && let Some(route) = &route
                {
                    event.prevent_default();
                    destination.set(format!("{area}: {route}"));
                }
            },
            ..props.attributes, {props.children}
        }
    }
}
