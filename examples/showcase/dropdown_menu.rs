use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    ButtonVariant, DropdownMenu, DropdownMenuButton, DropdownMenuDivider, DropdownMenuItem,
    DropdownMenuItemData, DropdownMenuItemTarget, DropdownMenuItemVariant, DropdownMenuOption,
    DropdownMenuPresentation, DropdownMenuTriggerProps, IconButton, LinkProvider, LinkRenderProps,
};

#[component]
pub(super) fn DropdownMenuExamples() -> Element {
    let mut action = use_signal(|| "No action selected");
    let mut divider_clicks = use_signal(|| 0);
    let mut is_pinned = use_signal(|| false);
    let mut selected_before_navigation = use_signal(|| false);
    rsx! {
        section { id: "dropdown-menu-examples",
            h2 { "Dropdown Menu" }
            DropdownMenu { label: "Actions",
                DropdownMenuItem { label: "Edit", onclick: move |_| action.set("Edit") }
                DropdownMenuItem { label: "Duplicate", is_disabled: true }
                DropdownMenuDivider {
                    id: "dropdown-menu-actions-divider", class: "actions-divider", style: "margin-block: 8px",
                    onmounted: move |_event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(element) = _event.data().downcast::<WebElement>() {
                            element.set_attribute("data-mounted", "true").expect("valid mount marker");
                        }
                    },
                    attributes: vec![onclick(move |_| divider_clicks += 1)],
                }
                DropdownMenuItem { label: "Delete", variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| action.set("Delete"),
                }
            }
            output { "data-divider-clicks": "{divider_clicks()}", "data-selection-before-navigation": "{selected_before_navigation()}", "{action()}" }
            button { r#type: "button", id: "dropdown-menu-after", "After menu" }
            div { id: "dropdown-menu-keep-open",
                DropdownMenu { label: "Preview options",
                    DropdownMenuItem { label: if is_pinned() { "Unpin preview" } else { "Pin preview" },
                        has_close_on_select: false, onclick: move |_| is_pinned.toggle(),
                    }
                    DropdownMenuItem { label: "Done" }
                }
            }
            div { id: "dropdown-menu-link-rows",
                LinkProvider { component: destination_link,
                    DropdownMenu { label: "Destinations",
                        DropdownMenuItem { label: "Calendar examples", href: "#calendar-examples",
                            id: "dropdown-menu-calendar-link", class: "calendar-destination", style: "font-weight: 600",
                            "data-row-purpose": "examples", "aria-current": "false",
                            end_content: rsx! { span { "On this page" } },
                            attributes: vec![onmounted(mark_mounted_destination)],
                            onclick: move |_| {
                                selected_before_navigation.set(is_before_calendar_navigation());
                                action.set("Opened calendar");
                            },
                        }
                        DropdownMenuItem { label: "Unavailable destination", href: "#calendar-examples", is_disabled: true,
                            onclick: move |_| action.set("Unavailable destination selected"),
                        }
                        DropdownMenuItem { label: "Blocked destination", href: "javascript:void(0)" }
                        DropdownMenuItem { label: "Carousel in a new tab", href: "#carousel-examples", target: DropdownMenuItemTarget::NewTab,
                            rel: "external NoOpener opener", onclick: move |_| action.set("Opened carousel"),
                        }
                    }
                }
            }
            DropdownMenuDataExamples {}
            DropdownMenuRegionsExample {}
        }
    }
}

fn destination_link(props: LinkRenderProps) -> Element {
    rsx! {
        a { href: props.href, target: props.target, rel: props.rel, onclick: props.onclick,
            "data-link-adapter": "example", ..props.attributes, {props.children}
        }
    }
}

fn mark_mounted_destination(event: MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    if let Some(row) = event.data().downcast::<WebElement>()
        && row.get_attribute("role").as_deref() == Some("menuitem")
    {
        let _ = row.set_attribute("data-mounted", "true");
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = event;
}

fn is_before_calendar_navigation() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.location().hash().ok())
            .is_some_and(|hash| hash != "#calendar-examples")
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

fn action(label: &'static str, mut last_action: Signal<&'static str>) -> DropdownMenuItemData {
    DropdownMenuItemData {
        onclick: Some(EventHandler::new(move |_| last_action.set(label))),
        ..DropdownMenuItemData::new(label)
    }
}

