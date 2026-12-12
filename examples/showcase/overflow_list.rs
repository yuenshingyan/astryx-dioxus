use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Center, DropdownMenu,
    DropdownMenuItemData, DropdownMenuOption, OverflowCollapseFrom, OverflowItem, OverflowList,
    OverflowListProps, OverflowListWithNotifications, SizeValue, SpacingStep,
};

const ACTIONS: [&str; 6] = ["Save", "Edit", "Duplicate", "Share", "Archive", "Delete"];

#[component]
pub(super) fn OverflowListExamples() -> Element {
    rsx! {
        section { id: "overflow-list-examples",
            h2 { "Overflow List" }
            OverflowListShowcase {}
            OverflowListStandingMenu {}
            OverflowListCappedToolbar {}
            OverflowListCollapseFromStartList {}
            OverflowListOverflowBadges {}
            OverflowListOverflowDropdownActions {}
        }
    }
}

#[component]
fn OverflowListShowcase() -> Element {
    let mut is_reordered = use_signal(|| false);
    let mut is_prefix_reordered = use_signal(|| false);
    let mut uses_alternate_callback = use_signal(|| false);
    let mut reported = use_signal(Vec::<String>::new);
    let mut reports = use_signal(|| 0);
    let mut last_handler = use_signal(|| "none");
    let mut labels = ["Edit", "Duplicate", "Share", "Archive", "Delete"];
    if is_reordered() {
        labels.swap(3, 4);
    }
    if is_prefix_reordered() {
        labels.swap(0, 1);
    }
    let items = action_buttons(&labels, false);
    let list = OverflowListProps {
        items,
        gap: SpacingStep::Two,
        min_visible_items: 0,
        max_visible_items: None,
        collapse_from: OverflowCollapseFrom::End,
        overflow_renderer: Some(Callback::new(more_button)),
    };
    let record = use_callback(move |(items, handler): (Vec<OverflowItem>, &'static str)| {
        reported.set(
            items
                .iter()
                .map(|item| format!("{}: {}", item.index, labels[item.index]))
                .collect(),
        );
        last_handler.set(handler);
        reports += 1;
    });
    let original = use_callback(move |items| record.call((items, "original")));
    let alternate = use_callback(move |items| record.call((items, "alternate")));
    let on_overflow_change = if uses_alternate_callback() {
        alternate
    } else {
        original
    };
    let hidden = if reported.read().is_empty() {
        "none".to_owned()
    } else {
        reported.read().join(", ")
    };
    rsx! {
        section { id: "overflow-list-showcase",
            h3 { "OverflowList" }
            div { id: "overflow-list-frame", style: "width:400px;max-width:100%;resize:horizontal;overflow:hidden;border:1px dashed var(--color-border);padding:var(--spacing-2);box-sizing:border-box",
                OverflowListWithNotifications { list, on_overflow_change }
            }
            Button {
                id: "overflow-list-swap-tail", label: "Swap last two actions",
                onclick: move |_| is_reordered.toggle(),
            }
            Button {
                id: "overflow-list-swap-head", label: "Swap first two actions",
                onclick: move |_| is_prefix_reordered.toggle(),
            }
            Button {
                id: "overflow-list-swap-callback",
                label: if uses_alternate_callback() { "Use original callback" } else { "Use alternate callback" },
                onclick: move |_| uses_alternate_callback.toggle(),
            }
            output { id: "overflow-list-report", "data-handler": last_handler(), "Reports: {reports}. Hidden: {hidden}" }
        }
    }
}

// Exercise caller-owned menu integration without an overflow renderer/second anchor.
#[component]
fn OverflowListStandingMenu() -> Element {
    let mut has_replacement = use_signal(|| false);
    let mut unrelated = use_signal(|| 0);
    let mut hidden = use_signal(Vec::<usize>::new);
    let mut reports = use_signal(|| 0);
    let labels = [
        "Item A",
        "Item B",
        "Item C",
        if has_replacement() {
            "Item E"
        } else {
            "Item D"
        },
    ];
    let list = OverflowListProps {
        items: action_buttons(&labels, false),
        gap: SpacingStep::Two,
        min_visible_items: 0,
        max_visible_items: None,
        collapse_from: OverflowCollapseFrom::End,
        overflow_renderer: None,
    };
    let menu_items = std::iter::once(DropdownMenuOption::Item(DropdownMenuItemData::new(
        "Always available",
    )))
    .chain(
        hidden
            .read()
            .iter()
            .map(|&index| DropdownMenuOption::Item(DropdownMenuItemData::new(labels[index]))),
    )
    .collect::<Vec<_>>();
    rsx! {
        section { id: "overflow-list-standing-menu",
            h3 { "OverflowList — Existing Menu" }
            div { id: "overflow-list-standing-frame", style: "width:600px;max-width:100%",
                OverflowListWithNotifications {
                    list,
                    on_overflow_change: move |items: Vec<OverflowItem>| {
                        hidden.set(items.iter().map(|item| item.index).collect());
                        reports += 1;
                    },
                }
            }
            DropdownMenu { label: "More actions", items: menu_items }
            Button { id: "overflow-list-replace-item", label: "Replace last item", onclick: move |_| has_replacement.toggle() }
            Button { id: "overflow-list-unrelated", label: "Unrelated render {unrelated}", onclick: move |_| unrelated += 1 }
            output { id: "overflow-list-standing-report", "Reports: {reports}" }
        }
    }
}

