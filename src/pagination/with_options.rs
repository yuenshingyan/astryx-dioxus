use std::future::Future;
use std::pin::Pin;

use dioxus::core::current_scope_id;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use super::component::{entry_key, page_range, page_summary};
use super::dot_focus::{DotNavigation, focus_dot};
use crate::hooks::use_announce::use_announce;
use crate::i18n::use_message;
use crate::utils::safe_url::is_safe_url;
use crate::{
    Button, ButtonSize, ButtonVariant, ElementSize, Icon, IconSize, LinkComponentType, Selector,
    SelectorChoice, SizeProvider, Spinner, SpinnerSize,
};

/// What appears between the previous and next controls in [`PaginationWithOptions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaginationDisplay {
    /// Numbered pages with ellipses for omitted ranges.
    #[default]
    Pages,
    /// Current item range, when the item total is known.
    Count,
    /// Current page and page total, when known.
    Compact,
    /// One selectable dot per known page; intended for small totals.
    Dots,
    /// Editable page number; disabled for unknown totals.
    Input,
    /// Previous and next controls only.
    None,
}

/// Control density for [`PaginationWithOptions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaginationSize {
    /// Small (`sm`).
    Small,
    /// Medium (`md`).
    #[default]
    Medium,
}

impl PaginationSize {
    fn as_str(self) -> &'static str {
        self.button_size().as_str()
    }

    fn button_size(self) -> ButtonSize {
        match self {
            Self::Small => ButtonSize::Small,
            Self::Medium => ButtonSize::Medium,
        }
    }

    fn element_size(self) -> ElementSize {
        match self {
            Self::Small => ElementSize::Small,
            Self::Medium => ElementSize::Medium,
        }
    }

    fn icon_size(self) -> IconSize {
        match self {
            Self::Small => IconSize::Small,
            Self::Medium => IconSize::Medium,
        }
    }
}

/// Page transition work run after the synchronous change callback.
pub type PaginationChangeAction = Callback<u32, Pin<Box<dyn Future<Output = ()>>>>;

/// Produces a page destination and receives the normalized size if explicitly configured.
pub type PaginationPageHref = Callback<(u32, Option<u32>), String>;

