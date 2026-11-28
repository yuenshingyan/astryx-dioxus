use dioxus::prelude::*;

use astryx_dioxus::{
    BreadcrumbItem, Breadcrumbs, BreadcrumbsVariant, Icon, IconSize, LinkRenderProps, SpacingStep,
    Text, TextColor, TextType, VStack,
};

const ROW: &str =
    "display:flex;flex-wrap:wrap;gap:var(--spacing-1);list-style:none;margin:0;padding:0";

// Heroicons v2.2.0 / optimized/24/outline (MIT); see THIRD_PARTY_NOTICES.md.
const HOME: &str = "m2.25 12 8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25";

fn router_link(props: LinkRenderProps) -> Element {
    rsx! {
        a { "data-breadcrumb-router": "true", href: props.href, target: props.target, rel: props.rel,
            onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
            ..props.attributes, {props.children}
        }
    }
}

#[component]
pub(super) fn BreadcrumbItemExamples() -> Element {
    let mut has_last = use_signal(|| true);
    let mut has_explicit_current = use_signal(|| false);
    let mut is_last_excluded = use_signal(|| false);
    let mut activation = use_signal(|| "");
    rsx! {
        section { id: "breadcrumb-item-examples", "data-astryx-theme": "neutral",
            h2 { "BreadcrumbItem" }
            h3 { "Basic" }
            Breadcrumbs { label: "Settings breadcrumbs",
                BreadcrumbItem { href: "/", "Home" }
                BreadcrumbItem { href: "/settings", "Settings" }
                BreadcrumbItem { is_current: true, "Profile" }
            }
            h3 { "Showcase" }
            VStack { id: "breadcrumb-item-showcase", gap: SpacingStep::Four,
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "With start icon" }
                    Breadcrumbs { label: "Breadcrumb with a start icon",
                        BreadcrumbItem { href: "/", start_icon: rsx! {
                            Icon { size: IconSize::Small, icon: rsx! {
                                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: HOME }
                                }
                            } }
                        }, "Home" }
                        BreadcrumbItem { href: "/docs", "Docs" }
                        BreadcrumbItem { is_current: true, "Components" }
                    }
                }
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "As current page (non-link)" }
                    Breadcrumbs { label: "Breadcrumb ending on the current page",
                        BreadcrumbItem { href: "/", "Home" }
                        BreadcrumbItem { href: "/settings", "Settings" }
                        BreadcrumbItem { is_current: true, "Profile" }
                    }
                }
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Supporting variant" }
                    Breadcrumbs { label: "Supporting breadcrumb", variant: BreadcrumbsVariant::SUPPORTING,
                        BreadcrumbItem { href: "/", "Home" }
                        BreadcrumbItem { href: "/admin", "Admin" }
                        BreadcrumbItem { href: "/admin/users", "Users" }
                        BreadcrumbItem { is_current: true, "Permissions" }
                    }
                }
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "With onClick handler (no href)" }
                    Breadcrumbs { label: "Breadcrumb with click handlers",
                        BreadcrumbItem { on_click: move |_| activation.set("Dashboard"), "Dashboard" }
                        BreadcrumbItem { id: "breadcrumb-projects", on_click: move |_| activation.set("Projects"), "Projects" }
                        BreadcrumbItem { is_current: true, "Project Alpha" }
                    }
                }
            }
            output { id: "breadcrumb-action-result", "{activation}" }
            h3 { "Automatic current page" }
            button { id: "breadcrumb-toggle", onclick: move |_| has_last.toggle(), "Toggle last item" }
            button { id: "breadcrumb-explicit-toggle", onclick: move |_| has_explicit_current.toggle(), "Toggle explicit current page" }
            button { id: "breadcrumb-exclude-toggle", onclick: move |_| is_last_excluded.toggle(), "Toggle last item opt-out" }
            ol { id: "breadcrumb-auto", style: ROW,
                BreadcrumbItem { href: "#breadcrumb-item-examples", is_current: has_explicit_current().then_some(true), "Home" }
                if has_last() {
                    BreadcrumbItem { href: "#breadcrumb-auto", render_link: router_link,
                        is_current: is_last_excluded().then_some(false), span { "Details" } }
                }
            }
        }
    }
}
