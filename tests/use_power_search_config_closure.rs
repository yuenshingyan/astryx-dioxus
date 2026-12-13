use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    PowerSearchChoice, PowerSearchClause, PowerSearchConfig, PowerSearchFieldDefinition,
    PowerSearchFieldType, PowerSearchFilterValue, PowerSearchRow, PowerSearchRowValue,
    create_power_search_config, use_power_search_config,
};

fn definition(key: &str, field_type: PowerSearchFieldType) -> PowerSearchFieldDefinition {
    PowerSearchFieldDefinition {
        key: key.into(),
        label: None,
        field_type,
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

struct Row {
    status: &'static str,
    tags: Vec<String>,
}

impl PowerSearchRow for Row {
    fn power_search_value(&self, key: &str) -> Option<PowerSearchRowValue<'_>> {
        match key {
            "status" => Some(PowerSearchRowValue::Enum(self.status)),
            "statuses" => Some(PowerSearchRowValue::EnumList(&self.tags)),
            "tags" => Some(PowerSearchRowValue::StringList(&self.tags)),
            _ => None,
        }
    }
}

#[test]
fn scalar_enum_predicates_and_list_empty_set_semantics_preserve_borrowed_row_order() {
    let choices = vec![PowerSearchChoice {
        value: "active".into(),
        label: "Active".into(),
    }];
    let search = create_power_search_config(
        &[
            definition(
                "status",
                PowerSearchFieldType::Enum {
                    enum_values: choices.clone(),
                },
            ),
            definition(
                "statuses",
                PowerSearchFieldType::EnumList {
                    enum_values: choices,
                },
            ),
            definition("tags", PowerSearchFieldType::StringList),
        ],
        None,
    );
    let rows = [
        Row {
            status: "active",
            tags: vec!["active".into(), "other".into()],
        },
        Row {
            status: "inactive",
            tags: vec![],
        },
        Row {
            status: "active",
            tags: vec!["other".into()],
        },
    ];
    let filters = [clause(
        "status",
        "is",
        PowerSearchFilterValue::Enum("active".into()),
    )];
    let matches = search.apply_filters(&filters, &rows);
    assert_eq!(matches.len(), 2);
    assert!(std::ptr::eq(matches[0], &rows[0]));
    assert!(std::ptr::eq(matches[1], &rows[2]));
    let inverse = search.apply_filters(
        &[clause(
            "status",
            "is_not",
            PowerSearchFilterValue::Enum("active".into()),
        )],
        &rows,
    );
    assert_eq!(inverse.len(), 1);
    assert!(std::ptr::eq(inverse[0], &rows[1]));

    for field in ["statuses", "tags"] {
        let value = |values| {
            if field == "statuses" {
                PowerSearchFilterValue::EnumList(values)
            } else {
                PowerSearchFilterValue::StringList(values)
            }
        };
        let any = search.apply_filters(
            &[clause(field, "is_any_of", value(vec!["active".into()]))],
            &rows,
        );
        assert_eq!(any.len(), 1);
        assert!(std::ptr::eq(any[0], &rows[0]));
        let none = search.apply_filters(
            &[clause(field, "is_none_of", value(vec!["active".into()]))],
            &rows,
        );
        assert_eq!(none.len(), 2);
        assert!(std::ptr::eq(none[0], &rows[1]));
        assert!(std::ptr::eq(none[1], &rows[2]));
        assert!(
            search
                .apply_filters(&[clause(field, "is_any_of", value(vec![]))], &rows)
                .is_empty()
        );
        let all = search.apply_filters(&[clause(field, "is_none_of", value(vec![]))], &rows);
        assert_eq!(all.len(), rows.len());
        for (actual, expected) in all.iter().zip(&rows) {
            assert!(std::ptr::eq(*actual, expected));
        }
    }
    assert_eq!(rows[0].tags, ["active", "other"]);
    assert_eq!(filters[0].operator, "is");
}

#[derive(Default)]
struct Probe {
    name: RefCell<Option<&'static str>>,
    config: RefCell<Option<Rc<PowerSearchConfig>>>,
}

fn hook_only_caller_markup(probe: Rc<Probe>) -> Element {
    let definitions = use_hook(|| vec![definition("tags", PowerSearchFieldType::StringList)]);
    let search = use_power_search_config(&definitions, *probe.name.borrow());
    probe.config.replace(Some(search.config));
    rsx! { span { "Caller-owned content" } }
}

fn caller_markup() -> Element {
    rsx! { span { "Caller-owned content" } }
}

#[test]
fn default_name_is_memoized_and_hook_adds_no_rendered_ui() {
    let probe = Rc::new(Probe::default());
    let mut dom = VirtualDom::new_with_props(hook_only_caller_markup, Rc::clone(&probe));
    dom.rebuild_in_place();
    let config = || {
        probe
            .config
            .borrow()
            .clone()
            .expect("hook published config")
    };
    let first = config();
    assert_eq!(first.name, "PowerSearchConfig");

    let mut baseline = VirtualDom::new(caller_markup);
    baseline.rebuild_in_place();
    assert_eq!(render(&dom), render(&baseline));

    probe.name.replace(Some("PowerSearchConfig"));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(Rc::ptr_eq(&first, &config()));
    assert_eq!(render(&dom), render(&baseline));

    probe.name.replace(Some(""));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert_eq!(config().name, "");
    assert!(!Rc::ptr_eq(&first, &config()));
}
