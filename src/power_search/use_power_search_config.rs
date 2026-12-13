use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::use_hook;

use super::PowerSearchChoice;
use super::config::{
    PowerSearchClause, PowerSearchConfig, PowerSearchConfiguredField,
    PowerSearchConfiguredOperator, PowerSearchEditorKind, PowerSearchFilterValue,
    PowerSearchNumberOptions, PowerSearchOperatorLabel,
};
use super::date_zone::now_seconds;

const DEFAULT_CONFIG_NAME: &str = "PowerSearchConfig";
const ENUM_OPERATORS: &[(&str, &str)] = &[("is", "is"), ("is_not", "is not")];
const LIST_OPERATORS: &[(&str, &str)] = &[("is_any_of", "is any of"), ("is_none_of", "is none of")];

/// A field key, an optional display label (defaults to the key), and its data type.
#[derive(Clone, PartialEq, Eq)]
pub struct PowerSearchFieldDefinition {
    /// Application-owned field key used by row projections and filter clauses.
    pub key: String,
    /// Display label; `None` uses the field key verbatim.
    pub label: Option<String>,
    /// Value and editor family for the generated operators.
    pub field_type: PowerSearchFieldType,
}

/// Data types supported by the Power Search config generator.
#[derive(Clone, PartialEq, Eq)]
pub enum PowerSearchFieldType {
    /// Case-insensitive text comparisons.
    String,
    /// Finite numeric comparisons.
    Number,
    /// Value-less true/false predicates.
    Boolean,
    /// Whole Unix-second date comparisons.
    Date,
    /// A single consumer-defined value.
    Enum {
        /// Stored values and display labels supplied by the application.
        enum_values: Vec<PowerSearchChoice>,
    },
    /// A list of consumer-defined values.
    EnumList {
        /// Stored values and display labels supplied by the application.
        enum_values: Vec<PowerSearchChoice>,
    },
    /// Membership predicates over application-owned strings.
    StringList,
}

