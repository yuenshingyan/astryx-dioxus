use super::PowerSearchChoice;
use super::config::{
    PowerSearchClause, PowerSearchConfig, PowerSearchConfiguredField,
    PowerSearchConfiguredOperator, PowerSearchEditorKind, PowerSearchFilterValue,
    PowerSearchNumberOptions, PowerSearchOperatorLabel,
};
use super::date_zone::now_seconds;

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
        field(
            key,
            label,
            "is",
            vec![
                operator("is", "is", PowerSearchEditorKind::Enum(choices.clone())),
                operator(
                    "is_not",
                    "is not",
                    PowerSearchEditorKind::Enum(choices.clone()),
                ),
                operator(
                    "is_any_of",
                    "is any of",
                    PowerSearchEditorKind::EnumList(choices.clone()),
                ),
                operator(
                    "is_none_of",
                    "is none of",
                    PowerSearchEditorKind::EnumList(choices),
                ),
            ],
        )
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
        let clauses = filters
            .iter()
            .map(|filter| {
                let field = self.fields.iter().find(|field| field.key == filter.field)?;
                let op = field
                    .operators
                    .iter()
                    .find(|op| op.key == filter.operator)?;
                op.kind.matches_value(&filter.value).then_some(filter)
            })
            .collect::<Option<Vec<_>>>();
        let Some(clauses) = clauses else {
            return Vec::new();
        };
        let now = now_seconds();
        rows.iter()
            .filter(|row| {
                clauses.iter().all(|filter| {
                    read(row, &filter.field).is_some_and(|value| matches_filter(value, filter, now))
                })
            })
            .collect()
    }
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
        operators
            .iter()
            .map(|(key, label)| operator(key, label, kind.clone()))
            .collect(),
    )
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

fn matches_filter(actual: PowerSearchFilterValue, filter: &PowerSearchClause, now: i64) -> bool {
    let op = filter.operator.as_str();
    match (actual, &filter.value) {
        (PowerSearchFilterValue::String(actual), PowerSearchFilterValue::String(expected)) => {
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
        (PowerSearchFilterValue::Float(actual), PowerSearchFilterValue::Float(expected))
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
        (PowerSearchFilterValue::Enum(actual), PowerSearchFilterValue::Enum(expected)) => {
            match op {
                "is" => &actual == expected,
                "is_not" => &actual != expected,
                _ => false,
            }
        }
        (PowerSearchFilterValue::Enum(actual), PowerSearchFilterValue::EnumList(expected)) => {
            match op {
                "is_any_of" => expected.contains(&actual),
                "is_none_of" => !expected.contains(&actual),
                _ => false,
            }
        }
        (
            PowerSearchFilterValue::DateAbsolute {
                unix_seconds: actual,
            },
            PowerSearchFilterValue::DateAbsolute {
                unix_seconds: expected,
            },
        ) => match op {
            "before" => actual < *expected,
            "after" => actual > *expected,
            _ => false,
        },
        (
            PowerSearchFilterValue::DateAbsolute {
                unix_seconds: actual,
            },
            PowerSearchFilterValue::DateRange(range),
        ) if op == "between" => {
            (range.start.resolve(now)..=range.end.resolve(now)).contains(&actual)
        }
        _ => false,
    }
}
