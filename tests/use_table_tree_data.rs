use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    InternationalizationProvider, MessagesByLocale, Table, TableData, TableDataRow, TableHeader,
    TableHeaderCell, TableRow, TableTextOverflow, TableTreeExpandAllControl, TableTreeExpansion,
    TableTreeIndent, TableTreeRowMeta, UseTableTreeDataConfig, use_table_tree_data,
};

#[derive(Clone, Copy, PartialEq)]
enum FixtureMode {
    Flat,
    Disabled,
    Tree,
}

#[component]
fn TreeFixture(
    mode: FixtureMode,
    #[props(default)] indent: TableTreeIndent,
    #[props(default)] use_kind_column: bool,
    #[props(default)] use_row_labels: bool,
    #[props(default)] aggregate: Option<TableTreeExpansion>,
) -> Element {
    let rows = [
        "Root",
        "Nested",
        "Grandchild",
        "Leaf",
        "Unloaded",
        "Unknown",
    ]
    .into_iter()
    .map(|id| TableDataRow {
        id: id.to_owned(),
        cells: vec![
            rsx! { input { r#type: "checkbox", "aria-label": "Select {id}" } },
            rsx! { "{id}" },
            rsx! { "Kind: {id}" },
        ],
    })
    .collect();
    let get_meta = move |item: &TableDataRow| {
        assert!(
            mode == FixtureMode::Tree,
            "inactive plugins must not query metadata"
        );
        let (id, level, has_children, is_expanded) = match item.id.as_str() {
            "Root" => ("root", 0, true, true),
            "Nested" => ("dir/a", 1, true, true),
            "Grandchild" => ("descendant", 2, false, false),
            "Leaf" => ("dir_2f_a", 1, false, false),
            "Unloaded" => ("unloaded", 0, true, false),
            _ => return None,
        };
        Some(TableTreeRowMeta {
            id: id.into(),
            level,
            has_children,
            is_expanded,
        })
    };
    let mut config = UseTableTreeDataConfig::new(
        get_meta,
        use_callback(|_: TableDataRow| {}),
        mode == FixtureMode::Tree,
    );
    if use_row_labels {
        config = config.with_row_label(|item| match item.id.as_str() {
            "Root" => "  Accounts  ".into(),
            _ => " \t ".into(),
        });
    }
    config.indent = indent;
    config.column_keys = ["__selection", "name", "kind"].map(str::to_owned).into();
    config.tree_column_key = use_kind_column.then(|| "kind".into());
    let noop = use_callback(|()| {});
    config.has_row_click_expansion = mode == FixtureMode::Disabled;
    config.expand_all_control = aggregate
        .or((mode == FixtureMode::Disabled).then_some(TableTreeExpansion::All))
        .map(|is_all_expanded| TableTreeExpandAllControl {
            is_all_expanded,
            on_expand_all: noop,
            on_collapse_all: noop,
        });
    let tree = (mode != FixtureMode::Flat).then(|| use_table_tree_data(config));
    let data = TableData {
        rows,
        header: Some(rsx! {
            TableHeader { TableRow {
                TableHeaderCell { "data-column-key": "__selection", "Selection" }
                TableHeaderCell { "data-column-key": "name", "Name" }
                TableHeaderCell { "data-column-key": "kind", "Kind" }
            } }
        }),
        ..TableData::default()
    };
    match tree {
        Some(tree) => rsx! { Table { data, tree, text_overflow: TableTextOverflow::Truncate } },
        None => rsx! { Table { data, text_overflow: TableTextOverflow::Truncate } },
    }
}

fn row_containing<'a>(html: &'a str, text: &str) -> &'a str {
    html.split("<tr")
        .find(|row| row.contains(text))
        .expect("data row")
}

fn row_id(row: &str) -> &str {
    row.split_once(" id=\"")
        .and_then(|(_, tail)| tail.split_once('"'))
        .expect("native row id")
        .0
}

#[test]
fn truncate_tree_wrappers_do_not_add_tooltips_or_replace_disclosure_names() {
    let html = render_element(rsx! {
        TreeFixture { mode: FixtureMode::Tree, use_row_labels: true }
    });
    assert!(html.contains("data-text-overflow=\"truncate\""));
    for name in ["Root", "Nested", "Grandchild", "Leaf", "Unloaded"] {
        let row = row_containing(&html, &format!("Select {name}"));
        assert!(row.contains("astryx-table-tree__cell"));
        assert!(
            row.contains(&format!("Kind: {name}")),
            "cell content is retained"
        );
        assert!(!row.contains("title=\""), "no native truncate tooltip");
        assert!(!row.contains("aria-describedby="), "no tooltip description");
        assert!(!row.contains("data-tooltip"), "no tooltip trigger");
        assert!(!row.contains("role=\"tooltip\""), "no tooltip presentation");
    }
    assert!(row_containing(&html, "Select Root").contains("aria-label=\"Collapse Accounts\""));
    assert!(row_containing(&html, "Select Unloaded").contains("aria-label=\"Expand row\""));
}

