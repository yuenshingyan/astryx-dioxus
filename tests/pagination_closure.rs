use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{PaginationDisplay, PaginationSize, PaginationWithOptions};

fn render_case(variant: PaginationDisplay, size: PaginationSize, is_disabled: bool) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(variant, size, is_disabled)| {
            rsx! {
                PaginationWithOptions {
                    page: 4, total_items: 95, total_pages: 1,
                    variant, size, is_disabled, page_size_options: vec![3, 17, 41],
                    on_change: |_| {},
                }
            }
        },
        (variant, size, is_disabled),
    );
    dom.rebuild_in_place();
    render(&dom)
}

fn tag<'a>(html: &'a str, prefix: &str) -> &'a str {
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.starts_with(prefix))
        .unwrap_or_else(|| panic!("missing {prefix}: {html}"))
}

#[test]
fn six_displays_preserve_their_contract_at_both_sizes_and_disabled_states() {
    for size in [PaginationSize::Small, PaginationSize::Medium] {
        for is_disabled in [false, true] {
            for variant in [
                PaginationDisplay::Pages,
                PaginationDisplay::Count,
                PaginationDisplay::Compact,
                PaginationDisplay::Dots,
                PaginationDisplay::Input,
                PaginationDisplay::None,
            ] {
                let html = render_case(variant, size, is_disabled);
                let expected_size = match size {
                    PaginationSize::Small => "sm",
                    PaginationSize::Medium => "md",
                };
                assert!(tag(&html, "nav ").contains(&format!("data-size=\"{expected_size}\"")));
                let select = tag(&html, "select ");
                assert_eq!(select.contains(" disabled"), is_disabled, "{select}");
                assert!(select.contains(&format!("data-size=\"{expected_size}\"")));
                for option in [3, 17, 41] {
                    assert!(html.contains(&format!(">{option}</option>")), "{html}");
                }
                for button in html
                    .split('<')
                    .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
                    .filter(|tag| tag.starts_with("button "))
                {
                    assert_eq!(
                        button.contains("aria-disabled=\"true\""),
                        is_disabled,
                        "{button}"
                    );
                }
                match variant {
                    PaginationDisplay::Pages => {
                        assert_eq!(html.matches('…').count(), 2);
                        assert!(html.contains("aria-label=\"Go to page 10\""));
                        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
                    }
                    PaginationDisplay::Count => assert!(html.contains("31–40 of 95")),
                    PaginationDisplay::Compact => assert!(html.contains("Page 4 of 10")),
                    PaginationDisplay::Dots => {
                        assert_eq!(html.matches("role=\"radio\"").count(), 10);
                        assert_eq!(html.matches("aria-checked=\"true\"").count(), 1);
                        assert!(html.contains("role=\"radiogroup\""));
                    }
                    PaginationDisplay::Input => {
                        let input = tag(&html, "input ");
                        assert!(input.contains("value=\"4\""));
                        assert_eq!(input.contains(" disabled"), is_disabled);
                        assert!(html.contains(">/ 10</span>"));
                    }
                    PaginationDisplay::None => {
                        assert_eq!(html.matches("<button ").count(), 2);
                        for indicator in ["__readout", "__dot", "__input", "__ellipsis"] {
                            assert!(!html.contains(indicator), "{html}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn controlled_page_clamps_to_one_and_items_override_even_a_zero_page_total() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            PaginationWithOptions {
                page: 0, total_items: 23, total_pages: 0,
                variant: PaginationDisplay::Compact, on_change: |_| {},
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Page 1 of 3"), "{html}");
    assert!(tag(&html, "nav ").contains("data-size=\"md\""));
    assert!(!html.contains("<select "));
}

#[test]
fn default_landmark_is_pagination_and_idle_has_no_transition_indicator() {
    let html = render_case(PaginationDisplay::Compact, PaginationSize::Medium, false);
    assert!(
        tag(&html, "nav ").contains("aria-label=\"Pagination\""),
        "{html}"
    );
    assert!(!tag(&html, "nav ").contains("aria-busy"), "{html}");
    assert!(!html.contains("astryx-spinner"), "{html}");
}

#[test]
fn nonfinite_and_subunit_page_sizes_keep_a_positive_page_count() {
    for (page_size, expected) in [
        (f64::NEG_INFINITY, "Page 1 of 3"),
        (f64::NAN, "Page 1 of 3"),
        (f64::INFINITY, "Page 1 of 3"),
        (0.9, "Page 1 of 23"),
        (-0.9, "Page 1 of 23"),
        (7.9, "Page 1 of 4"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |page_size| {
                rsx! {
                    PaginationWithOptions {
                        page: 1, total_items: 23, page_size,
                        variant: PaginationDisplay::Compact, on_change: |_| {},
                    }
                }
            },
            page_size,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(expected), "size {page_size}: {html}");
    }
}
