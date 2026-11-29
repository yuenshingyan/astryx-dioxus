use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, EmptyState, HStack, HeadingLevel, Icon, IconSize,
    SpacingStep,
};

#[component]
fn Illustration(path: &'static str) -> Element {
    rsx! { Icon { size: IconSize::Large, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round", path { d: path } }
    } } }
}

#[component]
pub(super) fn EmptyStateExamples() -> Element {
    const SEARCH: &str = "M21 21l-5-5m2-5a7 7 0 1 1-14 0 7 7 0 0 1 14 0Z";
    const INBOX: &str = "M3 14l3-8h12l3 8v5H3Zm0 0h5l2 3h4l2-3h5";
    const FOLDER: &str = "M3 7v12h18V8h-9l-2-3H3Zm9 3v6m-3-3h6";
    const HEADING_LEVELS: [HeadingLevel; 6] = [
        HeadingLevel::One,
        HeadingLevel::Two,
        HeadingLevel::Three,
        HeadingLevel::Four,
        HeadingLevel::Five,
        HeadingLevel::Six,
    ];
    let mut message = use_signal(|| "");
    let mut phase = use_signal(|| 0);
    let mut heading_index = use_signal(|| 3);
    let mut is_compact = use_signal(|| false);
    let heading_level = HEADING_LEVELS[heading_index()];
    let heading_number = heading_level.number();
    rsx! {
        section { id: "empty-state-examples", "data-astryx-theme": "neutral",
            h2 { "EmptyState" }
            EmptyState { id: "empty-state-showcase",
                title: "No results found", description: "Try adjusting your search or filters to find what you need.",
                icon: rsx! { Illustration { path: SEARCH } },
                actions: rsx! { Button { label: "Clear filters", variant: ButtonVariant::Secondary, onclick: move |_| message.set("Demo: your filters would be cleared here") } },
            }
            h3 { "EmptyState — Actions" }
            EmptyState { id: "empty-state-actions", heading_level: HeadingLevel::Four,
                title: "No results found", description: "Try adjusting your search terms or clearing filters to see more results.",
                icon: rsx! { Illustration { path: SEARCH } },
                actions: rsx! {
                    Button { label: "Go back", variant: ButtonVariant::Secondary, onclick: move |_| message.set("Demo: you would go back to the previous page here") }
                    Button { label: "Clear filters", variant: ButtonVariant::Primary, onclick: move |_| message.set("Demo: your filters would be cleared here") }
                },
            }
            h3 { "EmptyState — Compact" }
            Card { style: "max-inline-size: 18rem;",
                EmptyState { id: "empty-state-compact", heading_level: HeadingLevel::Four, is_compact: true,
                    title: "No notifications", description: "You're all caught up. New notifications will appear here.",
                    icon: rsx! { Illustration { path: INBOX } },
                    actions: rsx! { HStack { gap: SpacingStep::Two,
                        Button { label: "Settings", variant: ButtonVariant::Secondary, size: ButtonSize::Small, onclick: move |_| message.set("Demo: notification settings would open here") }
                        Button { label: "Refresh", variant: ButtonVariant::Primary, size: ButtonSize::Small, onclick: move |_| message.set("Demo: notifications would be checked again here") }
                    } },
                }
            }
            h3 { "Empty list" }
            EmptyState { id: "empty-state-list", heading_level: HeadingLevel::Four,
                title: "No recent projects",
                description: "Projects you open will appear here. Create a project to get started.",
                actions: rsx! { Button { label: "Go to project setup", href: "#empty-state-container" } },
            }
            h3 { id: "empty-state-container", "EmptyState — Container" }
            Card { EmptyState { id: "empty-state-onboarding", heading_level: HeadingLevel::Four,
                title: "No projects yet", description: "Create your first project to start organizing your work. You can invite team members after.",
                icon: rsx! { Illustration { path: FOLDER } },
                actions: rsx! {
                    Button { label: "Import", variant: ButtonVariant::Secondary, onclick: move |_| message.set("Demo: a project import would start here") }
                    Button { label: "Create project", variant: ButtonVariant::Primary, onclick: move |_| message.set("Demo: a new project form would open here") }
                },
            } }
            output { id: "empty-state-action", "{message}" }
            h3 { "Dynamic announcement and layout" }
            button { id: "empty-state-toggle", onclick: move |_| phase.set((phase() + 1) % 4), "Change search results" }
            button {
                id: "empty-state-heading-level",
                onclick: move |_| heading_index.set((heading_index() + 1) % HEADING_LEVELS.len()),
                "Change heading level (currently {heading_number})"
            }
            label {
                input { id: "empty-state-density", r#type: "checkbox", checked: is_compact(), onchange: move |event| is_compact.set(event.checked()) }
                "Compact layout"
            }
            if phase() != 3 {
                EmptyState { id: "empty-state-dynamic", heading_level, is_compact: is_compact(),
                    title: if phase() == 0 { "Nothing to review" } else { "No matching results" },
                    description: if phase() < 2 { "Try another query." } else { "Try fewer filters." },
                    actions: rsx! {
                        Button { label: "Reset search", variant: ButtonVariant::Secondary, onclick: move |_| phase.set(0) }
                        Button { label: "Search again", onclick: move |_| phase.set((phase() + 1) % 4) }
                    },
                }
            }
        }
    }
}
