//! Offline Toolbar arrangements derived from the pinned catalog templates.
use astryx_dioxus::{
    Badge, Button, ButtonVariant, Card, CheckboxIndicatorState, CheckboxInput, ElementSize,
    Heading, HeadingLevel, STYLES, Section, SectionDivider, SectionVariant, Tab, TabList, Table,
    TableBody, TableCell, TableHeader, TableHeaderCell, TableRow, Toast, ToastOptions,
    ToastViewport, Toolbar, use_toast,
};
use dioxus::prelude::*;

use self::table_filter::TableFilter;

#[path = "toolbar_patterns/table_filter.rs"]
mod table_filter;

/// Launch the standalone Toolbar recipes.
pub fn main() {
    dioxus::launch(ToolbarPatterns);
}

/// Catalog recipes shared with the showcase so coordinator suites exercise the same UI.
#[component]
pub fn ToolbarPatterns() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        main { style: "display:grid;gap:var(--spacing-4);max-inline-size:500px;margin:auto",
            h1 { "Toolbar arrangements" }
            h2 { "Toolbar — Tab Navigation" }
            TabNavigation {}
            h2 { "Toolbar — Card Header" }
            HeaderActions { title: "Card title", label: "User list actions", size: ElementSize::Small, is_card_header: true }
            h2 { "Toolbar — Sizes" }
            for (size, label) in [(ElementSize::Small, "Small"), (ElementSize::Medium, "Medium"), (ElementSize::Large, "Large")] {
                HeaderActions { key: "{label}", title: label, label: format!("{label} toolbar"), size }
            }
            h2 { "Toolbar — Bulk Actions" }
            BulkActions {}
        }
        section { style: "display:grid;gap:var(--spacing-4);max-inline-size:600px;margin:var(--spacing-4) auto",
            h2 { "Toolbar — Three Slot" }
            ToastViewport { ThreeSlot {} }
            h2 { "Toolbar — Table Filter" }
            TableFilter {}
        }
    }
}

#[component]
fn ThreeSlot() -> Element {
    let show_toast = use_toast();
    let show_discard = show_toast.clone();
    rsx! {
        document::Style { ".toolbar-demo-back:dir(rtl) svg {{ transform: scaleX(-1); }}" }
        Card {
            Toolbar { label: "Document toolbar", dividers: vec![SectionDivider::Bottom],
                start_content: rsx! {
                    Button { class: "toolbar-demo-back", label: "Back", variant: ButtonVariant::Ghost,
                        is_icon_only: true, icon: glyph("M19 12H5m7-7-7 7 7 7"),
                    }
                },
                center_content: rsx! { Heading { level: HeadingLevel::Four, "Title" } },
                end_content: rsx! {
                    Button { label: "Discard", variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            if let Some(show) = &show_discard {
                                show(ToastOptions::new(rsx! { "Demo: your changes would be discarded here" }));
                            }
                        },
                    }
                    Button { label: "Save", variant: ButtonVariant::Primary,
                        onclick: move |_| {
                            if let Some(show) = &show_toast {
                                show(ToastOptions::new(rsx! { "Demo: your changes would be saved here" }));
                            }
                        },
                    }
                },
            }
            Section {}
        }
    }
}

