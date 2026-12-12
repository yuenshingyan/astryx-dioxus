use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow, TableRowIndex,
    TableRowIndexKey, TableSharedData, UseTableRowIndexConfig, use_table_row_index,
};

fn row(id: &str, name: &str) -> TableDataRow {
    TableDataRow {
        id: id.to_owned(),
        cells: vec![rsx! { "{name}" }],
    }
}

fn header() -> Element {
    rsx! { TableHeader { TableRow { TableHeaderCell { "Name" } } } }
}

fn row_containing<'a>(html: &'a str, content: &str) -> &'a str {
    html.split("<tr")
        .skip(1)
        .find(|row| row.contains(content))
        .expect("row containing the fixture content")
}

fn assert_number(html: &str, name: &str, number: Option<&str>) {
    let row = row_containing(html, name);
    let first_cell = row.split_once("</td>").expect("leading data cell").0;
    assert!(first_cell.contains("astryx-table-row-index"), "{row}");
    assert!(!first_cell.contains(name), "{row}");
    match number {
        Some(number) => assert!(first_cell.contains(&format!(">{number}</span>")), "{row}"),
        None => assert!(!first_cell.contains("<span"), "{row}"),
    }
}

#[component]
fn DisplayOrder(is_reversed: bool) -> Element {
    let unused_key: TableRowIndexKey = Rc::new(|_| panic!("no source data to match against"));
    let row_index = use_table_row_index(UseTableRowIndexConfig {
        get_row_key: Some(unused_key),
        ..UseTableRowIndexConfig::default()
    });
    let mut rows = [row("a", "Alice"), row("b", "Bob")];
    if is_reversed {
        rows.reverse();
    }
    let data = TableData {
        header: Some(header()),
        rows: rows.into(),
        ..TableData::default()
    };
    rsx! { Table { data, row_index } }
}

#[test]
fn prepends_the_default_header_and_follows_table_positions() {
    for (is_reversed, first, second) in [(false, "Alice", "Bob"), (true, "Bob", "Alice")] {
        let html = render_element(rsx! { DisplayOrder { is_reversed } });
        let header = row_containing(&html, "Name");
        let leading_header = header.split_once("</th>").expect("leading header cell").0;
        assert!(leading_header.contains("astryx-table-row-index"));
        assert!(leading_header.contains("scope=\"col\""));
        assert!(leading_header.contains(">#"));
        assert!(!leading_header.contains("Name"));
        assert_number(&html, first, Some("1"));
        assert_number(&html, second, Some("2"));
    }
}

#[component]
fn SourceOrder(has_key: bool) -> Element {
    let alice = Rc::new(row("a-source", "Alice"));
    let bob = Rc::new(row("b", "Bob"));
    // Reference matching must reject a value-equal allocation; keyed matching
    // must accept a fresh row even when its Table ID differs from the source ID.
    let fresh_alice = Rc::new(if has_key {
        row("a-fresh", "Alice")
    } else {
        (*alice).clone()
    });
    let extra = Rc::new(row("x", "Extra"));
    let key = use_hook(|| -> TableRowIndexKey {
        Rc::new(|row| {
            row.id
                .split_once('-')
                .map_or(row.id.as_str(), |(key, _)| key)
                .to_owned()
        })
    });
    let row_index = use_table_row_index(UseTableRowIndexConfig {
        data: Some([alice, Rc::clone(&bob)].into()),
        get_row_key: has_key.then_some(key),
        label: Some(rsx! { abbr { title: "Ordinal", "No." } }),
        start_from: Some(-0.5),
    });
    let rows = [bob, fresh_alice, extra];
    if has_key {
        let data = TableData {
            header: Some(header()),
            rows: rows.into_iter().map(Rc::unwrap_or_clone).collect(),
            ..TableData::default()
        };
        rsx! { Table { data, row_index } }
    } else {
        let shared_data = TableSharedData {
            header: Some(header()),
            rows: rows.into(),
            ..TableSharedData::default()
        };
        rsx! { Table { shared_data, row_index } }
    }
}

#[test]
fn uses_source_order_and_requires_shared_identity_without_a_key() {
    let html = render_element(rsx! { SourceOrder { has_key: false } });
    let header = row_containing(&html, "Name");
    let leading_header = header.split_once("</th>").expect("leading header cell").0;
    assert!(
        leading_header.contains("astryx-table-row-index"),
        "{header}"
    );
    assert!(leading_header.contains("<abbr title=\"Ordinal\">No.</abbr>"));
    assert_number(&html, "Bob", Some("0.5"));
    assert_number(&html, "Alice", None);
    assert_number(&html, "Extra", None);
}

#[test]
fn a_string_key_matches_fresh_rows_but_not_unknown_keys() {
    let html = render_element(rsx! { SourceOrder { has_key: true } });
    assert_number(&html, "Bob", Some("0.5"));
    assert_number(&html, "Alice", Some("-0.5"));
    assert_number(&html, "Extra", None);
}

#[derive(Default)]
struct MemoProbe {
    key: RefCell<Option<TableRowIndexKey>>,
    plugin: RefCell<Option<TableRowIndex>>,
}

fn render_probe(probe: Rc<MemoProbe>) -> Element {
    let data = use_hook(|| -> Rc<[Rc<TableDataRow>]> { [Rc::new(row("a", "Alice"))].into() });
    let plugin = use_table_row_index(UseTableRowIndexConfig {
        data: Some(data),
        get_row_key: probe.key.borrow().clone(),
        ..UseTableRowIndexConfig::default()
    });
    probe.plugin.replace(Some(plugin));
    rsx! {}
}

#[test]
fn memoized_key_preserves_plugin_identity_across_parent_renders() {
    let probe = Rc::new(MemoProbe::default());
    probe.key.replace(Some(Rc::new(|row| row.id.clone())));
    let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
    dom.rebuild_in_place();
    let original = probe.plugin.borrow().clone();
    assert!(original.is_some());

    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(*probe.plugin.borrow() == original);

    probe
        .key
        .replace(Some(Rc::new(|row| row.id.to_uppercase())));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(*probe.plugin.borrow() != original);
}
