use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    InternationalizationProvider, LinkProvider, LinkRenderProps, Pagination, PaginationDisplay,
    PaginationSize, PaginationWithOptions,
};

fn render_view(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    render(&dom)
}

fn control_tag<'a>(html: &'a str, name: &str) -> &'a str {
    let label = format!("aria-label=\"{name}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&label))
        .unwrap_or_else(|| panic!("missing control {name}: {html}"))
}

fn render_pages(page: u32, total_pages: u32) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(page, total_pages)| rsx! { Pagination { page, total_pages, on_change: |_| {} } },
        (page, total_pages),
    );
    dom.rebuild_in_place();
    render(&dom)
}

fn assert_page_window(page: u32, total_pages: u32, expected: &str) {
    let html = render_pages(page, total_pages);
    let window = html
        .split('<')
        .filter_map(|part| {
            let (tag, text) = part.split_once('>')?;
            if text == "…" {
                assert!(tag.starts_with("span "), "{tag}");
                assert!(tag.contains("aria-hidden=\"true\""), "{tag}");
                assert!(!tag.contains("tabindex="), "{tag}");
                return Some(text);
            }
            if !tag.starts_with("button ") {
                return None;
            }
            let (_, label) = tag.split_once("aria-label=\"Go to page ")?;
            let (number, _) = label.split_once('"').unwrap();
            assert_eq!(
                tag.contains("aria-current=\"page\""),
                number.parse::<u32>().unwrap() == page,
                "{tag}"
            );
            Some(number)
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(window, expected, "page {page} of {total_pages}");
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
}

#[test]
fn totals_through_seven_fit_without_ellipsis() {
    assert_page_window(1, 1, "1");
    assert_page_window(4, 7, "1 2 3 4 5 6 7");
}

#[test]
fn eight_pages_switch_between_one_and_two_ellipses() {
    for (page, expected) in [
        (1, "1 2 3 4 5 … 8"),
        (3, "1 2 3 4 5 … 8"),
        (4, "1 … 3 4 5 … 8"),
        (5, "1 … 4 5 6 … 8"),
        (6, "1 … 4 5 6 7 8"),
        (8, "1 … 4 5 6 7 8"),
    ] {
        assert_page_window(page, 8, expected);
    }
}

#[test]
fn large_totals_keep_the_window_bounded_without_overflow() {
    assert_page_window(7, 12, "1 … 6 7 8 … 12");
    assert_page_window(
        u32::MAX,
        u32::MAX,
        "1 … 4294967291 4294967292 4294967293 4294967294 4294967295",
    );
}

#[test]
fn zero_pages_render_no_navigation() {
    assert!(!render_pages(1, 0).contains("<nav"));
}

#[test]
fn count_uses_items_first_and_normalizes_page_size() {
    for (page_size, expected) in [
        (None, "21–23 of 23"),
        (Some(f64::NAN), "21–23 of 23"),
        (Some(f64::INFINITY), "21–23 of 23"),
        (Some(-2.0), "23–23 of 23"),
        (Some(0.0), "23–23 of 23"),
        (Some(7.9), "22–23 of 23"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |page_size: Option<f64>| {
                rsx! {
                    PaginationWithOptions { page: 99, total_items: 23, total_pages: 1,
                        page_size, variant: PaginationDisplay::Count, on_change: |_| {} }
                }
            },
            page_size,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(expected), "{html}");
        assert!(!control_tag(&html, "Previous page").contains("aria-disabled"));
        assert!(control_tag(&html, "Next page").contains("aria-disabled=\"true\""));
    }
}

#[test]
fn default_pages_and_custom_siblings_render_the_expected_neighbors() {
    let html = render_view(|| {
        rsx! {
            PaginationWithOptions { page: 7, total_pages: 12, on_change: |_| {} }
        }
    });
    let nav = control_tag(&html, "Pagination");
    assert!(
        nav.starts_with("nav ") && nav.contains("data-size=\"md\""),
        "{nav}"
    );
    for page in [1, 6, 7, 8, 12] {
        assert!(control_tag(&html, &format!("Go to page {page}")).starts_with("button "));
    }
    assert!(control_tag(&html, "Go to page 7").contains("aria-current=\"page\""));
    assert_eq!(html.matches('…').count(), 2);

    let html = render_view(|| {
        rsx! {
            PaginationWithOptions { page: 7, total_pages: 12, sibling_count: 0,
                on_change: |_| {}, has_first_last: true }
        }
    });
    assert!(html.contains("Go to page 7"));
    for omitted in ["Go to page 6", "Go to page 8", "First page", "Last page"] {
        assert!(!html.contains(omitted), "{html}");
    }
}

#[test]
fn cursor_availability_and_invalid_steps() {
    for (has_more, step) in [
        (false, 1.0),
        (true, 0.0),
        (true, 2.5),
        (true, f64::INFINITY),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(has_more, step)| {
                rsx! {
                    PaginationWithOptions { page: 2, has_more, step, variant: PaginationDisplay::None,
                        get_page_href: |(page, size): (u32, Option<u32>)| {
                            assert!(size.is_none());
                            format!("/cursor/{page}")
                        }, on_change: |_| {} }
                }
            },
            (has_more, step),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(control_tag(&html, "Previous page").contains("href=\"/cursor/1\""));
        let next = control_tag(&html, "Next page");
        if has_more {
            assert!(next.contains("href=\"/cursor/3\""), "{next}");
        } else {
            assert!(next.contains("aria-disabled=\"true\""), "{next}");
        }
        assert!(!html.contains("astryx-pagination__readout"));
        assert!(!html.contains("Go to page"));
    }
}

#[test]
fn input_first_last_defaults_and_custom_noun() {
    let html = render_view(|| {
        rsx! {
            PaginationWithOptions { page: 3, total_pages: 5, variant: PaginationDisplay::Input,
                step: 9.0, page_label: "Row", on_change: |_| {},
                get_page_href: |(page, _)| format!("?page={page}") }
        }
    });
    for (name, page) in [
        ("First page", 1),
        ("Go back 9 pages", 1),
        ("Go forward 9 pages", 5),
        ("Last page", 5),
    ] {
        assert!(
            control_tag(&html, name).contains(&format!("href=\"?page={page}\"")),
            "{html}"
        );
    }
    assert!(html.contains(">Row</label>"));
    assert!(html.contains(">/ 5</span>"));
    let input = html
        .split('<')
        .find(|part| part.starts_with("input "))
        .unwrap();
    assert!(input.contains("value=\"3\""));
    assert!(input.contains("aria-describedby="));
    assert!(!input.contains("disabled"));

    let html = render_view(|| {
        rsx! {
            InternationalizationProvider { locale: "fr",
                messages: [("fr".to_owned(), [("@astryx.pagination.pageLabel".to_owned(), "Feuillet".to_owned())].into())].into(),
                PaginationWithOptions { page: 3, has_more: true, has_first_last: true,
                    variant: PaginationDisplay::Input, on_change: |_| {} }
            }
        }
    });
    assert!(html.contains(">Feuillet</label>"), "{html}");
    assert!(control_tag(&html, "Go to page").contains("disabled"));
    assert!(!html.contains("astryx-pagination__input-total"));
    assert!(!html.contains("First page"));
    assert!(!html.contains("Last page"));
}

#[test]
fn numbered_links_use_normalized_size_and_mark_the_current_page() {
    let html = render_view(|| {
        rsx! {
            PaginationWithOptions { page: 1, total_items: 12, page_size: 5.9, on_change: |_| {},
                get_page_href: |(page, size): (u32, Option<u32>)| format!("/pages/{page}/size/{}", size.unwrap()) }
        }
    });
    for page in 1..=3 {
        let tag = control_tag(&html, &format!("Go to page {page}"));
        assert!(tag.starts_with("a "), "{tag}");
        assert!(
            tag.contains(&format!("href=\"/pages/{page}/size/5\"")),
            "{tag}"
        );
        assert_eq!(tag.contains("aria-current=\"page\""), page == 1);
    }
    let previous = control_tag(&html, "Previous page");
    assert!(previous.starts_with("button ") && previous.contains("aria-disabled=\"true\""));
}

fn provider_link(props: LinkRenderProps) -> Element {
    rsx! { a { "data-renderer": "provider", href: props.href, ..props.attributes, {props.children} } }
}

fn explicit_link(props: LinkRenderProps) -> Element {
    rsx! { a { "data-renderer": "explicit", href: props.href, ..props.attributes, {props.children} } }
}

#[test]
fn link_renderer_and_destination_safety_leave_non_link_controls_intact() {
    let html = render_view(|| {
        rsx! {
            LinkProvider { component: provider_link,
                PaginationWithOptions { page: 2, total_pages: 4, variant: PaginationDisplay::Dots,
                    page_size_options: vec![3, 17], size: PaginationSize::Small, on_change: |_| {},
                    get_page_href: |(page, size): (u32, Option<u32>)| format!("/results/{page}?size={}", size.unwrap()) }
                PaginationWithOptions { page: 2, total_pages: 4, variant: PaginationDisplay::Compact,
                    has_first_last: true, render_link: explicit_link, on_change: |_| {},
                    get_page_href: |(page, _)| if page == 4 { "JaVa\nScRiPt:run()".to_owned() } else { format!("?page={page}") } }
            }
        }
    });
    assert_eq!(html.matches("data-renderer=\"provider\"").count(), 2);
    assert_eq!(html.matches("data-renderer=\"explicit\"").count(), 3);
    assert!(!html.contains("ScRiPt:"));
    assert!(control_tag(&html, "Last page").contains("aria-disabled=\"true\""));
    assert!(html.contains("Page 2 of 4"));
    assert!(html.contains("href=\"/results/3?size=10\""));
    assert!(html.contains("role=\"radiogroup\""));
    assert_eq!(html.matches("role=\"radio\"").count(), 4);
    assert!(control_tag(&html, "Page 2").contains("aria-checked=\"true\""));
    let select = html
        .split('<')
        .find(|part| part.starts_with("select "))
        .unwrap();
    assert!(select.contains("data-size=\"sm\""), "{select}");
    assert!(html.contains(">3</option>"));
    assert!(html.contains(">17</option>"));
}

#[test]
fn disabled_pagination_does_not_resolve_links() {
    let html = render_view(|| {
        rsx! {
            PaginationWithOptions { page: 2, total_pages: 4, is_disabled: true,
                page_size_options: vec![10, 20], on_change: |_| {},
                get_page_href: |_| -> String { panic!("disabled pagination must not resolve destinations") } }
        }
    });
    assert!(!html.contains("href="));
    for name in ["Previous page", "Next page", "Go to page 2"] {
        assert!(control_tag(&html, name).contains("aria-disabled=\"true\""));
    }
    let select = html
        .split('<')
        .find(|part| part.starts_with("select "))
        .unwrap();
    assert!(select.contains(" disabled"), "{select}");
}