/// A row field projected for filtering. Dates are whole Unix seconds; enum values
/// are stored keys, not display labels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PowerSearchRowValue<'a> {
    /// Borrowed text.
    String(&'a str),
    /// A numeric value; nonfinite values do not match.
    Number(f64),
    /// A true/false value, not JavaScript truthiness.
    Boolean(bool),
    /// Whole Unix seconds.
    Date(i64),
    /// A stored enum key, not its display label.
    Enum(&'a str),
    /// Borrowed stored enum keys.
    EnumList(&'a [String]),
    /// Borrowed application-owned strings.
    StringList(&'a [String]),
}

/// Projects an application-owned row onto the keys in a generated configuration.
pub trait PowerSearchRow {
    /// Returns `None` for a missing field.
    fn power_search_value(&self, key: &str) -> Option<PowerSearchRowValue<'_>>;
}

/// A generated configuration and its client-side row filter.
#[derive(Clone)]
pub struct UsePowerSearchConfig {
    /// Shared configuration. Clone the underlying value to pass it to `PowerSearchWithConfig`.
    pub config: Rc<PowerSearchConfig>,
}

impl UsePowerSearchConfig {
    /// Borrow the rows that match every clause, in input order. An empty filter list
    /// returns all rows. Unknown clauses or missing and incompatible values do not match.
    pub fn apply_filters<'a, T: PowerSearchRow>(
        &self,
        filters: &[PowerSearchClause],
        rows: &'a [T],
    ) -> Vec<&'a T> {
        filter_rows(&self.config, filters, rows, |row, filter, now| {
            row.power_search_value(&filter.field)
                .is_some_and(|value| matches_filter(value, filter, now))
        })
    }
}

/// Build a Power Search configuration and row filter outside a Dioxus component.
/// Omit the name to use `PowerSearchConfig`.
pub fn create_power_search_config(
    definitions: &[PowerSearchFieldDefinition],
    config_name: Option<&str>,
) -> UsePowerSearchConfig {
    UsePowerSearchConfig {
        config: Rc::new(PowerSearchConfig::for_table(
            config_name.unwrap_or(DEFAULT_CONFIG_NAME),
            definitions.iter().map(build_field),
        )),
    }
}

/// Memoize the generated configuration by field definitions and name. Keep the
/// definitions outside the component or initialize owned definitions with `use_hook`.
/// Call during component render; use [`create_power_search_config`] elsewhere.
pub fn use_power_search_config(
    definitions: &[PowerSearchFieldDefinition],
    config_name: Option<&str>,
) -> UsePowerSearchConfig {
    let name = config_name.unwrap_or(DEFAULT_CONFIG_NAME);
    let cache = use_hook(|| {
        Rc::new(RefCell::new((
            definitions.to_vec(),
            create_power_search_config(definitions, Some(name)),
        )))
    });
    let mut cached = cache.borrow_mut();
    if cached.1.config.name != name || cached.0.as_slice() != definitions {
        *cached = (
            definitions.to_vec(),
            create_power_search_config(definitions, Some(name)),
        );
    }
    cached.1.clone()
}

fn build_field(definition: &PowerSearchFieldDefinition) -> PowerSearchConfiguredField {
    let key = &definition.key;
    let label = definition.label.as_deref().unwrap_or(key);
    match &definition.field_type {
        PowerSearchFieldType::String => PowerSearchConfiguredField::table_text(key, label),
        PowerSearchFieldType::Number => PowerSearchConfiguredField::table_number(key, label),
        PowerSearchFieldType::Date => PowerSearchConfiguredField::table_date(key, label),
        PowerSearchFieldType::Boolean => same_editor(
            key,
            label,
            "is_true",
            PowerSearchEditorKind::Empty,
            &[("is_true", "is true"), ("is_false", "is false")],
        ),
        PowerSearchFieldType::Enum { enum_values } => same_editor(
            key,
            label,
            "is",
            PowerSearchEditorKind::Enum(enum_values.clone()),
            ENUM_OPERATORS,
        ),
        PowerSearchFieldType::EnumList { enum_values } => same_editor(
            key,
            label,
            "is_any_of",
            PowerSearchEditorKind::EnumList(enum_values.clone()),
            LIST_OPERATORS,
        ),
        PowerSearchFieldType::StringList => same_editor(
            key,
            label,
            "is_any_of",
            PowerSearchEditorKind::StringList(None),
            LIST_OPERATORS,
        ),
    }
}

impl PowerSearchConfiguredField {
    /// Generate the standard text operators for a table field.
    pub fn table_text(key: &str, label: &str) -> Self {
        same_editor(
            key,
            label,
            "contains",
            PowerSearchEditorKind::String(None),
            &[
                ("contains", "contains"),
                ("not_contains", "does not contain"),
                ("starts_with", "starts with"),
                ("not_starts_with", "does not start with"),
                ("ends_with", "ends with"),
                ("not_ends_with", "does not end with"),
                ("is", "is"),
                ("is_not", "is not"),
            ],
        )
    }

    /// Generate numeric comparison operators for a table field.
    pub fn table_number(key: &str, label: &str) -> Self {
        same_editor(
            key,
            label,
            "equals",
            PowerSearchEditorKind::Float(PowerSearchNumberOptions::default()),
            &[
                ("equals", "equals"),
                ("not_equals", "does not equal"),
                ("greater_than", "greater than"),
                ("less_than", "less than"),
                ("greater_than_or_equal", "greater than or equal"),
                ("less_than_or_equal", "less than or equal"),
            ],
        )
    }

    /// Generate exact and membership comparisons against caller-provided enum values.
    pub fn table_enum(key: &str, label: &str, choices: Vec<PowerSearchChoice>) -> Self {
        let mut enum_field = same_editor(
            key,
            label,
            "is",
            PowerSearchEditorKind::Enum(choices.clone()),
            ENUM_OPERATORS,
        );
        enum_field.operators.extend(operators_for(
            PowerSearchEditorKind::EnumList(choices),
            LIST_OPERATORS,
        ));
        enum_field
    }

    /// Generate day and range comparisons for Unix-second dates.
    pub fn table_date(key: &str, label: &str) -> Self {
        field(
            key,
            label,
            "after",
            vec![
                operator(
                    "before",
                    "before",
                    PowerSearchEditorKind::DateAbsolute { is_date_only: None },
                ),
                operator(
                    "after",
                    "after",
                    PowerSearchEditorKind::DateAbsolute { is_date_only: None },
                ),
                operator(
                    "between",
                    "between",
                    PowerSearchEditorKind::DateRange {
                        interval_presets: Vec::new(),
                        relative_presets: Vec::new(),
                    },
                ),
            ],
        )
    }
}

impl PowerSearchConfig {
    /// Compose a client-side filtering configuration from generated table fields.
    pub fn for_table(
        name: &str,
        fields: impl IntoIterator<Item = PowerSearchConfiguredField>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            fields: fields.into_iter().collect(),
            content_search_field_key: None,
        }
    }

    /// Apply all configured clauses with AND semantics without taking ownership of the rows.
    /// `read` projects a row's typed field value; missing or incompatible fields do not match.
    pub fn apply_filters<'a, T>(
        &self,
        filters: &[PowerSearchClause],
        rows: &'a [T],
        read: impl Fn(&T, &str) -> Option<PowerSearchFilterValue>,
    ) -> Vec<&'a T> {
        filter_rows(self, filters, rows, |row, filter, now| {
            read(row, &filter.field).is_some_and(|value| {
                table_row_value(&value).is_some_and(|actual| matches_filter(actual, filter, now))
            })
        })
    }
}

fn filter_rows<'a, T>(
    config: &PowerSearchConfig,
    filters: &[PowerSearchClause],
    rows: &'a [T],
    matches: impl Fn(&T, &PowerSearchClause, i64) -> bool,
) -> Vec<&'a T> {
    if filters.is_empty() {
        return rows.iter().collect();
    }
    if !filters.iter().all(|filter| {
        config
            .fields
            .iter()
            .find(|field| field.key == filter.field)
            .and_then(|field| field.operators.iter().find(|op| op.key == filter.operator))
            .is_some_and(|op| op.kind.matches_value(&filter.value))
    }) {
        return Vec::new();
    }
    let now = now_seconds();
    rows.iter()
        .filter(|row| filters.iter().all(|filter| matches(row, filter, now)))
        .collect()
}

