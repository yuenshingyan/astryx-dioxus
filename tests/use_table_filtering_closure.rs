use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchConfiguredOperator,
    PowerSearchEditorKind, PowerSearchNumberOptions, PowerSearchOperatorLabel, Table, TableColumn,
    TableData, TableFilterFieldRef, TableFilterState, TableFilterValue, TableFilterVariant,
    TableFilteringPlugin, TableHeader, TableHeaderCell, TableRow, TableSharedData,
    UseTableFilteringConfig, use_table_filtering,
};

#[component]
fn FilteringFixture(variant: TableFilterVariant, #[props(default)] is_shared: bool) -> Element {
    let filters = use_signal(|| {
        TableFilterState::from([
            ("name".into(), TableFilterValue::Text("Alice".into())),
            ("score".into(), TableFilterValue::Number(0.0)),
        ])
    });
    let field_ref = |operator: Option<&str>| TableFilterFieldRef {
        field: "member".into(),
        operator: operator.map(str::to_owned),
    };
    let operator = |key: &str, kind| PowerSearchConfiguredOperator {
        key: key.into(),
        label: PowerSearchOperatorLabel::Text(key.into()),
        kind,
    };
    let plugin = use_table_filtering(UseTableFilteringConfig {
        filters: filters.into(),
        on_filter_change: use_callback(|_| {}),
        variant,
        columns: [
            ("name".into(), field_ref(None)),
            ("score".into(), field_ref(Some("integer"))),
            ("invalid".into(), field_ref(Some("missing"))),
        ]
        .into(),
        search_config: PowerSearchConfig {
            name: "Members".into(),
            content_search_field_key: None,
            fields: vec![PowerSearchConfiguredField {
                key: "member".into(),
                label: "Member".into(),
                default_operator: Some("text".into()),
                operators: vec![
                    operator(
                        "integer",
                        PowerSearchEditorKind::Integer(PowerSearchNumberOptions {
                            min: Some(0),
                            max: Some(10),
                            units: None,
                        }),
                    ),
                    operator("text", PowerSearchEditorKind::String(None)),
                ],
            }],
        },
    });
    let columns = ["name", "score", "invalid", "id"]
        .into_iter()
        .map(|key| TableColumn {
            key: key.into(),
            header: rsx! { "{key}" },
        })
        .collect();
    rsx! {
        Table {
            columns,
            data: (!is_shared).then(TableData::default),
            shared_data: is_shared.then(TableSharedData::default),
            filtering: plugin,
        }
    }
}

#[test]
fn defaults_to_popover_and_skips_unresolved_columns() {
    let variant = TableFilterVariant::default();
    assert!(matches!(variant, TableFilterVariant::Popover));
    let html = render_element(rsx! { FilteringFixture { variant } });
    assert_eq!(html.matches("aria-haspopup=\"dialog\"").count(), 2);
    assert_eq!(html.matches("aria-label=\"Filter Member\"").count(), 4);
    assert!(!html.contains("astryx-table-filter__below"));
}

#[test]
fn resolves_default_and_explicit_operators_and_reads_values_by_column_key() {
    for (variant, attribute) in [
        (TableFilterVariant::Inline, "inline"),
        (TableFilterVariant::InlineCompact, "inline-compact"),
    ] {
        let html = render_element(rsx! { FilteringFixture { variant } });
        assert_eq!(
            html.matches(&format!("data-filter-variant=\"{attribute}\""))
                .count(),
            4
        );
        assert_eq!(html.matches("astryx-table-filter__spacer").count(), 2);
        assert!(html.contains("placeholder=\"Filter Member\""));
        assert!(html.contains("value=\"Alice\""));
        assert!(html.contains("role=\"spinbutton\""));
        assert!(html.contains("aria-valuemin=\"0\""));
        assert!(html.contains("aria-valuemax=\"10\""));
        assert!(html.contains("aria-valuenow=\"0\""));
    }
}

#[test]
fn shared_data_uses_the_same_generated_header_filter_contract() {
    let html = render_element(rsx! {
        FilteringFixture { variant: TableFilterVariant::Inline, is_shared: true }
    });
    assert_eq!(html.matches("data-filter-variant=\"inline\"").count(), 4);
    assert!(html.contains("value=\"Alice\""));
    assert!(html.contains("aria-valuenow=\"0\""));
}

