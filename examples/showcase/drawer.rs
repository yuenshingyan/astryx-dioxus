use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, DialogPurpose, Drawer, DrawerExperimental, DrawerHeader, DrawerSide,
    HStack, Layout, LayoutContent, LayoutFooter, SizeValue, SpacingStep, StackMainAlignment,
    StackWrap, TextInput, VStack,
};

#[component]
pub(super) fn DrawerExamples() -> Element {
    let mut open = use_signal(|| false);
    let mut should_focus_name = use_signal(|| false);
    rsx! {
        section { id: "drawer-examples", dir: "rtl",
            h2 { "Drawer" }
            h3 { "Basic" }
            Button { id: "drawer-preview-trigger", label: "Open drawer", onclick: move |_| {
                should_focus_name.set(false);
                open.set(true);
            } }
            Button { id: "drawer-preview-edit-trigger", label: "Edit workspace name", onclick: move |_| {
                should_focus_name.set(true);
                open.set(true);
            } }
            Drawer { is_open: open(), on_open_change: move |next| open.set(next), label: "Details", width: Some(360.into()),
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Details" }, on_open_change: move |next| open.set(next) } },
                    LayoutContent {
                        p { "Close with Escape, the scrim, or the close button." }
                        label {
                            "Workspace name"
                            input { id: "drawer-workspace-name", "data-autofocus": should_focus_name().then_some("true") }
                        }
                    }
                }
            }
        }
        DrawerScrimExample {}
        DrawerFormExample {}
        DrawerStartExample {}
        DrawerWidthsExample {}
    }
}

#[component]
fn DrawerScrimExample() -> Element {
    let mut open_modal = use_signal(|| false);
    let mut open_panel = use_signal(|| false);
    let mut open_required = use_signal(|| false);
    let mut page_actions = use_signal(|| 0);
    rsx! {
        section { id: "drawer-scrim-example",
            h3 { "Modal or non-modal (hasScrim)" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                Button { label: "Open modal drawer", onclick: move |_| open_modal.set(true) }
                Button { label: "Open non-modal drawer", onclick: move |_| open_panel.set(true) }
                Button { label: "Use page action", onclick: move |_| page_actions += 1 }
            }
            p { "Page actions: {page_actions}" }
            Drawer { is_open: open_modal(), on_open_change: move |next| open_modal.set(next), label: "Edit details",
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Edit details" }, on_open_change: move |next| open_modal.set(next) } },
                    LayoutContent {
                        p { "The scrim blocks the page behind this modal drawer." }
                        Button { label: "Open required drawer", onclick: move |_| open_required.set(true) }
                    }
                }
            }
            Drawer { is_open: open_required(), on_open_change: move |next| open_required.set(next), label: "Confirm details", purpose: DialogPurpose::Required,
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Confirm details" }, on_open_change: move |next| open_required.set(next) } },
                    LayoutContent { "This is a sibling drawer. Escape and the scrim do not dismiss it; use Close to go back." }
                }
            }
            Drawer { is_open: open_panel(), on_open_change: move |next| open_panel.set(next), label: "Inspector", has_scrim: false,
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Inspector" }, on_open_change: move |next| open_panel.set(next) } },
                    LayoutContent { "The page behind this non-modal drawer stays interactive." }
                }
            }
        }
    }
}

#[component]
fn DrawerFormExample() -> Element {
    let mut open = use_signal(|| false);
    let mut saved = use_signal(|| ("web-prod-04".to_owned(), "Platform team".to_owned()));
    let mut name = use_signal(String::new);
    let mut owner = use_signal(String::new);
    let (saved_name, saved_owner) = saved();
    rsx! {
        section { id: "drawer-form-example",
            h3 { "Edit form with footer actions" }
            Button { label: "Edit host", onclick: move |_| {
                let (host, team) = saved();
                name.set(host);
                owner.set(team);
                open.set(true);
            } }
            p { "{saved_name} — {saved_owner}" }
            Drawer { is_open: open(), on_open_change: move |next| open.set(next), label: "Edit host", purpose: DialogPurpose::Form,
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Edit host" }, on_open_change: move |next| open.set(next) } },
                    footer: rsx! {
                        LayoutFooter { has_divider: true,
                            HStack { gap: SpacingStep::Two, h_align: StackMainAlignment::End,
                                Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| open.set(false) }
                                Button { label: "Save", variant: ButtonVariant::Primary, onclick: move |_| {
                                    saved.set((name(), owner()));
                                    open.set(false);
                                } }
                            }
                        }
                    },
                    LayoutContent {
                        VStack { gap: SpacingStep::Four,
                            TextInput { label: "Name", value: name(), on_change: move |value| name.set(value) }
                            TextInput { label: "Owner", value: owner(), on_change: move |value| owner.set(value) }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DrawerStartExample() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        section {
            h3 { "Slide in from the start edge" }
            Button { label: "Open start drawer", onclick: move |_| open.set(true) }
            Drawer { is_open: open(), on_open_change: move |next| open.set(next), label: "Navigation", side: DrawerSide::Start,
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Navigation" }, on_open_change: move |next| open.set(next) } },
                    LayoutContent {
                        p { "The start edge follows the page’s writing direction." }
                        nav { "aria-label": "Drawer examples",
                            ul {
                                li { a { href: "#drawer-examples", onclick: move |_| open.set(false), "Basic" } }
                                li { a { href: "#drawer-width-example", onclick: move |_| open.set(false), "Width budget" } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DrawerWidthsExample() -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(|| 0);
    let mut is_full_width = use_signal(|| false);
    let widths = ["320px", "32rem", "50%"];
    let width = match selected() {
        0 => SizeValue::from(320),
        index => SizeValue::from(widths[index]),
    };
    let width_label = widths[selected()];
    rsx! {
        section { id: "drawer-width-example",
            h3 { "Width budget: pixels or any CSS length" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                for (index, label) in widths.into_iter().enumerate() {
                    Button { key: "{label}", label, onclick: move |_| {
                        selected.set(index);
                        is_full_width.set(false);
                        open.set(true);
                    } }
                }
                Button { label: "Full-width on mobile (experimental)", onclick: move |_| {
                    selected.set(0);
                    is_full_width.set(true);
                    open.set(true);
                } }
            }
            Drawer { is_open: open(), on_open_change: move |next| open.set(next), label: "Width budget", width: Some(width),
                experimental: Some(DrawerExperimental { is_full_width_on_mobile: is_full_width() }),
                Layout {
                    header: rsx! { DrawerHeader { title: rsx! { "Width budget" }, on_open_change: move |next| open.set(next) } },
                    LayoutContent {
                        if is_full_width() {
                            "Width: {width_label}. On mobile, the experimental option fills the viewport instead."
                        } else {
                            "Width: {width_label}. The budget also caps the drawer on mobile."
                        }
                    }
                }
            }
        }
    }
}