#[component]
fn OverflowListCappedToolbar() -> Element {
    rsx! {
        section { id: "overflow-list-capped-toolbar",
            h3 { "OverflowList — Capped Toolbar" }
            Center { width: SizeValue::from(420), max_width: SizeValue::from("100%"),
                Card { id: "overflow-list-capped-frame", width: SizeValue::from("100%"), padding: SpacingStep::Two,
                    OverflowList {
                        items: action_buttons(&ACTIONS, false), max_visible_items: 3,
                        overflow_renderer: Callback::new(overflow_menu),
                    }
                }
            }
        }
    }
}

#[component]
fn OverflowListCollapseFromStartList() -> Element {
    rsx! {
        section { id: "overflow-list-collapse-from-start",
            h3 { "OverflowList — Collapse From Start" }
            Center { width: SizeValue::from(300), max_width: SizeValue::from("100%"),
                Card { id: "overflow-list-start-frame", width: SizeValue::from("100%"), padding: SpacingStep::Two,
                    OverflowList {
                        items: action_buttons(&["Step 1", "Step 2", "Step 3", "Step 4", "Step 5"], false),
                        collapse_from: OverflowCollapseFrom::Start,
                        overflow_renderer: Callback::new(more_button),
                    }
                }
            }
        }
    }
}

#[component]
fn OverflowListOverflowBadges() -> Element {
    let items = [
        ("React", BadgeVariant::INFO),
        ("TypeScript", BadgeVariant::SUCCESS),
        ("StyleX", BadgeVariant::WARNING),
        ("Storybook", BadgeVariant::NEUTRAL),
        ("Vitest", BadgeVariant::ERROR),
    ]
    .into_iter()
    .map(|(label, variant)| rsx! { Badge { key: "{label}", label, variant } })
    .collect();
    rsx! {
        section { id: "overflow-list-badge-tags",
            h3 { "OverflowList — Badge Tags" }
            Card { id: "overflow-list-badge-frame", padding: SpacingStep::Two,
                style: "resize:horizontal;overflow:hidden;min-width:80px;width:300px;max-width:100%",
                OverflowList {
                    items, gap: SpacingStep::One,
                    overflow_renderer: move |items: Vec<OverflowItem>| rsx! {
                        Badge { label: format!("+{}", items.len()), variant: BadgeVariant::NEUTRAL }
                    },
                }
            }
        }
    }
}

#[component]
fn OverflowListOverflowDropdownActions() -> Element {
    rsx! {
        section { id: "overflow-list-dropdown-actions",
            h3 { "OverflowList — Dropdown Actions" }
            Card { id: "overflow-list-dropdown-frame", padding: SpacingStep::Two,
                style: "resize:horizontal;overflow:hidden;min-width:100px;width:350px;max-width:100%",
                OverflowList { items: action_buttons(&ACTIONS, true), overflow_renderer: Callback::new(overflow_menu) }
            }
        }
    }
}

fn action_buttons(labels: &[&str], has_emphasis: bool) -> Vec<Element> {
    labels
        .iter()
        .map(|&label| {
            let variant = match (has_emphasis, label) {
                (true, "Save") => ButtonVariant::Primary,
                (true, "Delete") => ButtonVariant::Destructive,
                _ => ButtonVariant::default(),
            };
            rsx! { Button { key: "{label}", label, variant, size: ButtonSize::Small } }
        })
        .collect()
}

fn more_button(items: Vec<OverflowItem>) -> Element {
    rsx! {
        Button { label: format!("+{} more", items.len()), variant: ButtonVariant::Ghost, size: ButtonSize::Small }
    }
}

fn overflow_menu(overflow_items: Vec<OverflowItem>) -> Element {
    let items = overflow_items
        .iter()
        .map(|item| DropdownMenuOption::Item(DropdownMenuItemData::new(ACTIONS[item.index])))
        .collect::<Vec<_>>();
    rsx! {
        DropdownMenu {
            label: format!("+{}", items.len()), trigger_variant: ButtonVariant::Ghost,
            trigger_size: ButtonSize::Small, items,
        }
    }
}