fn text_plugin(
    filters: Signal<TableFilterState>,
    variant: TableFilterVariant,
) -> TableFilteringPlugin {
    use_table_filtering(UseTableFilteringConfig {
        filters: filters.into(),
        on_filter_change: use_callback(|_| {}),
        variant,
        columns: [(
            "name".into(),
            TableFilterFieldRef {
                field: "member".into(),
                operator: None,
            },
        )]
        .into(),
        search_config: PowerSearchConfig {
            name: "Members".into(),
            content_search_field_key: None,
            fields: vec![PowerSearchConfiguredField {
                key: "member".into(),
                label: "Member".into(),
                default_operator: None,
                operators: vec![PowerSearchConfiguredOperator {
                    key: "text".into(),
                    label: PowerSearchOperatorLabel::Text("Text".into()),
                    kind: PowerSearchEditorKind::String(None),
                }],
            }],
        },
    })
}

#[component]
fn NestedFixture() -> Element {
    let filters = use_signal(TableFilterState::default);
    let plugin = text_plugin(filters, TableFilterVariant::Inline);
    let inner_columns = vec![TableColumn {
        key: "name".into(),
        header: rsx! { "Inner" },
    }];
    let columns = vec![TableColumn {
        key: "name".into(),
        header: rsx! {
            "Outer"
            Table { id: "nested-data", data: TableData::default(), columns: inner_columns }
            Table { id: "nested-children", filtering: plugin.clone(),
                TableHeader { TableRow {
                    TableHeaderCell { "data-column-key": "name", "Nested children" }
                } }
            }
        },
    }];
    rsx! { Table { data: TableData::default(), columns, filtering: plugin } }
}

#[test]
fn nested_tables_do_not_inherit_filters_and_children_mode_ignores_them() {
    let html = render_element(rsx! { NestedFixture {} });
    assert_eq!(
        html.matches("astryx-table-filter__below").count(),
        1,
        "{html}"
    );
    for id in ["nested-data", "nested-children"] {
        let nested = html
            .split(&format!("id=\"{id}\""))
            .nth(1)
            .unwrap_or_else(|| panic!("Missing {id}: {html}"))
            .split("</table>")
            .next()
            .unwrap_or_default();
        assert!(!nested.contains("astryx-table-filter__"), "{nested}");
    }
}

#[component]
fn ReactiveFixture() -> Element {
    let state = use_context_provider(|| Signal::new((TableFilterVariant::Popover, true)));
    let filters = use_signal(|| {
        TableFilterState::from([("name".into(), TableFilterValue::Text("Alice".into()))])
    });
    let (variant, is_enabled) = *state.read();
    let plugin = text_plugin(filters, variant);
    rsx! { Table {
        data: TableData::default(),
        columns: vec![TableColumn { key: "name".into(), header: rsx! { "Name" } }],
        filtering: is_enabled.then_some(plugin),
    } }
}

#[test]
fn variant_changes_and_plugin_removal_update_existing_headers() {
    let mut dom = VirtualDom::new(ReactiveFixture);
    dom.rebuild_in_place();
    assert!(render(&dom).contains("astryx-table-filter__trigger"));
    let mut state = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<(TableFilterVariant, bool)>>(ScopeId::APP)
            .expect("fixture state")
    });
    for (variant, is_enabled, expected) in [
        (TableFilterVariant::Inline, true, Some("inline")),
        (
            TableFilterVariant::InlineCompact,
            true,
            Some("inline-compact"),
        ),
        (TableFilterVariant::Popover, false, None),
    ] {
        dom.in_runtime(|| state.set((variant, is_enabled)));
        dom.render_immediate_to_vec();
        dom.render_immediate_to_vec();
        let html = render(&dom);
        if let Some(expected) = expected {
            assert!(
                html.contains(&format!("data-filter-variant=\"{expected}\"")),
                "{html}"
            );
            assert!(html.contains("value=\"Alice\""), "{html}");
        } else {
            assert!(!html.contains("astryx-table-filter__"), "{html}");
        }
    }
}