fn table_row_value(value: &PowerSearchFilterValue) -> Option<PowerSearchRowValue<'_>> {
    Some(match value {
        PowerSearchFilterValue::String(value) => PowerSearchRowValue::String(value),
        PowerSearchFilterValue::Float(value) => PowerSearchRowValue::Number(*value),
        PowerSearchFilterValue::DateAbsolute { unix_seconds } => {
            PowerSearchRowValue::Date(*unix_seconds)
        }
        PowerSearchFilterValue::Enum(value) => PowerSearchRowValue::Enum(value),
        _ => return None,
    })
}

fn same_editor(
    key: &str,
    label: &str,
    default_operator: &str,
    kind: PowerSearchEditorKind,
    operators: &[(&str, &str)],
) -> PowerSearchConfiguredField {
    field(
        key,
        label,
        default_operator,
        operators_for(kind, operators).collect(),
    )
}

fn operators_for(
    kind: PowerSearchEditorKind,
    operators: &[(&str, &str)],
) -> impl Iterator<Item = PowerSearchConfiguredOperator> {
    operators
        .iter()
        .map(move |(key, label)| operator(key, label, kind.clone()))
}

fn field(
    key: &str,
    label: &str,
    default_operator: &str,
    operators: Vec<PowerSearchConfiguredOperator>,
) -> PowerSearchConfiguredField {
    PowerSearchConfiguredField {
        key: key.into(),
        label: label.into(),
        default_operator: Some(default_operator.into()),
        operators,
    }
}

fn operator(key: &str, label: &str, kind: PowerSearchEditorKind) -> PowerSearchConfiguredOperator {
    PowerSearchConfiguredOperator {
        key: key.into(),
        label: PowerSearchOperatorLabel::Text(label.into()),
        kind,
    }
}

fn matches_filter(actual: PowerSearchRowValue<'_>, filter: &PowerSearchClause, now: i64) -> bool {
    let op = filter.operator.as_str();
    match (actual, &filter.value) {
        (PowerSearchRowValue::String(actual), PowerSearchFilterValue::String(expected)) => {
            let actual = actual.to_lowercase();
            let expected = expected.to_lowercase();
            match op {
                "contains" => actual.contains(&expected),
                "not_contains" => !actual.contains(&expected),
                "starts_with" => actual.starts_with(&expected),
                "not_starts_with" => !actual.starts_with(&expected),
                "ends_with" => actual.ends_with(&expected),
                "not_ends_with" => !actual.ends_with(&expected),
                "is" => actual == expected,
                "is_not" => actual != expected,
                _ => false,
            }
        }
        (PowerSearchRowValue::Number(actual), PowerSearchFilterValue::Float(expected))
            if actual.is_finite() && expected.is_finite() =>
        {
            match op {
                "equals" => actual == *expected,
                "not_equals" => actual != *expected,
                "greater_than" => actual > *expected,
                "less_than" => actual < *expected,
                "greater_than_or_equal" => actual >= *expected,
                "less_than_or_equal" => actual <= *expected,
                _ => false,
            }
        }
        (PowerSearchRowValue::Boolean(actual), PowerSearchFilterValue::Empty) => match op {
            "is_true" => actual,
            "is_false" => !actual,
            _ => false,
        },
        (PowerSearchRowValue::Enum(actual), PowerSearchFilterValue::Enum(expected)) => match op {
            "is" => actual == expected.as_str(),
            "is_not" => actual != expected.as_str(),
            _ => false,
        },
        (PowerSearchRowValue::Enum(actual), PowerSearchFilterValue::EnumList(expected)) => {
            matches_membership(op, expected.iter().any(|value| value.as_str() == actual))
        }
        (PowerSearchRowValue::EnumList(actual), PowerSearchFilterValue::EnumList(expected))
        | (PowerSearchRowValue::StringList(actual), PowerSearchFilterValue::StringList(expected)) => {
            matches_membership(op, actual.iter().any(|value| expected.contains(value)))
        }
        (
            PowerSearchRowValue::Date(actual),
            PowerSearchFilterValue::DateAbsolute { unix_seconds },
        ) => match op {
            "before" => actual < *unix_seconds,
            "after" => actual > *unix_seconds,
            _ => false,
        },
        (PowerSearchRowValue::Date(actual), PowerSearchFilterValue::DateRange(range))
            if op == "between" =>
        {
            (range.start.resolve(now)..=range.end.resolve(now)).contains(&actual)
        }
        _ => false,
    }
}

fn matches_membership(operator: &str, has_overlap: bool) -> bool {
    match operator {
        "is_any_of" => has_overlap,
        "is_none_of" => !has_overlap,
        _ => false,
    }
}
