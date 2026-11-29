use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::i18n::use_message;
use crate::{Button, ButtonVariant};

/// Presentation of the page position between the navigation controls.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PaginationVariant {
    /// Numbered page buttons with ellipses for omitted ranges.
    #[default]
    Pages,
    /// A textual current-page and total-page summary.
    Compact,
}

/// Controlled navigation for a finite set of one-based pages.
#[component]
pub fn Pagination(
    page: u32,
    total_pages: u32,
    on_change: EventHandler<u32>,
    #[props(default)] variant: PaginationVariant,
    #[props(default)] is_disabled: bool,
    #[props(default = "Pagination".to_owned())] label: String,
) -> Element {
    let current = page.clamp(1, total_pages.max(1));
    let page_of_total = use_message(
        "@astryx.pagination.pageOfTotal",
        "Page {current} of {total}",
    );
    let id = format!("astryx-pagination-{}", current_scope_id().0);
    let change_page = use_callback({
        let id = id.clone();
        let page_of_total = page_of_total.clone();
        move |target: u32| {
            if is_disabled || target == current || !(1..=total_pages).contains(&target) {
                return;
            }
            on_change.call(target);
            announce_page(&id, &page_summary(&page_of_total, target, total_pages));
        }
    });
    if total_pages == 0 {
        return VNode::empty();
    }
    let previous = use_message("@astryx.pagination.previous", "Previous page");
    let next = use_message("@astryx.pagination.next", "Next page");
    rsx! {
        nav { id, class: "astryx-pagination", "aria-label": label,
            Button { label: previous, variant: ButtonVariant::Ghost,
                is_disabled: is_disabled || current == 1,
                onclick: move |_| change_page.call(current.saturating_sub(1)),
            }
            match variant {
                PaginationVariant::Compact => rsx! {
                    span { class: "astryx-pagination__summary", {page_summary(&page_of_total, current, total_pages)} }
                },
                PaginationVariant::Pages => rsx! {
                    for (index, entry) in page_range(current, total_pages, 1).into_iter().enumerate() {
                        PageEntry { key: "{entry_key(entry, index)}", entry, current, is_disabled, change_page }
                    }
                },
            }
            Button { label: next, variant: ButtonVariant::Ghost,
                is_disabled: is_disabled || current == total_pages,
                onclick: move |_| change_page.call(current.saturating_add(1)),
            }
        }
    }
}

pub(super) fn page_summary(template: &str, current: u32, total: u32) -> String {
    template
        .replace("{current}", &current.to_string())
        .replace("{total}", &total.to_string())
}

pub(super) fn announce_page(id: &str, message: &str) {
    let eval = document::eval(&format!(
        "{ANNOUNCE_CONTROLLER}\n{}",
        include_str!("announce_page.js"),
    ));
    let _ = eval.send((id, message));
}

#[component]
fn PageEntry(
    entry: Option<u32>,
    current: u32,
    is_disabled: bool,
    change_page: EventHandler<u32>,
) -> Element {
    if let Some(number) = entry {
        rsx! {
            Button { label: "Go to page {number}", variant: ButtonVariant::Ghost,
                is_disabled, "aria-current": (number == current).then_some("page"),
                "aria-label": "Go to page {number}",
                onclick: move |_| change_page.call(number),
                children: rsx! { "{number}" },
            }
        }
    } else {
        rsx! { span { class: "astryx-pagination__ellipsis", "aria-hidden": "true", "…" } }
    }
}

pub(super) fn entry_key(entry: Option<u32>, index: usize) -> String {
    entry.map_or_else(|| format!("gap-{index}"), |number| format!("page-{number}"))
}

pub(super) fn page_range(current: u32, total: u32, siblings: u32) -> Vec<Option<u32>> {
    let edge_pages = 3u32.saturating_add(siblings.saturating_mul(2));
    let slots = edge_pages.saturating_add(2);

    if total <= slots {
        return (1..=total).map(Some).collect();
    }

    // Fill the window from an endpoint when the adjacent gap would hide at most one page.
    if current <= 2 + siblings {
        return (1..=edge_pages)
            .map(Some)
            .chain([None, Some(total)])
            .collect();
    }
    if current >= total - 1 - siblings {
        return [Some(1), None]
            .into_iter()
            .chain((total - edge_pages + 1..=total).map(Some))
            .collect();
    }
    [Some(1), None]
        .into_iter()
        .chain((current - siblings..=current + siblings).map(Some))
        .chain([None, Some(total)])
        .collect()
}
