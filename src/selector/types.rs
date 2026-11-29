use dioxus::prelude::*;

use super::SelectorChoice;

/// Paint of the selector trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorVariant {
    /// Bordered form control.
    #[default]
    Input,
    /// Neutral filled control.
    Secondary,
    /// Transparent control for toolbars and filter bars.
    Ghost,
}

impl SelectorVariant {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
        }
    }
}

/// Placement of the validation message; attached is only used for `Input`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorStatusVariant {
    /// Attached for input and detached for other variants.
    #[default]
    Auto,
    /// Join the message to the bordered trigger.
    Attached,
    /// Render an independent message below the control.
    Detached,
    /// Reveal the description on hover or focus.
    Tooltip,
}

/// Logical edge for the selected option's checkmark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorIndicatorPosition {
    Start,
    #[default]
    End,
}

/// Surface through which options are presented.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorPresentation {
    #[default]
    Popover,
    BottomSheet,
    /// Use a modal sheet on a compact coarse-pointer viewport.
    Adaptive,
}

/// Data used for both the option row and the selected value. Labels remain
/// plain text for filtering and typeahead even when the renderer is customized.
#[derive(Clone, PartialEq)]
pub struct SelectorOptionData {
    /// Unique nonempty submitted value.
    pub value: String,
    /// Searchable display label.
    pub label: String,
    /// Optional supporting line.
    pub description: Option<String>,
    /// Optional noninteractive leading content.
    pub icon: Option<Element>,
    /// Unavailable for selection.
    pub is_disabled: bool,
}

impl SelectorOptionData {
    /// Create an enabled choice without additional content.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            is_disabled: false,
        }
    }
}

/// An entry in the ordered option list. String entries use the same value and label.
#[derive(Clone, PartialEq)]
pub enum SelectorEntry {
    Option(SelectorOptionData),
    Divider,
    Section {
        title: String,
        options: Vec<SelectorEntry>,
    },
}

impl From<&str> for SelectorEntry {
    fn from(text: &str) -> Self {
        Self::Option(SelectorOptionData::new(text, text))
    }
}

impl From<String> for SelectorEntry {
    fn from(text: String) -> Self {
        Self::Option(SelectorOptionData::new(text.clone(), text))
    }
}

impl From<SelectorOptionData> for SelectorEntry {
    fn from(option: SelectorOptionData) -> Self {
        Self::Option(option)
    }
}

impl From<SelectorChoice> for SelectorEntry {
    fn from(choice: SelectorChoice) -> Self {
        Self::Option(SelectorOptionData {
            is_disabled: choice.is_disabled,
            ..SelectorOptionData::new(choice.value, choice.label)
        })
    }
}
