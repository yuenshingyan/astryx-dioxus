use dioxus::prelude::*;

use super::SideNavControlledCollapsible;

/// Options shared by a navigation rail and its external collapse button.
#[derive(Clone, Default, PartialEq)]
pub struct SideNavCollapsibleConfig {
    /// Initial state when the rail manages collapse (default: expanded).
    pub default_is_collapsed: Option<bool>,
    /// Caller-owned state; pair with `on_collapsed_change` for external buttons.
    pub is_collapsed: Option<bool>,
    /// Receives requests to change the state.
    pub on_collapsed_change: Option<EventHandler<bool>>,
    /// Whether to render the rail's built-in button (default: true).
    pub has_button: Option<bool>,
    /// Overrides the built-in button's state-specific accessible name.
    pub button_label: Option<String>,
}

impl SideNavCollapsibleConfig {
    pub(super) fn controlled_binding(&self) -> Option<SideNavControlledCollapsible> {
        Some(SideNavControlledCollapsible {
            is_collapsed: self.is_collapsed?,
            on_collapsed_change: self.on_collapsed_change?,
        })
    }
}

impl From<SideNavControlledCollapsible> for SideNavCollapsibleConfig {
    fn from(state: SideNavControlledCollapsible) -> Self {
        Self {
            is_collapsed: Some(state.is_collapsed),
            on_collapsed_change: Some(state.on_collapsed_change),
            ..Self::default()
        }
    }
}

// Dioxus's optional prop setter converts directly to Option; it does not chain From impls.
impl From<SideNavControlledCollapsible> for Option<SideNavCollapsibleConfig> {
    fn from(state: SideNavControlledCollapsible) -> Self {
        Some(state.into())
    }
}

/// Collapse behavior of a SideNav rail.
#[derive(Clone, Default, PartialEq)]
pub enum SideNavCollapsible {
    /// A fixed rail with no collapse button.
    #[default]
    Disabled,
    /// Uncontrolled collapse with a built-in toggle.
    Enabled,
    /// Configured or caller-controlled collapse.
    Config(SideNavCollapsibleConfig),
}

impl From<bool> for SideNavCollapsible {
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

impl From<SideNavCollapsibleConfig> for SideNavCollapsible {
    fn from(config: SideNavCollapsibleConfig) -> Self {
        Self::Config(config)
    }
}

impl From<SideNavControlledCollapsible> for SideNavCollapsible {
    fn from(state: SideNavControlledCollapsible) -> Self {
        Self::Config(state.into())
    }
}

/// Binding stored in the deprecated `handle_ref` signal.
pub type SideNavCollapseHandle = SideNavControlledCollapsible;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct SideNavCollapseContext(pub(super) Option<SideNavControlledCollapsible>);

pub(super) fn use_side_nav_collapse() -> Option<SideNavControlledCollapsible> {
    try_consume_context::<Signal<SideNavCollapseContext>>().and_then(|state| state().0)
}