fn actions(labels: &[&'static str], last_action: Signal<&'static str>) -> Vec<DropdownMenuOption> {
    labels
        .iter()
        .map(|label| DropdownMenuOption::Item(action(label, last_action)))
        .collect()
}

#[component]
fn DropdownMenuDataExamples() -> Element {
    let last_action = use_signal(|| "No action selected");
    let mut preview_open = use_signal(|| true);
    let mut safe_actions = actions(
        &["Edit", "Duplicate", "Move to folder", "Archive"],
        last_action,
    );
    safe_actions.extend([
        DropdownMenuOption::Divider,
        DropdownMenuOption::Item(DropdownMenuItemData {
            variant: DropdownMenuItemVariant::Destructive,
            ..action("Delete", last_action)
        }),
    ]);
    let mut icon_actions = actions(&["Copy link", "Download", "Print"], last_action);
    icon_actions.extend([
        DropdownMenuOption::Divider,
        DropdownMenuOption::Item(action("Report", last_action)),
    ]);
    let mut team_actions = actions(&["Invite member", "Edit roles"], last_action);
    team_actions.push(DropdownMenuOption::Divider);
    team_actions.extend(["Transfer ownership", "Delete team"].map(|label| {
        DropdownMenuOption::Item(DropdownMenuItemData {
            is_disabled: true,
            ..DropdownMenuItemData::new(label)
        })
    }));
    let sections = vec![
        DropdownMenuOption::Section {
            id: None,
            title: Some("Create".to_owned()),
            items: actions(
                &["New document", "New spreadsheet", "New folder"],
                last_action,
            ),
        },
        DropdownMenuOption::Section {
            id: None,
            title: Some("Manage".to_owned()),
            items: actions(&["Share", "Move", "Archive"], last_action),
        },
    ];
    rsx! {
        section { id: "dropdown-menu-actions",
            h3 { "DropdownMenu — Actions" }
            DropdownMenu { label: "Actions", items: safe_actions }
        }
        DropdownMenuBottomSheet { last_action }
        section { id: "dropdown-menu-no-chevron",
            h3 { "DropdownMenu — Icon Trigger" }
            DropdownMenu {
                button: DropdownMenuButton { label: "More actions".to_owned(), is_icon_only: true,
                    variant: ButtonVariant::Ghost, icon: Some(rsx! { span { "aria-hidden": "true", "⋯" } }),
                    ..DropdownMenuButton::default()
                },
                has_chevron: false, items: icon_actions,
            }
        }
        section { id: "dropdown-menu-showcase",
            h3 { "DropdownMenu" }
            DropdownMenu { label: "Actions", items: actions(&["Edit", "Duplicate", "Delete"], last_action),
                is_menu_open: preview_open(), on_open_change: move |open| preview_open.set(open),
            }
        }
        section { id: "dropdown-menu-disabled",
            h3 { "DropdownMenu — Disabled" }
            DropdownMenu { label: "Manage team", items: team_actions }
            p { "Ownership transfer and team deletion require administrator permission." }
        }
        section { id: "dropdown-menu-sections",
            h3 { "DropdownMenu — Sections" }
            DropdownMenu { label: "File", trigger_variant: ButtonVariant::Ghost, items: sections }
        }
        output { "Last action: {last_action()}" }
    }
}

#[component]
fn DropdownMenuRegionsExample() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        section { id: "dropdown-menu-regions",
            h3 { "DropdownMenu — Header and footer" }
            DropdownMenu {
                render_trigger: |trigger: DropdownMenuTriggerProps| rsx! {
                    IconButton { label: "Filter actions", variant: ButtonVariant::Ghost,
                        icon: rsx! { span { "aria-hidden": "true", "⋯" } },
                        attributes: trigger.attributes(),
                    }
                },
                is_menu_open: is_open(), on_open_change: move |open| is_open.set(open),
                header: rsx! { label { "Filter actions " input { r#type: "search" } } },
                footer: rsx! { button { r#type: "button", onclick: move |_| is_open.set(false), "Done" } },
                DropdownMenuItem { label: "Edit" }
                DropdownMenuItem { label: "Archive" }
            }
        }
    }
}

#[component]
fn DropdownMenuBottomSheet(last_action: Signal<&'static str>) -> Element {
    let mut is_compact_touch = use_signal(|| false);
    let mut media = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *media.peek() {
            let _ = eval.send(());
        }
    });
    let presentation = if is_compact_touch() {
        DropdownMenuPresentation::BottomSheet
    } else {
        DropdownMenuPresentation::Popover
    };
    let items = [
        ("Edit project", "M15 4l5 5M4 20l5-1L21 7l-5-5L4 14z"),
        ("Duplicate project", "M8 8h12v12H8zM16 8V4H4v12h4"),
        ("Share project", "M12 16V3m-4 4 4-4 4 4M7 11H4v10h16V11h-3"),
        ("Archive project", "M3 4h18v5H3zm2 5v11h14V9m-9 4h4"),
    ]
    .into_iter()
    .map(|(label, outline)| {
        DropdownMenuOption::Item(DropdownMenuItemData {
            icon: Some(rsx! { svg { width: "16", height: "16", view_box: "0 0 24 24",
                fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
                path { d: outline }
            } }),
            ..action(label, last_action)
        })
    })
    .collect::<Vec<_>>();
    rsx! {
        section { id: "dropdown-menu-adaptive",
            onmounted: move |_| {
                let mut eval = document::eval(r#"
                    const query = matchMedia('(max-width: 639px) and (pointer: coarse) and (hover: none)');
                    const report = () => dioxus.send(query.matches);
                    query.addEventListener('change', report);
                    try { report(); await dioxus.recv(); }
                    finally { query.removeEventListener('change', report); }
                "#);
                media.set(Some(eval));
                spawn(async move {
                    while let Ok(matches) = eval.recv::<bool>().await { is_compact_touch.set(matches); }
                });
            },
            h3 { "DropdownMenu — Adaptive presentation" }
            DropdownMenu { label: "Project actions", presentation, items }
        }
    }
}
