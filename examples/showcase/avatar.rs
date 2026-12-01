use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarGroup, AvatarGroupOverflow, AvatarShape, AvatarSize, AvatarStatusDot,
    AvatarStatusDotVariant, AvatarTooltip, HStack, HoverCard, SpacingStep, StackCrossAlignment,
    Text, TextColor, TextType, TextWeight, ToastOptions, ToastViewport, VStack, use_toast,
};

const AMI: Asset = asset!("/tests/fixtures/avatar/DATA-Ami-Pena.png");
const ANA: Asset = asset!("/tests/fixtures/avatar/DATA-Ana-Thomas.png");
const DANIELA: Asset = asset!("/tests/fixtures/avatar/DATA-Daniela-Gimenez.png");
const GABRIELA: Asset = asset!("/tests/fixtures/avatar/DATA-Gabriela-Fernandez.png");
const DREW: Asset = asset!("/tests/fixtures/avatar/DATA-Drew-Young.png");
const JIHOO: Asset = asset!("/tests/fixtures/avatar/DATA-Jihoo-Song.png");
const NAM: Asset = asset!("/tests/fixtures/avatar/DATA-Nam-Tran.png");
const ITAI: Asset = asset!("/tests/fixtures/avatar/DATA-Itai-Jordaan.png");
const MARGOT: Asset = asset!("/tests/fixtures/avatar/DATA-Margot-Schroder.png");
const PABLO: Asset = asset!("/tests/fixtures/avatar/DATA-Pablo-Morales.png");
const ROW: &str = "display:flex;align-items:center;flex-wrap:wrap;gap:var(--spacing-4)";
const TEAM: [(&str, Asset); 5] = [
    ("Ami Pena", AMI),
    ("Drew Young", DREW),
    ("Gabriela Fernandez", GABRIELA),
    ("Jihoo Song", JIHOO),
    ("Nam Tran", NAM),
];

#[component]
fn WrappedStatus(label: String, variant: AvatarStatusDotVariant) -> Element {
    rsx! { AvatarStatusDot { label, variant } }
}