#[test]
fn disabled_tree_is_an_exact_no_op_even_with_options() {
    let flat = render_element(rsx! { TreeFixture { mode: FixtureMode::Flat } });
    let disabled = render_element(rsx! { TreeFixture { mode: FixtureMode::Disabled } });
    assert_eq!(disabled, flat);
    assert!(!flat.contains("astryx-table-tree__"));
}

#[test]
fn controls_reference_only_direct_visible_children_on_native_disclosures() {
    let html = render_element(rsx! { TreeFixture { mode: FixtureMode::Tree } });
    let root = row_containing(&html, "Select Root");
    let nested = row_containing(&html, "Select Nested");
    let grandchild = row_containing(&html, "Select Grandchild");
    let leaf = row_containing(&html, "Select Leaf");
    let unloaded = row_containing(&html, "Select Unloaded");
    assert!(root.contains(&format!(
        "aria-controls=\"{} {}\"",
        row_id(nested),
        row_id(leaf)
    )));
    assert!(nested.contains(&format!("aria-controls=\"{}\"", row_id(grandchild))));
    assert_ne!(
        row_id(nested),
        row_id(leaf),
        "underscore escapes are unambiguous"
    );
    assert!(root.contains("aria-label=\"Collapse row\""));
    assert!(root.contains("aria-expanded=\"true\""));
    let root_attributes = root.split_once('>').unwrap().0;
    assert!(!root_attributes.contains("aria-expanded"));
    assert!(!root_attributes.contains("aria-controls"));
    let disclosure_attributes = root
        .split_once("<button")
        .unwrap()
        .1
        .split_once('>')
        .unwrap()
        .0;
    assert!(disclosure_attributes.contains("type=\"button\""));
    assert!(disclosure_attributes.contains("aria-expanded=\"true\""));
    assert!(disclosure_attributes.contains("aria-controls="));
    assert!(unloaded.contains("aria-label=\"Expand row\""));
    assert!(unloaded.contains("aria-expanded=\"false\""));
    assert!(!unloaded.contains("aria-controls"));
    assert!(leaf.contains("astryx-table-tree__spacer"));
    assert!(!leaf.contains("<button"));
    assert!(!row_containing(&html, "Select Unknown").contains("astryx-table-tree__"));
    assert!(!html.contains("aria-level="));
    assert!(!html.contains("treegrid"));
    assert!(!html.contains("Expand all rows"));
    assert!(!html.contains("astryx-table-tree__clickable-row"));
    assert_eq!(html.matches("aria-expanded=").count(), 3);
    assert!(root.find("Select Root").unwrap() < root.find("astryx-table-tree__cell").unwrap());
}

#[test]
fn indent_steps_and_explicit_column_placement() {
    for (indent, token) in [
        (TableTreeIndent::Sm, 3),
        (TableTreeIndent::Md, 4),
        (TableTreeIndent::Lg, 6),
    ] {
        let html = render_element(
            rsx! { TreeFixture { mode: FixtureMode::Tree, indent, use_kind_column: true } },
        );
        let row = row_containing(&html, "Select Grandchild");
        let step = format!("padding-inline-start:calc(2 * var(--spacing-{token}))");
        assert!(row.contains(&step), "missing {step}: {row}");
        assert!(row.find(">Grandchild</td>").unwrap() < row.find(&step).unwrap());
        assert!(row.find(&step).unwrap() < row.find("Kind: Grandchild").unwrap());
    }
}

#[test]
fn localizes_trimmed_identity_and_blank_fallback() {
    let messages = MessagesByLocale::from([(
        "fr".into(),
        [
            (
                "@astryx.tableTree.collapseRowNamed".into(),
                "{label} : réduire".into(),
            ),
            (
                "@astryx.tableTree.expandRow".into(),
                "Développer la ligne".into(),
            ),
        ]
        .into(),
    )]);
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr", messages,
            TreeFixture { mode: FixtureMode::Tree, use_row_labels: true }
        }
    });
    for (row, expected) in [
        ("Root", "Accounts : réduire"),
        ("Nested", "Collapse row"),
        ("Unloaded", "Développer la ligne"),
    ] {
        assert!(
            row_containing(&html, &format!("Select {row}"))
                .contains(&format!("aria-label=\"{expected}\""))
        );
    }
}

#[test]
fn header_control_follows_aggregate_and_the_selected_column() {
    for (aggregate, label, is_expanded) in [
        (TableTreeExpansion::None, "Expand all rows", false),
        (TableTreeExpansion::Indeterminate, "Expand all rows", false),
        (TableTreeExpansion::All, "Collapse all rows", true),
    ] {
        let html = render_element(
            rsx! { TreeFixture { mode: FixtureMode::Tree, aggregate, use_kind_column: true } },
        );
        let header = html
            .split_once("<thead")
            .unwrap()
            .1
            .split_once("</thead>")
            .unwrap()
            .0;
        let selected = header.split_once("data-column-key=\"kind\"").unwrap().1;
        assert!(selected.contains(&format!("aria-label=\"{label}\"")));
        assert!(selected.contains(&format!("aria-expanded=\"{is_expanded}\"")));
        assert!(!selected.contains("aria-controls"));
        assert_eq!(header.matches("<button").count(), 1);
    }
}
