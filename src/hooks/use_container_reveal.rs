// Adapted from Meta Astryx hooks/useContainerReveal.ts. See THIRD_PARTY_NOTICES.md.

use std::time::Duration;

/// Whether a container follows hover/focus or is pinned by its caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerRevealState {
    /// Keep revealed children visible without waiting for hover intent.
    Active,
    /// Ignore hover; keyboard focus and coarse primary pointers still reveal.
    Inactive,
}

/// A caller-owned appearance override for one content element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentRevealVisibility {
    /// Keep this content visible independently of its container.
    Shown,
    /// Hide this content until focus enters it.
    Hidden,
}

/// Options read each time [`use_container_reveal`] is called during rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseContainerRevealOptions {
    /// When false both getters return empty props, including for forced states.
    pub is_enabled: bool,
}

impl Default for UseContainerRevealOptions {
    fn default() -> Self {
        Self { is_enabled: true }
    }
}

/// Options for the container's scoped hover/focus trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContainerRevealOptions {
    /// Omit to follow natural hover/focus. This is state, not child appearance.
    pub force_state: Option<ContainerRevealState>,
    /// Pointer dwell before entry; zero is immediate. Focus/touch do not wait.
    /// A duration cannot contain negative or non-finite CSS timing input.
    pub hover_delay: Duration,
}

/// Independent reveal direction, layout reservation and appearance choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContentRevealOptions {
    /// Conceal on hover instead of revealing. Conceal does not remove layout.
    pub is_reveal_inverted: bool,
    /// Use opacity only, preserving the caller's positioning and layout box.
    pub is_layout_preserved: bool,
    /// Omit to follow the container; forced hidden content still yields to focus.
    pub force_visibility: Option<ContentRevealVisibility>,
}

/// Optional attributes to merge with the caller's classes and inline style.
///
/// Bind both fields to the intended element. Empty props mean the hook is inert;
/// they do not erase unrelated caller-authored styles. Keep fixed layout in CSS
/// and bind `style` as an `Option` when options change: merging an omitted dwell
/// declaration into a persistent formatted style string can retain its old value.
/// These classes and private CSS custom properties are implementation details,
/// not styling extension APIs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContainerRevealProps {
    /// Classes implementing the scoped CSS state or content appearance.
    pub class: Option<String>,
    /// Optional pointer dwell declaration; absent for zero dwell or disabled use.
    pub style: Option<String>,
}

/// CSS-only prop getters. Recreate this value on each render to read live options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseContainerReveal {
    is_enabled: bool,
}

impl UseContainerReveal {
    /// Props for the nearest container that owns the content's hover/focus state.
    pub fn get_container_props(self, options: ContainerRevealOptions) -> ContainerRevealProps {
        if !self.is_enabled {
            return ContainerRevealProps::default();
        }
        let class = match options.force_state {
            None => "astryx-container-reveal",
            Some(ContainerRevealState::Active) => {
                "astryx-container-reveal astryx-container-reveal--active"
            }
            Some(ContainerRevealState::Inactive) => {
                "astryx-container-reveal astryx-container-reveal--inactive"
            }
        };
        let style = (!options.hover_delay.is_zero()).then(|| {
            format!(
                "--_hover-delay:{}ms",
                options.hover_delay.as_secs_f64() * 1000.0
            )
        });
        ContainerRevealProps {
            class: Some(class.into()),
            style,
        }
    }

    /// Props for one mounted, tabbable content element; no visibility semantics
    /// such as `hidden`, `aria-hidden`, `inert` or `display:none` are added.
    pub fn get_content_reveal_props(self, options: ContentRevealOptions) -> ContainerRevealProps {
        if !self.is_enabled {
            return ContainerRevealProps::default();
        }
        let mut class = String::from("astryx-container-reveal__content ");
        class.push_str(if options.is_reveal_inverted {
            "astryx-container-reveal__content--conceal"
        } else {
            "astryx-container-reveal__content--reveal"
        });
        if options.is_layout_preserved {
            class.push_str(" astryx-container-reveal__content--preserved");
        }
        match options.force_visibility {
            None => (),
            Some(ContentRevealVisibility::Shown) => {
                class.push_str(" astryx-container-reveal__content--shown");
            }
            Some(ContentRevealVisibility::Hidden) => {
                class.push_str(" astryx-container-reveal__content--hidden");
            }
        }
        ContainerRevealProps {
            class: Some(class),
            style: None,
        }
    }
}

/// Returns scoped CSS-only hover/focus reveal props, with no browser resources.
///
/// Call on every render with the current options. Merge getter props onto a
/// container and its content. Nested containers reset the inherited state. The
/// content stays mounted, keyboard-focusable and accessibility-visible at rest.
/// Outside a container it fails visible. Keep essential actions discoverable.
/// No hover state, timers, listeners or application operations are owned here.
/// The private stylesheet must be included through the library's `STYLES` bundle.
pub fn use_container_reveal(options: UseContainerRevealOptions) -> UseContainerReveal {
    UseContainerReveal {
        is_enabled: options.is_enabled,
    }
}
