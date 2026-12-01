use astryx_dioxus::{
    ElementSize, FieldStatusInput, FieldStatusPlacement, InputStatusType, PowerSearchClause,
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchFilterValue, PowerSearchPresentation,
    PowerSearchResultCount, PowerSearchWithConfig, TokenizerOverflowBehavior,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn table_config() -> PowerSearchConfig {
    PowerSearchConfig::for_table(
        "Books",
        [
            PowerSearchConfiguredField::table_text("title", "Title"),
            PowerSearchConfiguredField::table_number("year", "Year"),
        ],
    )
}

fn clause(field: &str, operator: &str, value: PowerSearchFilterValue) -> PowerSearchClause {
    PowerSearchClause {
        field: field.into(),
        operator: operator.into(),
        value,
        is_read_only: false,
    }
}

#[test]
fn configured_search_defaults_to_a_named_combobox_with_a_polite_summary() {
    let html = render(|| {
        rsx! {
            PowerSearchWithConfig { config: table_config(), filters: Vec::new(), on_change: |_| {},
                result_count: PowerSearchResultCount::Count(3), "data-testid": "power-search-control",
            }
        }
    });
    let input = html
        .split("<input ")
        .nth(1)
        .and_then(|html| html.split('>').next())
        .unwrap();
    for attribute in [
        "role=\"combobox\"",
        "aria-label=\"Search\"",
        "placeholder=\"Search...\"",
        "data-testid=\"power-search-control\"",
        "aria-expanded=\"false\"",
    ] {
        assert!(input.contains(attribute), "{input}");
    }
    assert!(html.contains("data-size=\"md\""), "{html}");
    assert!(html.contains("aria-live=\"polite\""), "{html}");
    assert!(html.contains(">3 results<"), "{html}");
    assert!(!html.contains("data-overflow="), "{html}");
}

#[test]
fn requested_sheet_starts_as_popover_and_disabled_reason_keeps_control_focusable() {
    let html = render(|| {
        rsx! {
            PowerSearchWithConfig { config: table_config(), filters: Vec::new(), on_change: |_| {},
                presentation: PowerSearchPresentation::BottomSheet, is_disabled: true, disabled_message: "Not available",
                size: ElementSize::Large, is_label_hidden: false, label: "Filter books",
                status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Unavailable".into()), message_id: None },
                status_variant: FieldStatusPlacement::Detached,
                token_overflow_behavior: TokenizerOverflowBehavior::UnfocusedLayer,
                result_count: PowerSearchResultCount::Text("No results yet".into()),
            }
        }
    });
    let input = html
        .split("<input ")
        .nth(1)
        .and_then(|html| html.split('>').next())
        .unwrap();
    assert!(input.contains("role=\"combobox\""), "{input}");
    assert!(input.contains("aria-disabled=\"true\""), "{input}");
    assert!(input.contains("readonly"), "{input}");
    assert!(
        !input
            .split_whitespace()
            .any(|attr| attr == "disabled" || attr.starts_with("disabled=")),
        "{input}"
    );
    assert!(input.contains("aria-invalid=\"true\""), "{input}");
    assert!(input.contains("aria-describedby="), "{input}");
    assert!(html.contains("Not available"), "{html}");
    assert!(html.contains("data-overflow=\"layer\""), "{html}");
    assert!(html.contains("data-size=\"lg\""), "{html}");
    assert!(html.contains("No results yet"), "{html}");
    assert!(!html.contains("aria-haspopup=\"dialog\""), "{html}");
}

#[test]
fn generated_comparisons_intersect_filters_and_reject_wrong_value_types() {
    let config = table_config();
    let rows = [
        ("Dune", 1965_u16),
        ("Dune Messiah", 1969),
        ("The Hobbit", 1937),
    ];
    let read = |row: &(&str, u16), key: &str| match key {
        "title" => Some(PowerSearchFilterValue::String(row.0.into())),
        "year" => Some(PowerSearchFilterValue::Float(f64::from(row.1))),
        _ => None,
    };
    let query = [
        clause(
            "title",
            "contains",
            PowerSearchFilterValue::String("DUNE".into()),
        ),
        clause(
            "year",
            "greater_than",
            PowerSearchFilterValue::Float(1968.0),
        ),
    ];
    assert_eq!(config.apply_filters(&query, &rows, read), vec![&rows[1]]);
    let wrong = clause(
        "year",
        "greater_than",
        PowerSearchFilterValue::String("1968".into()),
    );
    assert!(config.apply_filters(&[wrong], &rows, read).is_empty());
}
