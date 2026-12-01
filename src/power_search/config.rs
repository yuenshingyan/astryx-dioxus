use dioxus::prelude::*;

use super::PowerSearchChoice;
use super::date_zone::{PowerSearchDateContext, describe_relative_key};
use crate::i18n::use_message;

/// Named fields and an optional field for free-text submission.
#[derive(Clone, PartialEq)]
pub struct PowerSearchConfig {
    pub name: String,
    pub fields: Vec<PowerSearchConfiguredField>,
    pub content_search_field_key: Option<String>,
}

/// A field in a controlled Power Search configuration.
#[derive(Clone, PartialEq)]
pub struct PowerSearchConfiguredField {
    pub key: String,
    pub label: String,
    pub default_operator: Option<String>,
    pub operators: Vec<PowerSearchConfiguredOperator>,
}

impl PowerSearchConfiguredField {
    pub(super) fn default_operator(&self) -> Option<&PowerSearchConfiguredOperator> {
        self.default_operator
            .as_ref()
            .and_then(|key| self.operators.iter().find(|operator| &operator.key == key))
            .or_else(|| self.operators.first())
    }
}

/// An operator with exactly one display label source.
#[derive(Clone, PartialEq)]
pub struct PowerSearchConfiguredOperator {
    pub key: String,
    pub label: PowerSearchOperatorLabel,
    pub kind: PowerSearchEditorKind,
}

/// Caller-localized text or a key in the active translation catalog.
#[derive(Clone, PartialEq, Eq)]
pub enum PowerSearchOperatorLabel {
    Text(String),
    I18nKey(String),
}

impl PowerSearchOperatorLabel {
    pub(super) fn resolve(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::I18nKey(key) => use_message(key, key),
        }
    }
}

/// An entity stores the caller's identity and display data, not its option index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerSearchEntity {
    pub id: String,
    pub label: String,
    pub photo: Option<String>,
}

/// Local string suggestions. Without a source, string editing is plain text.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct PowerSearchStringSource {
    pub suggestions: Vec<String>,
    pub is_arbitrary_string_allowed: bool,
}

/// Inclusive bounds and an optional display-only unit.
#[derive(Clone, PartialEq)]
pub struct PowerSearchNumberOptions<T> {
    pub min: Option<T>,
    pub max: Option<T>,
    pub units: Option<String>,
}

impl<T> Default for PowerSearchNumberOptions<T> {
    fn default() -> Self {
        Self {
            min: None,
            max: None,
            units: None,
        }
    }
}

impl<T: PartialOrd> PowerSearchNumberOptions<T> {
    pub(super) fn allows(&self, value: T) -> bool {
        self.min.as_ref().is_none_or(|min| &value >= min)
            && self.max.as_ref().is_none_or(|max| &value <= max)
    }
}

/// Props for an application-owned custom editor. Committed values are serialized strings.
#[derive(Clone, PartialEq)]
pub struct PowerSearchCustomEditorProps {
    pub value: Option<String>,
    pub on_change: EventHandler<Option<String>>,
    pub is_disabled: bool,
    pub placeholder: String,
}

/// Unit for a relative endpoint. Positive offsets refer to the past.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerSearchRelativeUnit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl PowerSearchRelativeUnit {
    pub(super) fn seconds(self) -> i64 {
        match self {
            Self::Second => 1,
            Self::Minute => 60,
            Self::Hour => 3_600,
            Self::Day => 86_400,
            Self::Week => 604_800,
            Self::Month => 2_592_000,
            Self::Year => 31_536_000,
        }
    }
}

/// The stored endpoint, retained as-is until the user changes the range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowerSearchRangePart {
    Now,
    Absolute {
        unix_seconds: i64,
    },
    Relative {
        back_value: i64,
        unit: PowerSearchRelativeUnit,
        anchor_key: Option<String>,
    },
}

