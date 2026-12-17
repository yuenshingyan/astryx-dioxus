use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableData, TableHeader, TableHeaderCell, TableRow, TableRowStatusGetter,
    UseTableRowStatusConfig, use_table_row_status,
};

#[path = "../examples/showcase/use_table_row_status_cases.rs"]
mod cases;
use cases::{LiveRowStatus, RowStatusMatrix};
#[path = "../examples/showcase/use_table_row_status_theme.rs"]
mod theme_cases;
use theme_cases::ThemedRowStatusExamples;

fn leading_cell<'a>(html: &'a str, label: &str) -> &'a str {
    html.split("<tr")
        .find(|row| row.contains(&format!(">{label}</td>")))
        .expect("matrix row")
        .split_once("</td>")
        .expect("status cell")
        .0
}

#[test]
fn all_semantic_outcomes_use_the_nearest_same_name_theme_factory() {
    let html = render_element(rsx! { ThemedRowStatusExamples {} });
    for status in ["success", "warning", "error"] {
        assert_eq!(
            html.matches(&format!("data-theme-glyph=\"outer-{status}\""))
                .count(),
            2
        );
        assert_eq!(
            html.matches(&format!("data-theme-glyph=\"inner-{status}\""))
                .count(),
            1
        );
    }
    assert_eq!(html.matches("data-request-size=\"xsm\"").count(), 9);
    assert_eq!(html.matches("role=\"img\"").count(), 9);
}

#[test]
fn all_named_paints_keep_custom_dots_distinct_from_named_icon_mapping() {
    let html = render_element(rsx! { RowStatusMatrix {} });
    for (name, dot, icon) in [
        ("accent", "accent", "accent"),
        ("success", "green", "success"),
        ("error", "red", "error"),
        ("warning", "orange", "warning"),
        ("red", "red", "red"),
        ("orange", "orange", "warning"),
        ("green", "green", "green"),
        ("yellow", "yellow", "warning"),
        ("blue", "blue", "blue"),
        ("gray", "gray", "gray"),
    ] {
        let dot_cell = leading_cell(&html, &format!("{name} dot"));
        assert!(!dot_cell.contains("<svg"));
        assert!(dot_cell.contains("astryx-table-row-status__dot"));
        assert!(
            dot_cell.contains(&format!("background-color:var(--color-icon-{dot},")),
            "{dot_cell}"
        );
        let icon_cell = leading_cell(&html, &format!("{name} icon"));
        assert!(icon_cell.contains("<svg") && !icon_cell.contains("astryx-table-row-status__dot"));
        let icon_value = match icon {
            "accent" => "var(--color-accent)",
            "success" => "var(--color-icon-success)",
            "error" => "var(--color-icon-error)",
            "warning" => "var(--color-icon-warning)",
            "red" => "var(--color-icon-red,red)",
            "green" => "var(--color-icon-green,green)",
            "blue" => "var(--color-icon-blue,blue)",
            "gray" => "var(--color-icon-gray,gray)",
            _ => unreachable!("explicit expected source mapping"),
        };
        assert!(
            icon_cell.contains(&format!("color:{icon_value};")),
            "{icon_cell}"
        );
    }
    assert_eq!(html.matches("role=\"img\"").count(), 56);
    assert_eq!(html.matches("role=\"tooltip\"").count(), 56);
    for label in [
        "Empty",
        "Blank label",
        "Empty semantic label",
        "Empty custom label",
        "Blank custom label",
    ] {
        let cell = leading_cell(&html, label);
        assert!(
            !cell.contains("role=\"img\"")
                && !cell.contains("<svg")
                && !cell.contains("role=\"tooltip\"")
        );
    }
}

#[component]
fn EmptyRows() -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter { Rc::new(|_| None) });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        header: Some(rsx! { TableHeader { TableRow { TableHeaderCell { "Name" } } } }),
        ..TableData::default()
    };
    rsx! { Table { data, row_status } }
}

#[test]
fn empty_caller_data_keeps_a_named_status_header_without_inventing_markers() {
    let html = render_element(rsx! { EmptyRows {} });
    assert!(html.contains("data-column-key=\"__rowStatus\""));
    assert!(html.contains(">Row status</span>"));
    assert_eq!(html.matches("scope=\"col\"").count(), 1);
    assert!(!html.contains("role=\"img\"") && !html.contains("role=\"tooltip\""));
}

#[test]
fn raw_rgb_and_custom_properties_are_preserved_for_icons_and_dots() {
    let html = render_element(rsx! { RowStatusMatrix {} });
    for paint in ["rgb(98, 43, 129)", "var(--project-status-paint)"] {
        let icon = leading_cell(&html, &format!("{paint} icon"));
        assert!(icon.contains(&format!("color:{paint}")) && icon.contains("color:inherit"));
        let dot = leading_cell(&html, &format!("{paint} dot"));
        assert!(dot.contains(&format!("background-color:{paint}")) && !dot.contains("<svg"));
    }
}

#[test]
fn live_fixture_starts_with_caller_selection_index_and_two_unchanged_rows() {
    let html = render_element(rsx! { LiveRowStatus {} });
    assert!(html.contains("data-initial-getter=\"true\""));
    assert!(html.contains("data-selected=\"false\""));
    assert!(html.contains("aria-label=\"Select live row\""));
    assert!(html.contains("aria-label=\"Live outcome\""));
    assert!(html.contains("data-column-key=\"__rowStatus\""));
    assert!(html.contains("astryx-table-row-index"));
    assert_eq!(html.matches(">Live row</td>").count(), 1);
    assert_eq!(html.matches(">Empty row</td>").count(), 1);
}
