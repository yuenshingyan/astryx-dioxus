use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    InternationalizationProvider, PaginationSize, Table, TableBody, TableCell,
    TablePaginationAlign, TablePaginationPosition, TablePaginationTotal, TablePaginationVariant,
    TablePlugins, TableRow, UseTablePaginationConfig, use_table_pagination,
};

#[component]
fn Fixture(
    #[props(default)] variant: TablePaginationVariant,
    #[props(default)] position: TablePaginationPosition,
    #[props(default)] align: TablePaginationAlign,
    #[props(default)] label: Option<String>,
    #[props(default)] total: TablePaginationTotal,
    #[props(default = 1)] page: u32,
    #[props(default)] page_size: Option<f64>,
    #[props(default)] page_size_options: Vec<u32>,
    #[props(default)] size: PaginationSize,
    #[props(default = true)] has_plugin: bool,
) -> Element {
    let mut config = UseTablePaginationConfig::new(page, use_callback(|_| {}));
    config.variant = variant;
    config.position = position;
    config.align = align;
    config.label = label;
    config.total = total;
    config.size = size;
    if let Some(size) = page_size {
        config.page_size = size;
    }
    config.page_size_options = page_size_options;
    let pagination = use_table_pagination(config);
    rsx! { Table { label: "Inventory", plugins: TablePlugins { pagination: has_plugin.then_some(pagination), ..TablePlugins::default() },
        TableBody { TableRow { TableCell { "Caller-supplied row" } } }
    } }
}

#[test]
fn defaults_to_centered_numbered_pages_below_the_table_with_ten_items_per_page() {
    let html = render_element(rsx! { Fixture { total: TablePaginationTotal::Items(21), page: 2 } });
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
    let html = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Pages(4), page: 3,
        variant: TablePaginationVariant::Compact, position: TablePaginationPosition::Both,
        align: TablePaginationAlign::End, label: "Inventory pages" } },
    );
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
    let count = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Items(18), page: 3,
        page_size: 7.0, variant: TablePaginationVariant::Count, position: TablePaginationPosition::Above,
        align: TablePaginationAlign::Start, page_size_options: vec![7, 11] } },
    );
    assert!(count.contains("15–18 of 18"));
    assert!(count.contains("data-align=\"start\""));
    assert!(count.find("<nav ").unwrap() < count.find("<table ").unwrap());
    assert!(count.contains("<select") && count.contains("value=\"11\""));
    let dots = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Pages(3), variant: TablePaginationVariant::Dots } },
    );
    assert!(dots.contains("role=\"radiogroup\""));
    assert_eq!(dots.matches("role=\"radio\"").count(), 3);
    let arrows = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Pages(3), variant: TablePaginationVariant::None } },
    );
    assert_eq!(arrows.matches("<button ").count(), 2);
}

#[test]
fn position_none_and_single_page_remove_wrappers_but_zero_matches_upstream_empty_wrapper() {
    for html in [
        render_element(
            rsx! { Fixture { total: TablePaginationTotal::Items(50), position: TablePaginationPosition::None } },
        ),
        render_element(rsx! { Fixture { total: TablePaginationTotal::Items(10) } }),
    ] {
        assert!(!html.contains("<nav") && !html.contains("astryx-table-pagination"));
        assert!(html.contains("Caller-supplied row"));
    }
    let zero = render_element(rsx! { Fixture { total: TablePaginationTotal::Items(0) } });
    assert!(!zero.contains("<nav"));
    assert_eq!(zero.matches("class=\"astryx-table-pagination\"").count(), 1);
    assert!(zero.contains("Caller-supplied row"));
}

#[test]
fn cursor_does_not_invent_a_page_count_and_respects_availability() {
    for has_more in [false, true] {
        let html =
            render_element(rsx! { Fixture { total: TablePaginationTotal::Unknown { has_more } } });
        assert_eq!(html.matches("<button ").count(), 2);
        assert_eq!(
            html.matches("aria-disabled=\"true\"").count(),
            if has_more { 1 } else { 2 }
        );
        assert!(!html.contains("Go to page 2"));
    }
}

