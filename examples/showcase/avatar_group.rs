use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarGroup, AvatarGroupOverflow, AvatarSize, AvatarTooltip, HoverCard, TooltipProps,
};

const TEAM: [&str; 5] = [
    "Alex Daniels",
    "Ann Smith",
    "Carol Davis",
    "Gina Wilson",
    "Eve Park",
];
const PROFILE_DETAILS: [(&str, &str); 3] = [
    ("alex", "Engineering lead"),
    ("ann", "Product designer"),
    ("carol", "Research lead"),
];
const OTHER_REVIEWERS: [&str; 13] = [
    "Morgan Reed",
    "Sam Lee",
    "Jamie Brooks",
    "Taylor Nguyen",
    "Avery Patel",
    "Riley Chen",
    "Jordan Kim",
    "Drew Rivera",
    "Casey Wright",
    "Robin Singh",
    "Cameron Bell",
    "Dana Flores",
    "Quinn Martin",
];

#[component]
pub(super) fn AvatarGroupExamples() -> Element {
    let mut is_member_list_open = use_signal(|| false);
    let mut block_arrows = use_signal(|| false);
    let (visible, hidden) = TEAM.split_at(PROFILE_DETAILS.len());
    let hidden_reviewers = (hidden.len() + OTHER_REVIEWERS.len()) as i64;
    let (tooltip_slug, tooltip_role) = PROFILE_DETAILS[2];
    rsx! {
        section { id: "avatar-group-examples", "data-astryx-theme": "neutral",
            h2 { "AvatarGroup" }
            h3 { "Showcase" }
            p { "Team members" }
            AvatarGroup { size: AvatarSize::Large, label: "All members",
                for name in TEAM { Avatar { key: "{name}", name } }
            }
            p { "With overflow" }
            AvatarGroup { size: AvatarSize::Large, label: "Selected members",
                for &name in visible { Avatar { key: "{name}", name } }
                AvatarGroupOverflow { count: hidden.len() as i64 }
            }
            h3 { "Interactive" }
            button { id: "avatar-group-toggle-keys", onclick: move |_| block_arrows.toggle(), "Toggle arrow handling" }
            p { id: "avatar-group-description", "Reviewers" }
            AvatarGroup { id: "avatar-group-reviewers", size: AvatarSize::Large, label: "Reviewers",
                "aria-describedby": "avatar-group-description",
                onkeydown: move |event: KeyboardEvent| {
                    if block_arrows() && event.key() == Key::ArrowRight { event.prevent_default(); }
                },
                for (&name, (slug, _)) in visible.iter().zip(PROFILE_DETAILS) {
                    Avatar { key: "{slug}", name, href: format!("#avatar-group-profile-{slug}") }
                }
                AvatarGroupOverflow {
                    count: hidden_reviewers, on_click: move |_| is_member_list_open.toggle(),
                    "aria-expanded": is_member_list_open().to_string(),
                    "aria-controls": "avatar-group-member-list",
                }
            }
            section { id: "avatar-group-member-list", hidden: !is_member_list_open(),
                "aria-labelledby": "avatar-group-result",
                if is_member_list_open() {
                    h4 { id: "avatar-group-result", "All reviewers" }
                    ul {
                        for name in TEAM.into_iter().chain(OTHER_REVIEWERS) {
                            li { key: "{name}", "{name}" }
                        }
                    }
                }
            }
            p { "Compact, static" }
            AvatarGroup { id: "avatar-group-attendees", size: AvatarSize::Small, label: "Attendees",
                for &name in visible { Avatar { key: "{name}", name } }
                AvatarGroupOverflow { count: hidden_reviewers }
            }
            h3 { "HoverCard and Tooltip previews" }
            AvatarGroup { id: "avatar-group-previews", size: AvatarSize::Large, label: "Reviewer previews",
                for (&name, (slug, role)) in visible.iter().zip(PROFILE_DETAILS).take(2) {
                    HoverCard { key: "{slug}", label: format!("{name} preview"), content: rsx! { p { "{role}" } },
                        Avatar { name, href: format!("#avatar-group-profile-{slug}"), tooltip: AvatarTooltip::None }
                    }
                }
                {TooltipProps::wrap(TooltipProps::options(), rsx! { "{tooltip_role}" }, rsx! {
                    Avatar {
                        name: TEAM[2], href: format!("#avatar-group-profile-{tooltip_slug}"),
                        tooltip: AvatarTooltip::None,
                    }
                })}
            }
            h4 { "Reviewer profiles" }
            for (&name, (slug, role)) in visible.iter().zip(PROFILE_DETAILS) {
                article { key: "{slug}",
                    h5 { id: "avatar-group-profile-{slug}", tabindex: -1, "{name}" }
                    p { "{role}" }
                }
            }
        }
    }
}
