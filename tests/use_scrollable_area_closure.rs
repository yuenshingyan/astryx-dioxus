use astryx_dioxus::{
    ScrollAxis, ScrollKeyboardAccess, ScrollOverscroll, ScrollableAreaRole, ScrollableAreaState,
    ScrollableAreaStickyContainment, UseScrollableAreaOptions, use_scrollable_area,
};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[test]
fn explicit_axis_and_keyboard_owner_preserve_policy_defaults() {
    for axis in [ScrollAxis::Inline, ScrollAxis::Block, ScrollAxis::Both] {
        for keyboard_access in [
            ScrollKeyboardAccess::Content,
            ScrollKeyboardAccess::Viewport {
                label: "History".into(),
                role: None,
            },
            ScrollKeyboardAccess::ContentOrViewport {
                label: "Reports".into(),
                role: Some(ScrollableAreaRole::Region),
            },
        ] {
            // Construction always supplies both required inputs; there is no hook default axis.
            let mut options = UseScrollableAreaOptions::new(axis, keyboard_access.clone());
            assert!(options.axis == axis);
            assert!(options.keyboard_access == keyboard_access);
            assert!(options.overscroll == ScrollOverscroll::Allow);
            assert!(options.sticky_containment == ScrollableAreaStickyContainment::WhenScrollable);
            options.overscroll = ScrollOverscroll::Contain;
            options.sticky_containment = ScrollableAreaStickyContainment::Always;
            assert!(options.overscroll == ScrollOverscroll::Contain);
            assert!(options.sticky_containment == ScrollableAreaStickyContainment::Always);
        }
    }
}

#[component]
fn OwnerFixture(axis: ScrollAxis, keyboard_access: ScrollKeyboardAccess) -> Element {
    let area = use_scrollable_area(UseScrollableAreaOptions::new(axis, keyboard_access));
    let state = area.state();
    assert_eq!(state, ScrollableAreaState::default());
    for axis_state in [state.inline, state.block] {
        assert!(!axis_state.is_scrollable);
        assert!(axis_state.at_start);
        assert!(axis_state.at_end);
    }
    rsx! {
        section { ..area.get_viewport_props(vec![]),
            div { ..area.get_content_props(vec![]), "Content" }
        }
    }
}

#[test]
fn all_axes_and_named_owner_roles_render_inactive_semantics() {
    fn app() -> Element {
        rsx! {
            for axis in [ScrollAxis::Inline, ScrollAxis::Block, ScrollAxis::Both] {
                OwnerFixture { axis, keyboard_access: ScrollKeyboardAccess::Content }
                for role in [None, Some(ScrollableAreaRole::Group), Some(ScrollableAreaRole::Region)] {
                    OwnerFixture {
                        axis,
                        keyboard_access: ScrollKeyboardAccess::Viewport { label: " Fixed owner ".into(), role },
                    }
                    OwnerFixture {
                        axis,
                        keyboard_access: ScrollKeyboardAccess::ContentOrViewport { label: " Automatic owner ".into(), role },
                    }
                }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    for axis in ["inline", "block", "both"] {
        assert_eq!(
            html.matches(&format!("data-scroll-axis=\"{axis}\""))
                .count(),
            7
        );
    }
    assert_eq!(html.matches("aria-label=\"Fixed owner\"").count(), 9);
    assert_eq!(html.matches("aria-label=\"Automatic owner\"").count(), 9);
    assert_eq!(html.matches("role=\"group\"").count(), 12);
    assert_eq!(html.matches("role=\"region\"").count(), 6);
    assert!(!html.contains("tabindex"));
    assert!(!html.contains("data-scrollable-"));
    for edge in ["inline-start", "inline-end", "block-start", "block-end"] {
        assert_eq!(
            html.matches(&format!("data-scroll-{edge}=\"true\""))
                .count(),
            21
        );
    }
}