#[test]
fn both_default_names_are_distinct_and_numeric_options_are_item_counts() {
    let html = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Items(35), position: TablePaginationPosition::Both,
        page_size: 7.0, page_size_options: vec![7, 11], page: 3 } },
    );
    for side in ["top", "bottom"] {
        assert_eq!(
            html.matches(&format!("aria-label=\"Table pagination ({side})\""))
                .count(),
            1
        );
    }
    assert_eq!(html.matches("<select ").count(), 2, "{html}");
    // The shared Selector's placeholder repeats the current label. Count actual
    // option values, not matching display text in that distinct empty option.
    let options: Vec<_> = html
        .split("<option ")
        .skip(1)
        .map(|option| option.split('>').next().unwrap())
        .collect();
    assert_eq!(
        options
            .iter()
            .filter(|tag| tag.contains("value=\"7\""))
            .count(),
        2
    );
    assert_eq!(
        options
            .iter()
            .filter(|tag| tag.contains("value=\"11\""))
            .count(),
        2
    );
    assert!(html.matches("data-size=\"md\"").count() >= 2);
    assert!(!html.contains("data-size=\"7\"") && !html.contains("data-size=\"11\""));
    assert_eq!(html.matches("Caller-supplied row").count(), 1);
}

#[test]
fn finite_display_position_alignment_matrix_keeps_rows_and_slot_placement() {
    for variant in [
        TablePaginationVariant::Pages,
        TablePaginationVariant::Count,
        TablePaginationVariant::Compact,
        TablePaginationVariant::Dots,
        TablePaginationVariant::None,
    ] {
        for position in [
            TablePaginationPosition::Above,
            TablePaginationPosition::Below,
            TablePaginationPosition::Both,
            TablePaginationPosition::None,
        ] {
            for align in [
                TablePaginationAlign::Start,
                TablePaginationAlign::Center,
                TablePaginationAlign::End,
            ] {
                let html = render_element(
                    rsx! { Fixture { total: TablePaginationTotal::Items(40), variant, position, align } },
                );
                assert_eq!(html.matches("Caller-supplied row").count(), 1);
                assert_eq!(
                    html.matches("<nav ").count(),
                    match position {
                        TablePaginationPosition::None => 0,
                        TablePaginationPosition::Both => 2,
                        _ => 1,
                    }
                );
                for side in match position {
                    TablePaginationPosition::Above => vec!["above"],
                    TablePaginationPosition::Below => vec!["below"],
                    TablePaginationPosition::Both => vec!["above", "below"],
                    TablePaginationPosition::None => vec![],
                } {
                    let a = html.find(&format!("data-position=\"{side}\"")).unwrap();
                    let table = html.find("<table ").unwrap();
                    assert_eq!(a < table, side == "above");
                }
            }
        }
    }
}

#[test]
fn page_and_page_size_boundary_values_follow_shared_control_coercion() {
    for (input, pages) in [
        (0.0, 21),
        (-2.0, 21),
        (7.9, 3),
        (f64::NAN, 3),
        (f64::INFINITY, 3),
        (f64::NEG_INFINITY, 3),
    ] {
        let html = render_element(
            rsx! { Fixture { total: TablePaginationTotal::Items(21), page: 0, page_size: input } },
        );
        assert!(html.contains("aria-label=\"Go to page 1\""));
        assert!(html.contains(&format!("aria-label=\"Go to page {pages}\"")));
        assert!(!html.contains("NaN") && !html.contains("Infinity"));
    }
}

#[test]
fn density_is_independent_and_default_plugin_remains_disabled() {
    assert!(TablePlugins::default().pagination.is_none());
    let disabled = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Items(50), has_plugin: false } },
    );
    assert!(!disabled.contains("astryx-table-pagination"));
    let small = render_element(
        rsx! { Fixture { total: TablePaginationTotal::Pages(3), size: PaginationSize::Small } },
    );
    assert!(small.contains("data-size=\"sm\""));
}

#[test]
fn translated_landmark_and_both_suffixes_follow_provider() {
    fn app() -> Element {
        let messages = [(
            "fr".into(),
            [
                (
                    "@astryx.table.pagination.label".into(),
                    "Pages du tableau".into(),
                ),
                (
                    "@astryx.table.pagination.labelAbove".into(),
                    "{label} — haut".into(),
                ),
                (
                    "@astryx.table.pagination.labelBelow".into(),
                    "{label} — bas".into(),
                ),
            ]
            .into(),
        )]
        .into();
        rsx! { InternationalizationProvider { locale: "fr", messages,
            Fixture { total: TablePaginationTotal::Pages(3), position: TablePaginationPosition::Both }
        } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Pages du tableau — haut\""));
    assert!(html.contains("aria-label=\"Pages du tableau — bas\""));
}
