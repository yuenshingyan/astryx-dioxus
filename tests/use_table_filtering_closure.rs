use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchConfiguredOperator,
    PowerSearchEditorKind, PowerSearchNumberOptions, PowerSearchOperatorLabel, Table, TableColumn,
    TableData, TableFilterFieldRef, TableFilterState, TableFilterValue, TableFilterVariant,
    UseTableFilteringConfig, use_table_filtering,
};

#[component]
fn FilteringFixture(variant: TableFilterVariant) -> Element {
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
    rsx! { Table { columns, data: TableData::default(), filtering: plugin } }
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
