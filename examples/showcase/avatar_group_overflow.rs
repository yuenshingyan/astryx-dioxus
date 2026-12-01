use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarGroup, AvatarGroupOverflow, AvatarSize, SpacingStep, Stack, StackDirection, Text,
    TextColor, TextType,
};

const REVIEWERS: [&str; 5] = [
    "Alex Daniels",
    "Ann Smith",
    "Carol Davis",
    "Gina Wilson",
    "Eve Park",
];

#[component]
fn OverflowRow(
    label: &'static str,
    names: &'static [&'static str],
    count: i64,
    #[props(default)] children: Option<Element>,
) -> Element {
    rsx! {
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{label}" }
            AvatarGroup { size: AvatarSize::Large,
                for &name in names {
                    Avatar { key: "{name}", name }
                }
                AvatarGroupOverflow { count, children }
            }
        }
    }
}

#[component]
pub(super) fn AvatarGroupOverflowExamples() -> Element {
    let mut activations = use_signal(|| 0);
    let (visible, hidden) = REVIEWERS.split_at(3);
    rsx! {
        section { id: "avatar-group-overflow-examples", "data-astryx-theme": "neutral",
            h2 { "AvatarGroupOverflow" }
            h3 { "Inline examples" }
            OverflowRow { label: "Default overflow count", names: visible, count: hidden.len() as i64 }
            OverflowRow { label: "Custom count text", names: visible, count: 12, "12+" }
            h3 { "AvatarGroupOverflow — Default Count" }
            OverflowRow { label: "Reviewers", names: visible, count: 2 }
            h3 { "AvatarGroupOverflow — Custom Text" }
            OverflowRow { label: "Team members", names: visible, count: 12, "12+" }
            h3 { "Showcase" }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Eight,
                OverflowRow { label: "Default overflow", names: visible, count: 5 }
                OverflowRow { label: "Custom count text", names: &visible[..2], count: 12, "12+" }
            }
            h3 { "Standalone and interactive" }
            AvatarGroupOverflow { id: "avatar-overflow-zero", count: -3 }
            AvatarGroupOverflow { id: "avatar-overflow-large", count: 4912 }
            AvatarGroupOverflow { id: "avatar-overflow-action", count: 3, on_click: move |_| activations += 1 }
            output { id: "avatar-overflow-activations", "{activations}" }
        }
    }
}
