// Adapted from Astryx hooks/useInteractiveRole.ts. See THIRD_PARTY_NOTICES.md.

use crate::interactive_role_context::use_interactive_role_context;

/// The element role resolved from destination, handler, then the nearest owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractiveRole {
    /// Navigation through a native anchor or an anchor-backed link renderer.
    Link,
    /// Native button interaction.
    Button,
    /// Noninteractive content, such as a `span` or `div`.
    Inert,
}

/// Resolve what a polymorphic component should render (for example, a Token).
///
/// Pass whether the destination and click handler are present, and pass `false`
/// for `is_disabled` by default. An enabled destination wins, then a click
/// handler, then the nearest trigger context (such as a Popover), then inert.
///
/// Disabling the input skips the local destination, not the handler or the
/// inherited role. The hook only chooses semantics; callers own disabled
/// interaction and must not attach a disabled destination. Use a real anchor
/// for enabled navigation to preserve native keyboard and middle-click behavior.
pub fn use_interactive_role(
    has_href: bool,
    has_onclick: bool,
    is_disabled: bool,
) -> InteractiveRole {
    let inherited = use_interactive_role_context();
    if has_href && !is_disabled {
        return InteractiveRole::Link;
    }
    if has_onclick {
        return InteractiveRole::Button;
    }
    inherited.unwrap_or(InteractiveRole::Inert)
}
