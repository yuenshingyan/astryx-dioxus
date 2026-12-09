use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableBody, TableCell, TablePaginationAlign, TablePaginationLayout,
    TablePaginationPosition, TablePaginationVariant, TablePlugins, TableRow,
    UseTablePaginationConfig, use_table_pagination,
};

#[component]
fn Fixture(
    #[props(default)] variant: TablePaginationVariant,
    #[props(default)] position: TablePaginationPosition,
    #[props(default)] align: TablePaginationAlign,
    #[props(default)] label: Option<String>,
    #[props(default)] total_items: Option<u32>,
    #[props(default)] total_pages: Option<u32>,
    #[props(default)] has_more: bool,
    #[props(default = 1)] page: u32,
    #[props(default)] page_size: Option<u32>,
    #[props(default)] page_size_options: Vec<u32>,
) -> Element {
    let mut config = UseTablePaginationConfig::new(page, use_callback(|_: u32| {}));
    config.variant = variant;
    config.position = position;
    config.align = align;
    config.label = label;
    config.total_items = total_items;
    config.total_pages = total_pages;
    config.has_more = has_more;
    if let Some(size) = page_size {
        config.page_size = size;
    }
    config.page_size_options = page_size_options;
    let pagination = use_table_pagination(config);
    rsx! {
        TablePaginationLayout { plugin: pagination,
            Table { label: "Inventory", plugins: TablePlugins { infinite_scroll: None },
                TableBody { TableRow { TableCell { "Caller-supplied row" } } }
            }
        }
    }
}

#[test]
fn defaults_to_centered_numbered_pages_below_the_table_with_ten_items_per_page() {
    let html = render_element(rsx! { Fixture { total_items: 21, page: 2 } });
    assert!(html.find("</table>").unwrap() < html.find("<nav ").unwrap());
    assert!(html.contains("aria-label=\"Table pagination\""));
    assert!(html.contains("data-align=\"center\""));
    assert!(html.contains("aria-label=\"Go to page 3\""));
    assert!(!html.contains("aria-label=\"Go to page 4\""));
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
    assert!(!html.contains("<select"));
    assert_eq!(html.matches("Caller-supplied row").count(), 1);
}

#[test]
fn composes_both_landmarks_and_distinguishes_custom_names() {
    let html = render_element(rsx! {
        Fixture { total_pages: 4, page: 3, variant: TablePaginationVariant::Compact,
            position: TablePaginationPosition::Both, align: TablePaginationAlign::End,
            label: "Inventory pages",
        }
    });
    let top = html.find("aria-label=\"Inventory pages (top)\"").unwrap();
    let bottom = html
        .find("aria-label=\"Inventory pages (bottom)\"")
        .unwrap();
    let table = html.find("<table ").unwrap();
    assert!(top < table && table < bottom);
    assert_eq!(html.matches("Page 3 of 4").count(), 2);
    assert_eq!(html.matches("data-align=\"end\"").count(), 2);
}

#[test]
fn displays_item_counts_dots_and_arrow_only_navigation() {
    let count = render_element(rsx! {
        Fixture { total_items: 18, page: 3, page_size: 7, variant: TablePaginationVariant::Count,
            position: TablePaginationPosition::Above, align: TablePaginationAlign::Start,
            page_size_options: vec![7, 11],
        }
    });
    assert!(count.contains("15–18 of 18"));
    assert!(count.contains("data-align=\"start\""));
    assert!(count.find("<nav ").unwrap() < count.find("<table ").unwrap());
    assert!(count.contains("<select"));
    assert!(count.contains("value=\"11\""));

    let dots =
        render_element(rsx! { Fixture { total_pages: 3, variant: TablePaginationVariant::Dots } });
    assert!(dots.contains("role=\"radiogroup\""));
    assert_eq!(dots.matches("role=\"radio\"").count(), 3);

    let arrows =
        render_element(rsx! { Fixture { total_pages: 3, variant: TablePaginationVariant::None } });
    assert_eq!(arrows.matches("<button ").count(), 2);
}

#[test]
fn hides_controls_by_position_or_for_a_known_empty_or_single_page() {
    for html in [
        render_element(
            rsx! { Fixture { total_items: 50, position: TablePaginationPosition::None } },
        ),
        render_element(rsx! { Fixture { total_items: 0 } }),
        render_element(rsx! { Fixture { total_items: 10 } }),
    ] {
        assert!(!html.contains("<nav"));
        assert!(html.contains("Caller-supplied row"));
    }
}

#[test]
fn cursor_does_not_invent_a_page_count() {
    let html = render_element(rsx! { Fixture { has_more: true } });
    assert_eq!(html.matches("<button ").count(), 2);
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1);
    assert!(!html.contains("Go to page 2"));
}

#[test]
fn both_default_names_are_distinct_and_numeric_options_are_item_counts() {
    let html = render_element(rsx! {
        Fixture { total_items: 35, position: TablePaginationPosition::Both,
            page_size: 7, page_size_options: vec![7, 11], page: 3 }
    });
    assert_eq!(
        html.matches("aria-label=\"Table pagination (top)\"")
            .count(),
        1
    );
    assert_eq!(
        html.matches("aria-label=\"Table pagination (bottom)\"")
            .count(),
        1
    );
    let selectors = html.split("<select").skip(1).collect::<Vec<_>>();
    assert_eq!(selectors.len(), 2);
    for selector in selectors {
        let content = selector.split_once("</select>").unwrap().0;
        // The disabled placeholder also displays the current size; only
        // value-bearing options represent consumer-supplied choices.
        let choices = content
            .split("<option")
            .skip(1)
            .map(|option| option.split_once("</option>").unwrap().0)
            .filter(|option| !option.contains("value=\"\""))
            .collect::<Vec<_>>();
        assert_eq!(choices.len(), 2);
        assert!(choices[0].contains("value=\"7\""));
        assert!(choices[0].ends_with(">7"));
        assert!(choices[1].contains("value=\"11\""));
        assert!(choices[1].ends_with(">11"));
    }
    assert!(html.matches("data-size=\"md\"").count() >= 2);
    assert!(!html.contains("data-size=\"7\""));
    assert!(!html.contains("data-size=\"11\""));
    // Page three must not slice away the sole caller-supplied row.
    assert_eq!(html.matches("Caller-supplied row").count(), 1);
}