#[component]
pub(super) fn AvatarExamples() -> Element {
    let mut status = use_signal(|| 0);
    rsx! {
        section { id: "avatar-examples", "data-astryx-theme": "neutral",
            h2 { "Avatar" }
            h3 { "Showcase" }
            div { style: ROW,
                Avatar { name: "Ana Thomas", src: ANA.to_string(), size: AvatarSize::ExtraLarge,
                    status: rsx! { AvatarStatusDot { label: "Online" } }
                }
                Avatar { name: "Drew Young", src: DREW.to_string(), size: AvatarSize::ExtraLarge }
                Avatar { name: "Jihoo Song", src: JIHOO.to_string(), size: AvatarSize::ExtraLarge }
                Avatar { name: "Nam Tran", src: NAM.to_string(), size: AvatarSize::ExtraLarge,
                    status: rsx! { AvatarStatusDot { label: "Busy", variant: AvatarStatusDotVariant::ERROR } }
                }
                Avatar { name: "John Doe", size: AvatarSize::Medium }
            }
            h3 { "Photo" }
            div { style: ROW,
                for (name, asset, size) in [("Ami Pena", AMI, AvatarSize::ExtraSmall), ("Ana Thomas", ANA, AvatarSize::Medium), ("Daniela Gimenez", DANIELA, AvatarSize::Large), ("Gabriela Fernandez", GABRIELA, AvatarSize::ExtraLarge)] {
                    Avatar { key: "{name}", name, src: asset.to_string(), size }
                }
            }
            Text { text_type: TextType::SUPPORTING, "Photo load failure" }
            Avatar { id: "avatar-photo-failure", name: "Ami Pena", src: "/missing-avatar-primary.png", size: AvatarSize::Small }
            h3 { "Initials" }
            HStack { gap: SpacingStep::Six, v_align: StackCrossAlignment::Center,
                for (name, note) in [("John Doe", "First + last"), ("Alice", "Single name"), ("Bob Smith Johnson", "Multi-word"), ("Dr. Sarah Connor", "Prefixed")] {
                    VStack { key: "{name}", gap: SpacingStep::Two, h_align: StackCrossAlignment::Center,
                        Avatar { name, size: AvatarSize::Large }
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{note}" }
                    }
                }
            }
            h3 { "Fallback Chain" }
            VStack { gap: SpacingStep::Four,
                HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    Avatar { name: "Daniela Gimenez", src: DANIELA.to_string(), size: AvatarSize::Large }
                    Text { text_type: TextType::SUPPORTING, "Valid src" }
                }
                HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    Avatar { id: "avatar-fallback-image", name: "Invalid User", src: "/missing-avatar-primary.png", fallback_src: AMI.to_string(), size: AvatarSize::Large }
                    Text { text_type: TextType::SUPPORTING, "Invalid src, valid fallbackSrc" }
                }
                HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    Avatar { id: "avatar-fallback-initials", name: "Test User", src: "/missing-avatar-primary.png", fallback_src: "/missing-avatar-fallback.png", size: AvatarSize::Large }
                    Text { text_type: TextType::SUPPORTING, "Both invalid, has name" }
                }
                HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    Avatar { id: "avatar-fallback-icon", src: "/missing-avatar-primary.png", size: AvatarSize::Large }
                    Text { text_type: TextType::SUPPORTING, "All invalid, no name" }
                }
            }
            h3 { "Group" }
            VStack { gap: SpacingStep::Eight,
                for (title, shown, overflow) in [("Team members", 5, 3), ("Larger group", 3, 8)] {
                    VStack { key: "{title}", gap: SpacingStep::Three, h_align: StackCrossAlignment::Start,
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{title}" }
                        AvatarGroup { size: AvatarSize::Large, label: title,
                            for &(name, asset) in &TEAM[..shown] {
                                Avatar { key: "{name}", name, src: asset.to_string() }
                            }
                            AvatarGroupOverflow { count: overflow }
                        }
                    }
                }
            }
            h3 { "Status Dot" }
            div { style: ROW,
                for (name, asset, label, variant) in [("Itai Jordaan", ITAI, "Online", AvatarStatusDotVariant::SUCCESS), ("Margot Schroder", MARGOT, "Offline", AvatarStatusDotVariant::NEUTRAL), ("Pablo Morales", PABLO, "Busy", AvatarStatusDotVariant::ERROR)] {
                    Avatar { key: "{name}", name, src: asset.to_string(), size: AvatarSize::ExtraLarge,
                        status: rsx! { AvatarStatusDot { label, variant } }
                    }
                }
            }
            h3 { "Interactive" }
            ToastViewport { AvatarInteractive {} }
            h3 { "Tooltip" }
            VStack { gap: SpacingStep::Five, h_align: StackCrossAlignment::Start,
                VStack { gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Hover or focus to reveal each name" }
                    div { style: ROW,
                        Avatar { id: "avatar-tooltip-name", name: "Ana Thomas", src: ANA.to_string(), size: AvatarSize::ExtraLarge }
                        Avatar { name: "Drew Young", src: DREW.to_string(), size: AvatarSize::ExtraLarge }
                        Avatar { name: "Jihoo Song", src: JIHOO.to_string(), size: AvatarSize::ExtraLarge }
                    }
                }
                VStack { gap: SpacingStep::Two, h_align: StackCrossAlignment::Start,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Custom tooltip text" }
                    Avatar { id: "avatar-tooltip", name: "Itai Jordaan", src: ITAI.to_string(), size: AvatarSize::ExtraLarge, tooltip: AvatarTooltip::Text("Itai Jordaan · Engineering Lead".into()) }
                }
                VStack { gap: SpacingStep::Two, h_align: StackCrossAlignment::Start,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Automatic tooltip disabled for a custom preview" }
                    HoverCard { label: "Profile preview", content: rsx! { Text { "Margot Schroder · Product Designer" } },
                        Avatar { id: "avatar-tooltip-disabled", name: "Margot Schroder", src: MARGOT.to_string(),
                            size: AvatarSize::ExtraLarge, tabindex: "0", tooltip: AvatarTooltip::None,
                        }
                    }
                }
            }
            h3 { "User Card" }
            VStack { gap: SpacingStep::Four,
                for (name, asset, role, label, variant) in [
                    ("Itai Jordaan", ITAI, "Engineering Lead", "Online", AvatarStatusDotVariant::SUCCESS),
                    ("Margot Schroder", MARGOT, "Product Designer", "Offline", AvatarStatusDotVariant::NEUTRAL),
                    ("Daniela Gimenez", DANIELA, "Engineering Manager", "Busy", AvatarStatusDotVariant::ERROR),
                ] {
                    HStack { key: "{name}", gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                        Avatar { name, src: asset.to_string(), size: AvatarSize::Large,
                            status: rsx! { AvatarStatusDot { label, variant } }
                        }
                        VStack { gap: SpacingStep::Zero,
                            Text { weight: TextWeight::Bold, "{name}" }
                            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{role}" }
                        }
                    }
                }
            }
            h3 { "Status changes" }
            button { id: "avatar-status-toggle", onclick: move |_| status.set((status() + 1) % 3), "Change status" }
            Avatar { id: "avatar-with-status", name: "Jane Doe", tooltip: AvatarTooltip::None,
                size: if status() == 0 { AvatarSize::Medium } else { AvatarSize::ExtraLarge },
                shape: if status() == 0 { AvatarShape::Circle } else { AvatarShape::Rounded },
                status: rsx! { if status() != 2 {
                    WrappedStatus { label: if status() == 0 { "Online" } else { "Away" }, variant: AvatarStatusDotVariant::SUCCESS }
                } }
            }
        }
    }
}

#[component]
fn AvatarInteractive() -> Element {
    let show_toast = use_toast();
    rsx! {
        HStack { gap: SpacingStep::Six, v_align: StackCrossAlignment::Start,
            VStack { gap: SpacingStep::Two, h_align: StackCrossAlignment::Center,
                Avatar { id: "avatar-profile-link", name: "Itai Jordaan", src: ITAI.to_string(), size: AvatarSize::ExtraLarge, href: "https://example.com/people/itai-jordaan", target: "_blank", rel: "noopener noreferrer" }
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Link (href)" }
            }
            VStack { gap: SpacingStep::Two, h_align: StackCrossAlignment::Center,
                Avatar { id: "avatar-action", name: "Margot Schroder", src: MARGOT.to_string(), size: AvatarSize::ExtraLarge,
                    on_click: move |_| {
                        if let Some(show) = &show_toast {
                            show(ToastOptions::new(rsx! {
                                span { id: "avatar-action-result", "Demo: Margot Schroder’s profile would open here" }
                            }));
                        }
                    }
                }
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Button (onClick)" }
            }
        }
    }
}