impl PowerSearchRangePart {
    pub(super) fn resolve(&self, now: i64) -> i64 {
        match self {
            Self::Now => now,
            Self::Absolute { unix_seconds } => *unix_seconds,
            Self::Relative {
                back_value, unit, ..
            } => now.saturating_sub(back_value.saturating_mul(unit.seconds())),
        }
    }
}

/// A range preserves the caller's exact start and end discriminants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerSearchDateRange {
    pub start: PowerSearchRangePart,
    pub end: PowerSearchRangePart,
}

/// A caller-labelled range preset, which may contain absolute or relative endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerSearchDateRangePreset {
    pub label: String,
    pub value: PowerSearchDateRange,
}

/// Local editors available in the configured field.
#[derive(Clone, PartialEq)]
pub enum PowerSearchEditorKind {
    Empty,
    String(Option<PowerSearchStringSource>),
    StringList(Option<PowerSearchStringSource>),
    /// A string list with caller-defined regex separators and optional sorting.
    StringListWithTokenization {
        source: Option<PowerSearchStringSource>,
        paste_regex: Option<String>,
        should_sort: bool,
    },
    Integer(PowerSearchNumberOptions<i64>),
    Float(PowerSearchNumberOptions<f64>),
    Time {
        min: Option<String>,
        max: Option<String>,
    },
    /// An unset `is_date_only` selects a calendar day rather than a date-time.
    DateAbsolute {
        is_date_only: Option<bool>,
    },
    /// Each direction is enabled unless explicitly set to false.
    DateRelative {
        is_past_allowed: Option<bool>,
        is_future_allowed: Option<bool>,
    },
    /// Caller-provided calendar intervals and named relative ranges.
    DateRange {
        interval_presets: Vec<PowerSearchDateRangePreset>,
        relative_presets: Vec<PowerSearchChoice>,
    },
    Enum(Vec<PowerSearchChoice>),
    EnumList(Vec<PowerSearchChoice>),
    EntityList {
        entities: Vec<PowerSearchEntity>,
        is_arbitrary_string_allowed: bool,
        render_item: Option<Callback<PowerSearchEntity, Element>>,
    },
    /// An entity list with caller-defined regex separators and optional label sorting.
    EntityListWithTokenization {
        entities: Vec<PowerSearchEntity>,
        is_arbitrary_string_allowed: bool,
        render_item: Option<Callback<PowerSearchEntity, Element>>,
        paste_regex: Option<String>,
        should_sort: bool,
    },
    Custom {
        editor: Callback<PowerSearchCustomEditorProps, Element>,
        get_string: Callback<String, String>,
    },
    /// A tree of filters using the fields in the same configuration.
    Nested,
}

/// Stored filter data, independent of how an editor is presented.
#[derive(Clone, Debug, PartialEq)]
pub enum PowerSearchFilterValue {
    Empty,
    String(String),
    StringList(Vec<String>),
    Integer(i64),
    Float(f64),
    Time(String),
    DateAbsolute { unix_seconds: i64 },
    DateRelative(String),
    DateRange(PowerSearchDateRange),
    Enum(String),
    EnumList(Vec<String>),
    EntityList(Vec<PowerSearchEntity>),
    Custom(String),
    Nested(Vec<PowerSearchClause>),
}

impl PowerSearchEditorKind {
    pub(super) fn matches_value(&self, value: &PowerSearchFilterValue) -> bool {
        matches!(
            (self, value),
            (Self::Empty, PowerSearchFilterValue::Empty)
                | (Self::String(_), PowerSearchFilterValue::String(_))
                | (
                    Self::StringList(_) | Self::StringListWithTokenization { .. },
                    PowerSearchFilterValue::StringList(_)
                )
                | (Self::Integer(_), PowerSearchFilterValue::Integer(_))
                | (Self::Float(_), PowerSearchFilterValue::Float(_))
                | (Self::Time { .. }, PowerSearchFilterValue::Time(_))
                | (
                    Self::DateAbsolute { .. },
                    PowerSearchFilterValue::DateAbsolute { .. }
                )
                | (
                    Self::DateRelative { .. },
                    PowerSearchFilterValue::DateRelative(_)
                )
                | (Self::DateRange { .. }, PowerSearchFilterValue::DateRange(_))
                | (Self::Enum(_), PowerSearchFilterValue::Enum(_))
                | (Self::EnumList(_), PowerSearchFilterValue::EnumList(_))
                | (
                    Self::EntityList { .. } | Self::EntityListWithTokenization { .. },
                    PowerSearchFilterValue::EntityList(_)
                )
                | (Self::Custom { .. }, PowerSearchFilterValue::Custom(_))
                | (Self::Nested, PowerSearchFilterValue::Nested(_))
        )
    }
}