/// Controlled pagination with known totals or cursor navigation. Place it below
/// the content it controls. The caller owns the page, page size and content.
///
/// When supplying `get_page_href`, use `on_change` for state or analytics, not
/// routing: the activated link (or link renderer) already navigates. Route a
/// new page size from `on_page_size_change`, not the following `on_change(1)`.
/// If `on_change` routes dot or input changes, leave `get_page_href` unset;
/// otherwise the arrows would navigate twice.
#[component]
pub fn PaginationWithOptions(
    /// Current page, starting at one.
    page: u32,
    /// Called for accepted local page changes and page-size resets.
    on_change: EventHandler<u32>,
    /// Item count, which takes precedence over `total_pages`.
    #[props(default)]
    total_items: Option<u32>,
    /// Known page count, when not derived from an item count.
    #[props(default)]
    total_pages: Option<u32>,
    /// Availability of a next page when neither total is known.
    #[props(default)]
    has_more: bool,
    /// Defaults to 10. Finite values round down and are bounded to at least one.
    #[props(default)]
    page_size: Option<f64>,
    /// A nonempty list shows an items-per-page selector.
    #[props(default)]
    page_size_options: Vec<u32>,
    /// Called before resetting to page one after a choice in the selector.
    #[props(default)]
    on_page_size_change: Option<EventHandler<u32>>,
    #[props(default)] variant: PaginationDisplay,
    #[props(default)] size: PaginationSize,
    #[props(default)] is_disabled: bool,
    /// Leading noun in the editable display; defaults to localized “Page”.
    #[props(default)]
    page_label: Option<String>,
    /// Shown by default for Input, opt-in for Compact, and omitted without a known total.
    #[props(default)]
    has_first_last: Option<bool>,
    /// Previous/next stride. Invalid, fractional, and sub-one values use one.
    #[props(default = 1.0)]
    step: f64,
    /// Number of neighbors on either side of the current numbered page.
    #[props(default = 1)]
    sibling_count: u32,
    #[props(default)] get_page_href: Option<PaginationPageHref>,
    /// Per-instance link renderer override, otherwise inherited from LinkProvider.
    #[props(default)]
    render_link: Option<LinkComponentType>,
    #[props(default)] change_action: Option<PaginationChangeAction>,
    /// Accessible name of the navigation landmark, defaulting to “Pagination”.
    #[props(default)]
    label: Option<String>,
    #[props(default)] class: String,
) -> Element {
    let id = format!("astryx-pagination-{}", current_scope_id().0);
    let announce = use_announce(&id);
    let label = label.unwrap_or_else(|| use_message("@astryx.pagination.label", "Pagination"));
    let page_of_total = use_message(
        "@astryx.pagination.pageOfTotal",
        "Page {current} of {total}",
    );
    let page_announce = use_message("@astryx.pagination.pageAnnounce", "Page {current}");
    let size_value = match page_size.filter(|size| size.is_finite()) {
        Some(size) => size.floor().max(1.0) as u32,
        None => 10,
    };
    let total = total_items
        .map(|items| items.div_ceil(size_value))
        .or(total_pages);
    let current = page.clamp(1, total.unwrap_or(u32::MAX).max(1));
    let can_advance = total.map_or(has_more, |total| current < total) && current < u32::MAX;
    let stride = if step.is_finite() && step >= 1.0 && step.fract() == 0.0 {
        step
    } else {
        1.0
    };
    let previous = if stride > 1.0 {
        use_message("@astryx.pagination.previousBy", "Go back {step} pages")
            .replace("{step}", &stride.to_string())
    } else {
        use_message("@astryx.pagination.previous", "Previous page")
    };
    let next = if stride > 1.0 {
        use_message("@astryx.pagination.nextBy", "Go forward {step} pages")
            .replace("{step}", &stride.to_string())
    } else {
        use_message("@astryx.pagination.next", "Next page")
    };
    let has_first_last = match variant {
        PaginationDisplay::Input => has_first_last.unwrap_or(true),
        PaginationDisplay::Compact => has_first_last.unwrap_or(false),
        _ => false,
    };
    let mut pending = use_signal(|| 0usize);
    let commit = use_callback({
        let page_of_total = page_of_total.clone();
        let page_announce = page_announce.clone();
        move |(target, announcement_total): (u32, Option<u32>)| {
            on_change.call(target);
            let message = announcement_total.map_or_else(
                || page_announce.replace("{current}", &target.to_string()),
                |total| page_summary(&page_of_total, target, total),
            );
            announce.call(message);
            if let Some(action) = change_action {
                pending += 1;
                spawn(async move {
                    action.call(target).await;
                    pending -= 1;
                });
            }
        }
    });
    let activate_page = use_callback(move |target: u32| commit.call((target, total)));
    let change_page = use_callback(move |target: u32| {
        if !is_disabled && target != current && (1..=total.unwrap_or(u32::MAX)).contains(&target) {
            activate_page.call(target);
        }
    });

    if total == Some(0) {
        return VNode::empty();
    }
    let is_pending = pending() != 0;
    let href_size = (page_size.is_some() || !page_size_options.is_empty()).then_some(size_value);
    let control = |target, is_unavailable: bool, name, glyph, number| {
        let href = get_page_href
            .filter(|_| !is_unavailable)
            .map(|resolver| resolver.call((target, href_size)));
        let is_rejected = href.as_deref().is_some_and(|href| !is_safe_url(href));
        let change_page = if href.is_some() {
            activate_page
        } else {
            change_page
        };
        rsx! { PageControl { target, disabled: is_unavailable || is_rejected, name, glyph, number, current, size, href, render_link, change_page } }
    };
    let indicator = match variant {
        PaginationDisplay::Pages => {
            let go_to = use_message("@astryx.pagination.goToPage", "Go to page {page}");
            rsx! {
                for (index, entry) in total.map_or_else(Vec::new, |total| page_range(current, total, sibling_count)).into_iter().enumerate() {
                    Fragment { key: "{entry_key(entry, index)}",
                        if let Some(number) = entry {
                            {control(number, is_disabled, go_to.replace("{page}", &number.to_string()), None, Some(number))}
                        } else {
                            span { class: "astryx-pagination__ellipsis", "aria-hidden": "true", "…" }
                        }
                    }
                }
            }
        }
        PaginationDisplay::Compact => total.map_or_else(VNode::empty, |total| rsx! {
            span { class: "astryx-pagination__readout", {page_summary(&page_of_total, current, total)} }
        }),
        PaginationDisplay::Count => total_items.map_or_else(VNode::empty, |items| {
            let from = (u64::from(current) - 1) * u64::from(size_value) + 1;
            let to = (u64::from(current) * u64::from(size_value)).min(u64::from(items));
            let count = use_message("@astryx.pagination.count", "{from}–{to} of {total}")
                .replace("{from}", &from.to_string())
                .replace("{to}", &to.to_string())
                .replace("{total}", &items.to_string());
            rsx! { span { class: "astryx-pagination__readout", "{count}" } }
        }),
        PaginationDisplay::Dots => total.map_or_else(VNode::empty, |total| rsx! {
            PageDots { total, current, is_disabled, change_page }
        }),
        PaginationDisplay::Input => rsx! {
            PageInput { total, current, is_disabled, page_label, change_page }
        },
        PaginationDisplay::None => VNode::empty(),
    };
    let first = use_message("@astryx.pagination.first", "First page");
    let last = use_message("@astryx.pagination.last", "Last page");
    rsx! {
        nav { id, class: "astryx-pagination astryx-pagination--options {class}", "aria-label": label,
            "data-size": size.as_str(), "aria-busy": is_pending.then_some("true"),
            if !page_size_options.is_empty() {
                PageSizeSelector { size, page_size: size_value, options: page_size_options, is_disabled,
                    on_change: move |new_size: u32| {
                        if is_disabled || new_size == size_value { return; }
                        if let Some(handler) = on_page_size_change { handler.call(new_size); }
                        // The reset belongs to the new range, not the range at the time of the click.
                        let new_total = total_items.map(|items| items.div_ceil(new_size)).or(total_pages);
                        commit.call((1, new_total));
                    },
                }
            }
            div { class: "astryx-pagination__controls",
                if has_first_last && total.is_some() {
                    {control(1, is_disabled || current == 1, first, Some(Arrow::First), None)}
                }
                {control(current.saturating_sub(stride as u32).max(1), is_disabled || current == 1, previous, Some(Arrow::Previous), None)}
                {indicator}
                {control(current.saturating_add(stride as u32).min(total.unwrap_or(u32::MAX)), is_disabled || !can_advance, next, Some(Arrow::Next), None)}
                if has_first_last && let Some(total) = total {
                    {control(total, is_disabled || !can_advance, last, Some(Arrow::Last), None)}
                }
                if is_pending {
                    Spinner { size: SpinnerSize::Small, is_decorative: true }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Arrow {
    First,
    Previous,
    Next,
    Last,
}

impl Arrow {
    fn path(self) -> &'static str {
        match self {
            Self::First => "m11 6-6 6 6 6m7-12-6 6 6 6",
            Self::Previous => "m15 6-6 6 6 6",
            Self::Next => "m9 6 6 6-6 6",
            Self::Last => "m6 6 6 6-6 6m7-12 6 6-6 6",
        }
    }
}

#[component]
fn PageControl(
    target: u32,
    disabled: bool,
    name: String,
    glyph: Option<Arrow>,
    number: Option<u32>,
    current: u32,
    size: PaginationSize,
    href: Option<String>,
    render_link: Option<LinkComponentType>,
    change_page: EventHandler<u32>,
) -> Element {
    let is_link = href.is_some();
    let icon = glyph.map(|glyph| rsx! {
        Icon { size: size.icon_size(), class: "astryx-pagination__arrow",
            icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: glyph.path() }
                }
            },
        }
    });
    let children = number.map(|number| rsx! { "{number}" });
    let tooltip = (!disabled && glyph.is_some()).then(|| name.clone());
    rsx! {
        Button {
            label: name, variant: ButtonVariant::Ghost, size: size.button_size(), is_disabled: disabled,
            is_icon_only: glyph.is_some(), icon, tooltip, href, render_link,
            "aria-current": (number == Some(current)).then_some("page"),
            onclick: move |event: MouseEvent| {
                if is_link && (!event.default_action_enabled() || !event.modifiers().is_empty()
                    || event.trigger_button().is_some_and(|button| button != MouseButton::Primary)) {
                    return;
                }
                // Leave the browser (or custom renderer) in charge of navigation.
                change_page.call(target);
            },
            children,
        }
    }
}

#[component]
fn PageDots(
    total: u32,
    current: u32,
    is_disabled: bool,
    change_page: EventHandler<u32>,
) -> Element {
    let id = format!("astryx-page-dots-{}", current_scope_id().0);
    let label = use_message("@astryx.pagination.pageIndicators", "Page indicators");
    let page_label = use_message("@astryx.pagination.pageAnnounce", "Page {current}");
    rsx! {
        div { id: id.clone(), class: "astryx-pagination__dots", role: "radiogroup", "aria-label": label,
            for page in 1..=total {
                button { key: "{page}", id: "{id}-{page}", class: "astryx-pagination__dot", r#type: "button", role: "radio",
                    tabindex: if page == current { 0 } else { -1 },
                    "aria-checked": (page == current).to_string(), "aria-disabled": is_disabled.then_some("true"),
                    "aria-label": page_label.replace("{current}", &page.to_string()),
                    onclick: move |_| change_page.call(page),
                    onkeydown: {
                        let id = id.clone();
                        move |event: KeyboardEvent| {
                            if !event.modifiers().is_empty() || event.is_composing() { return; }
                            let navigation = match event.key() {
                                Key::Home => DotNavigation::First,
                                Key::End => DotNavigation::Last,
                                Key::ArrowLeft => DotNavigation::Left,
                                Key::ArrowRight => DotNavigation::Right,
                                Key::ArrowUp => DotNavigation::Previous,
                                Key::ArrowDown => DotNavigation::Next,
                                _ => return,
                            };
                            event.prevent_default();
                            if is_disabled { return; }
                            let id = id.clone();
                            spawn(async move {
                                if let Some(target) = focus_dot(&id, page, total, navigation) {
                                    change_page.call(target);
                                }
                            });
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn PageInput(
    total: Option<u32>,
    current: u32,
    is_disabled: bool,
    page_label: Option<String>,
    change_page: EventHandler<u32>,
) -> Element {
    let id = format!("astryx-page-box-{}", current_scope_id().0);
    let accessible_label = page_label
        .is_none()
        .then(|| use_message("@astryx.pagination.goToPageInput", "Go to page"));
    let noun = page_label.unwrap_or_else(|| use_message("@astryx.pagination.pageLabel", "Page"));
    let suffix = use_message("@astryx.pagination.ofTotalPages", "/ {total}");
    let mut draft = use_signal(|| None::<(u32, String)>);
    let disabled = is_disabled || total.is_none();
    let value = draft
        .read()
        .as_ref()
        .filter(|(page, _)| *page == current)
        .map_or_else(|| current.to_string(), |(_, text)| text.clone());
    let commit = use_callback(move |()| {
        let entry = draft.write().take();
        if !disabled
            && let Some((page, text)) = entry
            && page == current
            && let Some(total) = total
            && let Ok(value) = text.trim().parse::<f64>()
            && value.is_finite()
            && value.fract() == 0.0
        {
            change_page.call(value.clamp(1.0, f64::from(total)) as u32);
        }
    });
    rsx! {
        span { class: "astryx-pagination__input-group",
            label { class: "astryx-pagination__input-label", r#for: id.clone(), "{noun}" }
            input { class: "astryx-pagination__input", id: "{id}", r#type: "text", inputmode: "numeric", value, disabled,
                "aria-label": accessible_label,
                "aria-describedby": total.map(|_| format!("{id}-total")),
                oninput: move |event| draft.set(Some((current, event.value()))),
                onblur: move |_| commit.call(()),
                onkeydown: move |event: KeyboardEvent| {
                    if event.is_composing() { return; }
                    match event.key() {
                        Key::Enter => { event.prevent_default(); commit.call(()); }
                        Key::Escape => draft.set(None),
                        _ => {}
                    }
                },
            }
            if let Some(total) = total {
                span { class: "astryx-pagination__input-total", id: "{id}-total", {suffix.replace("{total}", &total.to_string())} }
            }
        }
    }
}

#[component]
fn PageSizeSelector(
    size: PaginationSize,
    page_size: u32,
    options: Vec<u32>,
    is_disabled: bool,
    on_change: EventHandler<u32>,
) -> Element {
    let label = use_message("@astryx.pagination.itemsPerPage", "Items per page");
    let value = page_size.to_string();
    let options = options
        .into_iter()
        .map(|option| {
            let text = option.max(1).to_string();
            SelectorChoice {
                value: text.clone(),
                label: text,
                is_disabled: false,
            }
        })
        .collect();
    rsx! {
        div { class: "astryx-pagination__page-size",
            SizeProvider { size: size.element_size(),
                Selector { label, is_label_hidden: true, value: value.clone(), placeholder: value, options, is_disabled,
                    on_change: move |text: String| {
                        if let Ok(value) = text.parse() { on_change.call(value); }
                    },
                }
            }
        }
    }
}
