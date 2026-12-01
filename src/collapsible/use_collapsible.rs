use dioxus::prelude::*;

use super::collapsible_group_context::CollapsibleGroupContext;

/// Whether to expose disclosure controls and how to configure standalone state.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CollapsibleBehavior {
    /// Do not expose disclosure controls.
    #[default]
    Disabled,
    /// Enable disclosure controls, with standalone content initially open.
    Enabled,
    /// Enable disclosure controls with custom standalone state.
    Config(CollapsibleConfig),
}

impl From<bool> for CollapsibleBehavior {
    fn from(is_collapsible: bool) -> Self {
        if is_collapsible {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

/// Standalone state and notification. A value-bound group takes precedence.
#[derive(Clone, Copy, PartialEq)]
pub enum CollapsibleConfig {
    /// The hook owns open state and may notify the caller of changes.
    Uncontrolled {
        /// Initial open state, read only when the hook mounts.
        default_is_open: bool,
        /// Notification after the hook updates its state.
        on_open_change: Option<EventHandler<bool>>,
    },
    /// The caller owns open state and may handle toggle requests.
    Controlled {
        /// Current caller-owned open state.
        is_open: bool,
        /// Request for the opposite open state; the caller may decline it.
        on_open_change: Option<EventHandler<bool>>,
    },
}

/// Options for a headless disclosure. The default is disabled.
#[derive(Clone, Default, PartialEq)]
pub struct UseCollapsibleOptions {
    /// Enable disclosure behavior or configure standalone state.
    pub is_collapsible: CollapsibleBehavior,
    /// A unique identifier among items in the nearest `CollapsibleGroup`.
    /// Without a group, this identifier does not affect state ownership.
    pub value: Option<String>,
}

/// Headless disclosure state and toggle action; no markup or styles are supplied.
#[derive(Clone, Copy)]
pub struct UseCollapsibleReturn {
    /// Whether to offer a disclosure trigger.
    pub is_enabled: bool,
    /// Current open state, independent of whether a trigger is offered.
    pub is_open: bool,
    /// Dispatches to the owner of the open state. Only wire this to controls
    /// when `is_enabled` is true; calling it directly does not check that flag.
    pub toggle: Callback<()>,
}

/// Manage disclosure state for a custom trigger and panel. A `value` inside
/// `CollapsibleGroup` makes the group the sole owner of state and notifications.
/// Otherwise, standalone state is either controlled or owned by the hook.
pub fn use_collapsible(options: UseCollapsibleOptions) -> UseCollapsibleReturn {
    let is_enabled = options.is_collapsible != CollapsibleBehavior::Disabled;
    let (controlled_open, default_is_open, on_open_change) = match options.is_collapsible {
        CollapsibleBehavior::Config(CollapsibleConfig::Controlled {
            is_open,
            on_open_change,
        }) => (Some(is_open), true, on_open_change),
        CollapsibleBehavior::Config(CollapsibleConfig::Uncontrolled {
            default_is_open,
            on_open_change,
        }) => (None, default_is_open, on_open_change),
        CollapsibleBehavior::Disabled | CollapsibleBehavior::Enabled => (None, true, None),
    };
    let group = try_consume_context::<CollapsibleGroupContext>().zip(options.value);
    let mut internal_open = use_signal(|| {
        // A group-bound item has no standalone initial configuration.
        group.is_some() || controlled_open.unwrap_or(default_is_open)
    });
    let (is_open, group_toggle) = if let Some((group, value)) = group {
        let selection = group.0.read();
        (
            selection.open_values.contains(&value),
            Some((selection.toggle, value)),
        )
    } else {
        (
            controlled_open.unwrap_or_else(|| *internal_open.read()),
            None,
        )
    };
    let toggle = use_callback(move |()| {
        if let Some((toggle, value)) = &group_toggle {
            toggle.call(value.clone());
            return;
        }
        let next = !is_open;
        if controlled_open.is_none() {
            internal_open.set(next);
        }
        if let Some(handler) = on_open_change {
            handler.call(next);
        }
    });
    UseCollapsibleReturn {
        is_enabled,
        is_open,
        toggle,
    }
}

// Adapt existing component props without changing their public APIs.
pub(crate) fn use_collapsible_from_props(
    is_open: Option<bool>,
    default_is_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    value: Option<String>,
) -> (bool, impl FnMut()) {
    let config = match is_open {
        Some(is_open) => CollapsibleConfig::Controlled {
            is_open,
            on_open_change,
        },
        None => CollapsibleConfig::Uncontrolled {
            default_is_open,
            on_open_change,
        },
    };
    let disclosure = use_collapsible(UseCollapsibleOptions {
        is_collapsible: CollapsibleBehavior::Config(config),
        value,
    });
    (disclosure.is_open, move || disclosure.toggle.call(()))
}
