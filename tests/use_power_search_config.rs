use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    PowerSearchChoice, PowerSearchClause, PowerSearchConfig, PowerSearchDateRange,
    PowerSearchEditorKind, PowerSearchFieldDefinition, PowerSearchFieldType,
    PowerSearchFilterValue, PowerSearchRangePart, PowerSearchRow, PowerSearchRowValue,
    create_power_search_config, use_power_search_config,
};

fn def(key: &str, field_type: PowerSearchFieldType) -> PowerSearchFieldDefinition {
    PowerSearchFieldDefinition {
        key: key.into(),
        label: None,
        field_type,
    }
}

fn choices() -> Vec<PowerSearchChoice> {
    vec![PowerSearchChoice {
        value: "in-review".into(),
        label: "In review".into(),
    }]
}

#[test]
fn builds_canonical_fields_with_default_operators_and_consumer_choices() {
    let definitions = [
        def("title", PowerSearchFieldType::String),
        def("score", PowerSearchFieldType::Number),
        def("start", PowerSearchFieldType::Date),
        def("active", PowerSearchFieldType::Boolean),
        PowerSearchFieldDefinition {
            label: Some("Current status".into()),
            ..def(
                "status",
                PowerSearchFieldType::Enum {
                    enum_values: choices(),
                },
            )
        },
        def(
            "statuses",
            PowerSearchFieldType::EnumList {
                enum_values: choices(),
            },
        ),
        def("tags", PowerSearchFieldType::StringList),
    ];
    let search = create_power_search_config(&definitions, None);
    assert_eq!(search.config.name, "PowerSearchConfig");
    let fields = &search.config.fields;
    let expected: &[(&str, &str, &[&str])] = &[
        (
            "title",
            "contains",
            &[
                "contains",
                "not_contains",
                "starts_with",
                "not_starts_with",
                "ends_with",
                "not_ends_with",
                "is",
                "is_not",
            ],
        ),
        (
            "score",
            "equals",
            &[
                "equals",
                "not_equals",
                "greater_than",
                "less_than",
                "greater_than_or_equal",
                "less_than_or_equal",
            ],
        ),
        ("start", "after", &["before", "after", "between"]),
        ("active", "is_true", &["is_true", "is_false"]),
        ("status", "is", &["is", "is_not"]),
        ("statuses", "is_any_of", &["is_any_of", "is_none_of"]),
        ("tags", "is_any_of", &["is_any_of", "is_none_of"]),
    ];
    assert_eq!(fields.len(), expected.len());
    for (field, &(key, default, operators)) in fields.iter().zip(expected) {
        assert_eq!(field.key, key);
        assert_eq!(field.default_operator.as_deref(), Some(default));
        assert_eq!(
            field
                .operators
                .iter()
                .map(|op| op.key.as_str())
                .collect::<Vec<_>>(),
            operators
        );
    }
    assert_eq!(fields[0].label, "title");
    assert_eq!(fields[4].label, "Current status");
    assert!(
        fields[3]
            .operators
            .iter()
            .all(|op| op.kind == PowerSearchEditorKind::Empty)
    );
    assert!(
        fields[4]
            .operators
            .iter()
            .all(|op| op.kind == PowerSearchEditorKind::Enum(choices()))
    );
    assert!(
        fields[5]
            .operators
            .iter()
            .all(|op| op.kind == PowerSearchEditorKind::EnumList(choices()))
    );
    assert!(
        fields[6]
            .operators
            .iter()
            .all(|op| op.kind == PowerSearchEditorKind::StringList(None))
    );
}

struct Row<'a> {
    id: &'static str,
    values: &'a [(&'static str, PowerSearchRowValue<'a>)],
}

