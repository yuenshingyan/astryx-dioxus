use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableSelectionCallbacks, use_table_selection,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn selection_table(
    is_all_selected: bool,
    is_indeterminate: Option<bool>,
    has_row_highlight: Option<bool>,
) -> Element {
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(|row| row.id == "selected"),
        on_select_item: Box::new(|_| {}),
        on_select_all: Box::new(|_| {}),
        get_is_all_selected: Box::new(move || is_all_selected),
        get_is_indeterminate: is_indeterminate
            .map(|value| Box::new(move || value) as Box<dyn Fn() -> bool>),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
        get_row_label: None,
        has_row_highlight,
    });
    let data = TableData {
        header: Some(rsx! { TableHeader { TableRow { TableHeaderCell { "Name" } } } }),
        rows: ["selected", "unselected"]
            .into_iter()
            .map(|id| TableDataRow {
                id: id.to_owned(),
                cells: vec![rsx! { "{id}" }],
            })
            .collect(),
        body_modifier: None,
    };
    rsx! { Table { data, selection } }
}

fn omitted_mixed() -> Element {
    selection_table(false, None, None)
}

fn explicit_none() -> Element {
    selection_table(false, Some(false), None)
}

fn partial() -> Element {
    selection_table(false, Some(true), None)
}

fn all_over_mixed() -> Element {
    selection_table(true, Some(true), Some(true))
}

fn no_highlight() -> Element {
    selection_table(false, None, Some(false))
}

#[test]
fn header_queries_cover_none_partial_all_and_all_precedes_mixed() {
    for (app, expected) in [
        (omitted_mixed as fn() -> Element, "false"),
        (explicit_none as fn() -> Element, "false"),
        (partial as fn() -> Element, "mixed"),
        (all_over_mixed as fn() -> Element, "true"),
    ] {
        let html = render(app);
        let header = html
            .split_once("<thead")
            .unwrap()
            .1
            .split_once("</thead>")
            .unwrap()
            .0;
        assert_eq!(header.matches("type=\"checkbox\"").count(), 1);
        assert_eq!(
            header.contains("aria-checked=\"mixed\""),
            expected == "mixed",
            "{header}"
        );
        assert!(
            header.contains(&format!("data-checked=\"{}\"", expected == "true")),
            "{header}"
        );
        assert!(
            header.contains(&format!("data-mixed=\"{}\"", expected == "mixed")),
            "{header}"
        );
    }
}

#[test]
fn omitted_row_predicates_render_enabled_checkboxes_with_query_owned_selection() {
    let html = render(omitted_mixed);
    let body = html
        .split_once("<tbody")
        .unwrap()
        .1
        .split_once("</tbody>")
        .unwrap()
        .0;
    let rows: Vec<_> = body.split("</tr>").take(2).collect();
    for row in &rows {
        assert_eq!(row.matches("type=\"checkbox\"").count(), 1);
        assert!(!row.contains("aria-disabled=\"true\""));
        assert!(!row.contains(" disabled"));
    }
    assert!(rows[0].contains("data-checked=\"true\""));
    assert!(rows[0].contains("aria-selected=\"true\""));
    assert!(rows[1].contains("data-checked=\"false\""));
    assert!(!rows[1].contains("aria-selected"));
}

#[test]
fn default_and_explicit_highlight_paint_only_selected_rows_and_opt_out_keeps_semantics() {
    for app in [omitted_mixed as fn() -> Element, all_over_mixed] {
        let html = render(app);
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
        assert_eq!(html.matches("data-selected=\"selected\"").count(), 1);
        assert_eq!(
            html.matches("background-color:var(--color-accent-muted)")
                .count(),
            1
        );
        assert_eq!(
            html.matches("--_table-sticky-overlay:var(--color-accent-muted)")
                .count(),
            1
        );
    }
    let html = render(no_highlight);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert_eq!(html.matches("data-selected=\"selected\"").count(), 1);
    assert!(!html.contains("background-color:var(--color-accent-muted)"));
    assert!(!html.contains("--_table-sticky-overlay:var(--color-accent-muted)"));
}
