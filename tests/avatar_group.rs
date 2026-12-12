use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Avatar, AvatarGroup, AvatarGroupOverflow, AvatarShape, AvatarSize, AvatarTooltip, HoverCard,
    TooltipProps,
};

#[test]
fn group_overrides_member_shape_and_size_without_adding_static_tab_stops() {
    let html = render_element(rsx! { AvatarGroup {
        size: AvatarSize::Large, shape: AvatarShape::Rounded, "aria-label": "Reviewers",
        "aria-describedby": "reviewer-details", keyboard_hint: "Move between reviewers",
        Avatar { name: "Alex", size: AvatarSize::Small }
        AvatarGroupOverflow { count: 3 }
    } });
    assert!(html.contains("role=\"group\"") && html.contains("aria-label=\"Reviewers\""));
    assert_eq!(html.matches("data-shape=\"rounded\"").count(), 3);
    assert!(html.contains("--_avatar-size:48px") && html.contains("--_avatar-overflow-size:48px"));
    assert!(!html.contains("tabindex="));
    assert!(html.contains("aria-describedby=\"reviewer-details\""));
    assert!(!html.contains("Move between reviewers"));
}

#[test]
fn hover_card_avatar_keeps_group_size_and_shape_without_its_own_tooltip() {
    let html = render_element(rsx! {
        AvatarGroup { size: AvatarSize::Large, shape: AvatarShape::Rounded,
            HoverCard { content: rsx! { p { "Engineering lead" } },
                Avatar {
                    name: "Alex", size: AvatarSize::Small, shape: AvatarShape::Square,
                    tooltip: AvatarTooltip::None,
                }
            }
        }
    });
    assert!(html.contains("aria-label=\"Alex\""));
    assert!(html.contains("--_avatar-size:48px"));
    assert_eq!(html.matches("data-shape=\"rounded\"").count(), 2);
    assert!(!html.contains("role=\"tooltip\""));
}

#[test]
fn tooltip_avatar_renders_only_the_wrapper_tooltip() {
    let html = render_element(rsx! {
        AvatarGroup { size: AvatarSize::Large, shape: AvatarShape::Rounded,
            {TooltipProps::wrap(TooltipProps::options(), rsx! { "Research lead" }, rsx! {
                Avatar { name: "Carol", href: "#carol", tooltip: AvatarTooltip::None }
            })}
        }
    });
    assert!(html.contains("aria-label=\"Carol\""));
    assert!(html.contains("href=\"#carol\""));
    assert!(html.contains("--_avatar-size:48px"));
    assert_eq!(html.matches("data-shape=\"rounded\"").count(), 2);
    assert!(html.contains("data-tooltip-wraps-element=\"true\""));
    assert!(html.contains("Research lead"));
    assert_eq!(html.matches("role=\"tooltip\"").count(), 1);
}