/// A caller-owned clause for the configured field.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerSearchClause {
    pub field: String,
    pub operator: String,
    pub value: PowerSearchFilterValue,
    pub is_read_only: bool,
}

/// The operation that produced a controlled snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerSearchChangeType {
    Add,
    Edit,
    Remove,
}

/// The resulting snapshot and affected index at the time of the operation.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerSearchChange {
    pub filters: Vec<PowerSearchClause>,
    pub change_type: PowerSearchChangeType,
    pub index: usize,
}

pub(super) fn describe_filter(
    filter: &PowerSearchClause,
    config: &PowerSearchConfig,
    max_length: usize,
    date_context: &PowerSearchDateContext,
) -> String {
    let field = config.fields.iter().find(|field| field.key == filter.field);
    let operator =
        field.and_then(|field| field.operators.iter().find(|op| op.key == filter.operator));
    let kind = operator.map(|operator| &operator.kind);
    let choice_label = |value: &str| {
        if let Some(PowerSearchEditorKind::Enum(choices) | PowerSearchEditorKind::EnumList(choices)) =
            kind
            && let Some(choice) = choices.iter().find(|choice| choice.value == value)
        {
            return choice.label.clone();
        }
        value.to_owned()
    };
    let value = match &filter.value {
        PowerSearchFilterValue::Empty => String::new(),
        PowerSearchFilterValue::String(value) | PowerSearchFilterValue::Time(value) => {
            value.clone()
        }
        PowerSearchFilterValue::Enum(value) => choice_label(value),
        PowerSearchFilterValue::EnumList(values) => values
            .iter()
            .map(|value| choice_label(value))
            .collect::<Vec<_>>()
            .join(", "),
        PowerSearchFilterValue::StringList(values) => values.join(", "),
        PowerSearchFilterValue::EntityList(values) => values
            .iter()
            .map(|value| value.label.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        PowerSearchFilterValue::DateAbsolute { unix_seconds } => {
            let is_date_only = !matches!(
                kind,
                Some(PowerSearchEditorKind::DateAbsolute {
                    is_date_only: Some(false)
                })
            );
            date_context.describe(*unix_seconds, is_date_only)
        }
        PowerSearchFilterValue::DateRelative(value) => describe_relative_key(value),
        PowerSearchFilterValue::DateRange(range) => date_context.describe_range(range),
        PowerSearchFilterValue::Nested(filters) => format!("{} filters", filters.len()),
        PowerSearchFilterValue::Integer(value) => value.to_string(),
        PowerSearchFilterValue::Float(value) => value.to_string(),
        PowerSearchFilterValue::Custom(value) => match kind {
            Some(PowerSearchEditorKind::Custom { get_string, .. }) => {
                get_string.call(value.clone())
            }
            _ => value.clone(),
        },
    };
    let value = if value.chars().count() > max_length {
        let prefix = value
            .chars()
            .take(max_length.saturating_sub(1))
            .collect::<String>();
        if max_length == 0 {
            String::new()
        } else {
            format!("{prefix}…")
        }
    } else {
        value
    };
    let field = field.map_or(filter.field.as_str(), |field| field.label.as_str());
    let operator = operator.map_or_else(|| filter.operator.clone(), |op| op.label.resolve());
    if value.is_empty() {
        format!("{field} {operator}")
    } else {
        format!("{field} {operator} {value}")
    }
}