#[component]
fn TabNavigation() -> Element {
    let mut tab = use_signal(|| "Overview".to_owned());
    let mut notice = use_signal(|| None::<&'static str>);
    rsx! {
        Card {
            Toolbar { label: "Section navigation", variant: SectionVariant::TRANSPARENT,
                dividers: vec![SectionDivider::Bottom],
                start_content: rsx! {
                    TabList { label: "Section views", value: tab(), on_change: move |value| tab.set(value),
                        Tab { value: "Overview", label: "Overview" }
                        Tab { value: "Analytics", label: "Analytics" }
                        Tab { value: "Settings", label: "Settings" }
                    }
                },
                end_content: rsx! {
                    Button { label: "New item", variant: ButtonVariant::Primary, is_icon_only: true,
                        icon: glyph("M12 5v14M5 12h14"),
                        onclick: move |_| notice.set(Some("Demo: a new item form would open here")),
                    }
                },
            }
            Section { variant: SectionVariant::TRANSPARENT,
                Heading { level: HeadingLevel::Four, {tab()} }
                DemoNotice { notice }
            }
        }
    }
}

#[component]
fn HeaderActions(
    title: String,
    label: String,
    size: ElementSize,
    #[props(default)] is_card_header: bool,
) -> Element {
    let mut notice = use_signal(|| None::<&'static str>);
    rsx! {
        Card {
            Toolbar { label, size, variant: SectionVariant::TRANSPARENT,
                dividers: if is_card_header { vec![SectionDivider::Bottom] } else { vec![] },
                start_content: rsx! { Heading { level: HeadingLevel::Four, "{title}" } },
                end_content: rsx! {
                    Button { label: "Filter", variant: ButtonVariant::Ghost, is_icon_only: true,
                        icon: glyph("M3 4h18l-7 8v6l-4 2v-8z"),
                        onclick: move |_| notice.set(Some("Demo: filters would open here")),
                    }
                    Button { label: if is_card_header { "Add user" } else { "Add" },
                        is_icon_only: is_card_header, icon: glyph("M12 5v14M5 12h14"),
                        onclick: move |_| notice.set(Some("Demo: an add form would open here")),
                    }
                },
            }
            if is_card_header || notice().is_some() {
                Section { variant: SectionVariant::TRANSPARENT, DemoNotice { notice } }
            }
        }
    }
}

#[component]
fn DemoNotice(mut notice: Signal<Option<&'static str>>) -> Element {
    rsx! {
        if let Some(message) = notice() {
            Toast { body: rsx! { "{message}" }, on_dismiss: move |_| notice.set(None) }
        }
    }
}

fn glyph(path: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", width: "1em", height: "1em", fill: "none",
            stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
            stroke_linejoin: "round", "aria-hidden": "true", path { d: path }
        }
    }
}

const PEOPLE: [(&str, &str, &str); 5] = [
    ("Alex Johnson", "Active", "Admin"),
    ("Sam Rivera", "Active", "Editor"),
    ("Jordan Lee", "Invited", "Viewer"),
    ("Taylor Kim", "Active", "Editor"),
    ("Casey Park", "Active", "Viewer"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowState {
    Current,
    Archived,
    Deleted,
}

#[component]
fn BulkActions() -> Element {
    let mut selected = use_signal(|| [true, false, true, false, true]);
    let mut states = use_signal(|| [RowState::Current; PEOPLE.len()]);
    let count = selected
        .read()
        .iter()
        .filter(|&&is_selected| is_selected)
        .count();
    let apply = use_callback(move |state| {
        for (row, is_selected) in states.write().iter_mut().zip(selected()) {
            if is_selected {
                *row = state;
            }
        }
        selected.set([false; PEOPLE.len()]);
    });
    rsx! {
        Section { variant: SectionVariant::TRANSPARENT,
            if count > 0 {
                Toolbar { label: "Bulk actions", size: ElementSize::Small, variant: SectionVariant::MUTED,
                    dividers: vec![SectionDivider::Bottom],
                    start_content: rsx! {
                        Badge { label: format!("{count} selected") }
                        Button { label: "Delete", variant: ButtonVariant::Ghost, is_icon_only: true,
                            icon: glyph("M4 6h16M9 6V3h6v3M6 6l1 14h10l1-14M10 10v6m4-6v6"),
                            onclick: move |_| apply.call(RowState::Deleted),
                        }
                        Button { label: "Archive", variant: ButtonVariant::Ghost, is_icon_only: true,
                            icon: glyph("M3 4h18v5H3zM5 9v11h14V9m-9 4h4"),
                            onclick: move |_| apply.call(RowState::Archived),
                        }
                    },
                    end_content: rsx! {
                        Button { label: "Deselect all", variant: ButtonVariant::Ghost,
                            onclick: move |_| selected.set([false; PEOPLE.len()]),
                        }
                    },
                }
            }
            Table { label: "Users",
                TableHeader {
                    TableRow {
                        for label in ["Selection", "Name", "Status", "Role"] {
                            TableHeaderCell { key: "{label}", "{label}" }
                        }
                    }
                }
                TableBody {
                    for (index, (name, status, role)) in PEOPLE.into_iter().enumerate() {
                        if states.read()[index] != RowState::Deleted {
                            TableRow { key: "{name}",
                                TableCell {
                                    CheckboxInput { label: format!("Select {name}"), is_label_hidden: true,
                                        value: if selected.read()[index] { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                                        on_change: move |checked| selected.write()[index] = checked,
                                    }
                                }
                                TableCell { "{name}" }
                                TableCell { if states.read()[index] == RowState::Archived { "Archived" } else { "{status}" } }
                                TableCell { "{role}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