impl PowerSearchRow for Row<'_> {
    fn power_search_value(&self, key: &str) -> Option<PowerSearchRowValue<'_>> {
        self.values
            .iter()
            .find_map(|(field, value)| (*field == key).then_some(*value))
    }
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
fn combines_boolean_and_list_membership_and_rejects_invalid_clauses() {
    let search = create_power_search_config(
        &[
            def("active", PowerSearchFieldType::Boolean),
            def(
                "statuses",
                PowerSearchFieldType::EnumList {
                    enum_values: choices(),
                },
            ),
            def("tags", PowerSearchFieldType::StringList),
        ],
        Some("Directory"),
    );
    assert_eq!(search.config.name, "Directory");
    let review = ["approved".into(), "in-review".into()];
    let rust = ["Rust".into(), "UI".into()];
    let lowercase_rust = ["rust".into()];
    let rows = [
        Row {
            id: "a",
            values: &[
                ("active", PowerSearchRowValue::Boolean(true)),
                ("statuses", PowerSearchRowValue::EnumList(&review)),
                ("tags", PowerSearchRowValue::StringList(&rust)),
            ],
        },
        Row {
            id: "b",
            values: &[
                ("active", PowerSearchRowValue::Boolean(false)),
                ("statuses", PowerSearchRowValue::EnumList(&review)),
                ("tags", PowerSearchRowValue::StringList(&lowercase_rust)),
            ],
        },
        Row {
            id: "c",
            values: &[
                ("active", PowerSearchRowValue::Boolean(true)),
                ("statuses", PowerSearchRowValue::EnumList(&[])),
                ("tags", PowerSearchRowValue::StringList(&[])),
            ],
        },
        Row {
            id: "missing",
            values: &[("tags", PowerSearchRowValue::EnumList(&rust))],
        },
    ];
    let ids = |filters: &[PowerSearchClause]| {
        search
            .apply_filters(filters, &rows)
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>()
    };
    let boolean = |op| clause("active", op, PowerSearchFilterValue::Empty);
    let enum_list = |op| {
        clause(
            "statuses",
            op,
            PowerSearchFilterValue::EnumList(vec!["in-review".into()]),
        )
    };
    let string_list = |op| {
        clause(
            "tags",
            op,
            PowerSearchFilterValue::StringList(vec!["Rust".into()]),
        )
    };
    assert_eq!(ids(&[]), ["a", "b", "c", "missing"]);
    assert_eq!(ids(&[boolean("is_true")]), ["a", "c"]);
    assert_eq!(ids(&[boolean("is_false")]), ["b"]);
    assert_eq!(ids(&[enum_list("is_any_of")]), ["a", "b"]);
    assert_eq!(ids(&[enum_list("is_none_of")]), ["c"]);
    assert_eq!(ids(&[string_list("is_any_of")]), ["a"]);
    assert_eq!(ids(&[string_list("is_none_of")]), ["b", "c"]);
    assert_eq!(
        ids(&[
            enum_list("is_any_of"),
            boolean("is_true"),
            string_list("is_any_of")
        ]),
        ["a"]
    );
    assert!(ids(&[boolean("not_an_operator")]).is_empty());
    assert!(
        ids(&[clause(
            "active",
            "is_false",
            PowerSearchFilterValue::String("false".into())
        )])
        .is_empty()
    );
}

#[test]
fn date_ranges_include_boundaries_but_before_and_after_are_strict() {
    let search = create_power_search_config(&[def("start", PowerSearchFieldType::Date)], None);
    let rows = [
        Row {
            id: "before",
            values: &[("start", PowerSearchRowValue::Date(9))],
        },
        Row {
            id: "start",
            values: &[("start", PowerSearchRowValue::Date(10))],
        },
        Row {
            id: "end",
            values: &[("start", PowerSearchRowValue::Date(20))],
        },
        Row {
            id: "after",
            values: &[("start", PowerSearchRowValue::Date(21))],
        },
    ];
    let ids = |op, value| {
        search
            .apply_filters(&[clause("start", op, value)], &rows)
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(
            "before",
            PowerSearchFilterValue::DateAbsolute { unix_seconds: 10 }
        ),
        ["before"]
    );
    assert_eq!(
        ids(
            "after",
            PowerSearchFilterValue::DateAbsolute { unix_seconds: 20 }
        ),
        ["after"]
    );
    assert_eq!(
        ids(
            "between",
            PowerSearchFilterValue::DateRange(PowerSearchDateRange {
                start: PowerSearchRangePart::Absolute { unix_seconds: 10 },
                end: PowerSearchRangePart::Absolute { unix_seconds: 20 },
            })
        ),
        ["start", "end"]
    );
}

#[derive(Default)]
struct Probe {
    name: RefCell<Option<&'static str>>,
    definitions: RefCell<Vec<PowerSearchFieldDefinition>>,
    config: RefCell<Option<Rc<PowerSearchConfig>>>,
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let search = use_power_search_config(&probe.definitions.borrow(), *probe.name.borrow());
    probe.config.replace(Some(search.config));
    rsx! {}
}

#[test]
fn hook_reuses_equal_config_and_rebuilds_when_definitions_or_name_change() {
    let probe = Rc::new(Probe::default());
    probe
        .definitions
        .replace(vec![def("active", PowerSearchFieldType::Boolean)]);
    let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
    dom.rebuild_in_place();
    let config = || probe.config.borrow().clone().expect("config published");
    let first = config();
    let rerender = |dom: &mut VirtualDom| {
        dom.mark_dirty(ScopeId::APP);
        dom.render_immediate_to_vec();
    };
    probe
        .definitions
        .replace(vec![def("active", PowerSearchFieldType::Boolean)]);
    rerender(&mut dom);
    assert!(Rc::ptr_eq(&first, &config()));

    probe.name.replace(Some("Directory"));
    rerender(&mut dom);
    let renamed = config();
    assert!(!Rc::ptr_eq(&first, &renamed));
    assert_eq!(renamed.name, "Directory");

    probe.definitions.borrow_mut()[0].field_type = PowerSearchFieldType::String;
    rerender(&mut dom);
    assert!(!Rc::ptr_eq(&renamed, &config()));
    assert_eq!(
        config().fields[0].default_operator.as_deref(),
        Some("contains")
    );
}
