use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    InternationalizationProvider, Table, TableBody, TableBodyModifier, TableCell, TableData,
    TableDataRow, TablePlugins, TableRow, TableRowModel, use_table_infinite_scroll,
};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Data,
    Children,
    Modified(Option<TableRowModel>),
}

#[component]
fn Fixture(mode: Mode, has_more: bool, is_loading: bool) -> Element {
    let infinite_scroll = use_table_infinite_scroll(has_more, is_loading, || async { Ok(()) });
    let plugins = TablePlugins {
        infinite_scroll: Some(infinite_scroll),
    };
    let messages = [(
        "fr".into(),
        [("@astryx.table.loadMore".into(), "Charger la suite".into())].into(),
    )]
    .into();
    rsx! {
        InternationalizationProvider { locale: "fr", messages,
            if mode == Mode::Children {
                Table { plugins, TableBody { TableRow { TableCell { "Caller-owned row" } } } }
            } else {
                Table {
                    plugins,
                    data: TableData {
                        rows: vec![TableDataRow { id: "a".into(), cells: vec![rsx! { "Product A" }] }],
                        body_modifier: match mode {
                            Mode::Modified(row_model) => Some(TableBodyModifier { row_model, render: Callback::new(|body| body) }),
                            _ => None,
                        },
                        ..TableData::default()
                    },
                }
            }
        }
    }
}

#[test]
fn flat_data_load_command_is_localized_and_outside_the_native_table() {
    let html =
        render_element(rsx! { Fixture { mode: Mode::Data, has_more: true, is_loading: false } });
    let (table, after_table) = html.split_once("</table>").expect("native table");
    assert!(table.contains("Product A"), "{html}");
    assert!(!table.contains("Load more"), "{html}");
    assert!(!table.contains("infinite-scroll__sentinel"), "{html}");
    assert!(
        after_table.contains("infinite-scroll__sentinel\" aria-hidden=\"true\""),
        "{html}"
    );
    assert!(after_table.contains("<button"), "{html}");
    assert!(after_table.contains("Charger la suite"), "{html}");
    assert!(!after_table.contains("aria-busy"), "{html}");
}

#[test]
fn initially_busy_button_has_one_unpopulated_status_and_is_not_natively_disabled() {
    let html =
        render_element(rsx! { Fixture { mode: Mode::Data, has_more: true, is_loading: true } });
    let (_, button) = html.split_once("<button").expect("shared Button");
    let (tag, contents) = button.split_once('>').expect("button contents");
    assert!(tag.contains("aria-busy=\"true\""), "{html}");
    assert!(tag.contains("aria-label=\"Charger la suite\""), "{html}");
    assert!(!tag.contains(" disabled"), "{html}");
    assert_eq!(contents.matches("role=\"status\"").count(), 1, "{html}");
    assert!(!contents.contains(">Loading<"), "{html}");
}

#[test]
fn exhaustion_children_and_nonflat_or_undeclared_body_modifiers_do_not_add_a_command() {
    for (mode, has_more) in [
        (Mode::Data, false),
        (Mode::Children, true),
        (Mode::Modified(None), true),
        (Mode::Modified(Some(TableRowModel::Tree)), true),
        (Mode::Modified(Some(TableRowModel::Grouped)), true),
        (Mode::Modified(Some(TableRowModel::Detail)), true),
        (Mode::Modified(Some(TableRowModel::Custom)), true),
    ] {
        let html = render_element(rsx! { Fixture { mode, has_more, is_loading: true } });
        assert!(!html.contains("<button"), "{html}");
        assert!(!html.contains("infinite-scroll__sentinel"), "{html}");
        assert!(
            html.contains(if mode == Mode::Children {
                "Caller-owned row"
            } else {
                "Product A"
            }),
            "{html}"
        );
    }
    let flat = Mode::Modified(Some(TableRowModel::Flat));
    let html = render_element(rsx! { Fixture { mode: flat, has_more: true, is_loading: false } });
    assert!(html.contains("Charger la suite"), "{html}");
}
