/// How tabs share the available inline space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabListLayout {
    /// Each tab retains its intrinsic width.
    #[default]
    Hug,
    /// Tabs grow equally to fill the available space, without clipping labels.
    Fill,
}

impl From<&str> for TabListLayout {
    /// Accepts `hug` and `fill`; unrecognized strings use `hug`.
    fn from(value: &str) -> Self {
        match value {
            "fill" => Self::Fill,
            _ => Self::Hug,
        }
    }
}

/// How a tab strip handles content wider than its viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabListOverflow {
    /// Use the default strategy, currently horizontal scrolling.
    #[default]
    Auto,
    /// Use horizontal scrolling with edge fades and pointer paging buttons.
    Scroll,
    /// Let the strip spill without scrolling, fades, or paging buttons.
    Visible,
}

impl From<&str> for TabListOverflow {
    /// Accepts `auto`, `scroll`, and `visible`; unrecognized strings use `auto`.
    fn from(value: &str) -> Self {
        match value {
            "scroll" => Self::Scroll,
            "visible" => Self::Visible,
            _ => Self::Auto,
        }
    }
}
