/// Native label hint for the Return key; does not change the key's action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterKeyHint {
    Enter,
    Done,
    Go,
    Next,
    Previous,
    Search,
    Send,
}

impl EnterKeyHint {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Done => "done",
            Self::Go => "go",
            Self::Next => "next",
            Self::Previous => "previous",
            Self::Search => "search",
            Self::Send => "send",
        }
    }
}

/// Native touch keyboard hint; does not restrict accepted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    None,
    Text,
    Tel,
    Url,
    Email,
    Numeric,
    Decimal,
    Search,
}

impl InputMode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Text => "text",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Email => "email",
            Self::Numeric => "numeric",
            Self::Decimal => "decimal",
            Self::Search => "search",
        }
    }
}

/// Native capitalization hint, including the HTML aliases for off and sentences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoCapitalize {
    Off,
    None,
    On,
    Sentences,
    Words,
    Characters,
}

impl AutoCapitalize {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::None => "none",
            Self::On => "on",
            Self::Sentences => "sentences",
            Self::Words => "words",
            Self::Characters => "characters",
        }
    }
}

pub(crate) fn autocorrect_attribute(has_auto_correct: bool) -> &'static str {
    if has_auto_correct { "on" } else { "off" }
}
