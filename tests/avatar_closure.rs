use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Avatar, AvatarGroup, AvatarPixelSize, AvatarShape, AvatarSize, AvatarTooltip};

#[path = "../examples/showcase/avatar.rs"]
mod showcase;

use showcase::AvatarExamples;

fn root<'a>(html: &'a str, id: &str) -> &'a str {
    let marker = format!("id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&marker))
        .unwrap_or_else(|| panic!("missing {id}: {html}"))
}

#[test]
fn fallback_chain_showcase_preserves_the_four_pinned_cases_in_order() {
    let html = render_element(rsx! { AvatarExamples {} });
    let chain = html
        .split_once(">Fallback Chain</h3>")
        .expect("Fallback Chain heading")
        .1
        .split_once("<h3")
        .expect("next example heading")
        .0;
    assert_eq!(chain.matches("astryx-avatar--public").count(), 4, "{chain}");
    assert_eq!(chain.matches("data-size=\"lg\"").count(), 4, "{chain}");
    let mut previous = 0;
    for label in [
        "Valid src",
        "Invalid src, valid fallbackSrc",
        "Both invalid, has name",
        "All invalid, no name",
    ] {
        let position = chain.find(label).expect("pinned row label");
        assert!(position > previous, "row order: {chain}");
        previous = position;
    }
    for name in ["Daniela Gimenez", "Invalid User", "Test User"] {
        assert!(chain.contains(&format!("aria-label=\"{name}\"")), "{chain}");
    }
    let icon = root(chain, "avatar-fallback-icon");
    assert!(icon.contains("role=\"presentation\""), "{icon}");
    assert!(icon.contains("aria-hidden=\"true\""), "{icon}");
    // SSR starts with the primary source; browser coverage checks load errors.
    assert_eq!(chain.matches("<img ").count(), 4, "{chain}");
    assert_eq!(
        chain.matches("src=\"/missing-avatar-primary.png\"").count(),
        3,
        "{chain}"
    );
}

#[test]
fn every_group_size_overrides_an_explicit_child_size() {
    let sizes = [
        (AvatarSize::ExtraSmall, 20),
        (AvatarSize::Small, 24),
        (AvatarSize::Medium, 36),
        (AvatarSize::Large, 48),
        (AvatarSize::ExtraLarge, 128),
    ]
    .into_iter()
    .chain(
        [
            AvatarPixelSize::Px16,
            AvatarPixelSize::Px20,
            AvatarPixelSize::Px24,
            AvatarPixelSize::Px32,
            AvatarPixelSize::Px36,
            AvatarPixelSize::Px40,
            AvatarPixelSize::Px48,
            AvatarPixelSize::Px60,
            AvatarPixelSize::Px64,
            AvatarPixelSize::Px72,
            AvatarPixelSize::Px96,
            AvatarPixelSize::Px128,
            AvatarPixelSize::Px144,
            AvatarPixelSize::Px180,
        ]
        .into_iter()
        .map(|size| (AvatarSize::Pixels(size), size as u32)),
    );
    for (size, pixels) in sizes {
        let html = render_element(rsx! {
            AvatarGroup { size,
                Avatar { id: "member", size: AvatarSize::ExtraLarge }
            }
        });
        let member = root(&html, "member");
        assert!(
            member.contains(&format!("--_avatar-size:{pixels}px;")),
            "{size:?}: {member}"
        );
    }
}

#[test]
fn each_shape_is_reflected_on_the_root_with_an_unclipped_status_slot() {
    for (shape, selector) in [
        (AvatarShape::Circle, "circle"),
        (AvatarShape::Rounded, "rounded"),
        (AvatarShape::Square, "square"),
    ] {
        let html = render_element(rsx! {
            Avatar { id: "shaped", shape,
                status: rsx! { span { id: "status", "Present" } }
            }
        });
        assert!(
            root(&html, "shaped").contains(&format!("data-shape=\"{selector}\"")),
            "{html}"
        );
        // Status must be a sibling of the clipping face, not inside it.
        let (before_status, _) = html
            .split_once("<div class=\"astryx-avatar__status\"")
            .unwrap();
        assert_eq!(
            before_status.matches("<div ").count() - before_status.matches("</div>").count(),
            1,
            "only the root should remain open before the status slot: {html}"
        );
        assert!(html.contains("id=\"status\""), "{html}");
    }
}

#[test]
fn initial_render_selects_primary_then_secondary_before_name_or_icon() {
    for (src, fallback_src, expected) in [
        (Some("/primary.png"), Some("/secondary.png"), "/primary.png"),
        (None, Some("/secondary.png"), "/secondary.png"),
        (Some(""), Some("/secondary.png"), "/secondary.png"),
    ] {
        let src = src.map(str::to_owned);
        let fallback_src = fallback_src.map(str::to_owned);
        let html = render_element(rsx! {
            Avatar { src, fallback_src, name: "Ada Lovelace", tooltip: AvatarTooltip::None }
        });
        assert_eq!(html.matches("<img ").count(), 1, "{html}");
        assert!(html.contains(&format!("src=\"{expected}\"")), "{html}");
        assert!(html.contains("alt=\"\""), "{html}");
        assert!(!html.contains("astryx-avatar-fallback"), "{html}");
        assert!(!html.contains("<svg "), "{html}");
    }
}

#[test]
fn public_fallback_uses_first_last_valid_words_and_icon_for_no_initials() {
    for (name, expected) in [
        ("Ada Byron Lovelace", "AL"),
        ("...alice", "A"),
        (" (Ada) - Byron (Lovelace) () ", "AL"),
        ("—7th 👩🏽‍💻", "7👩🏽‍💻"),
        ("(🇭🇰) 2️⃣", "🇭🇰2️⃣"),
        ("Ada\u{feff}Lovelace", "AL"),
        ("Ada\u{0085}Lovelace", "A"),
        (" — () / ", ""),
        ("  ", ""),
        ("", ""),
    ] {
        let html = render_element(rsx! {
            Avatar { name, tooltip: AvatarTooltip::None }
        });
        // Compare the CSS value, independent of the SSR serializer's quote entity.
        let decoded = html.replace("&#34;", "\"").replace("&quot;", "\"");
        assert!(
            decoded.contains(&format!("--_avatar-initials:\"{expected}\"")),
            "{name:?}: {html}"
        );
        assert_eq!(
            html.contains("<svg "),
            expected.is_empty(),
            "{name:?}: {html}"
        );
        assert!(!html.contains("<img "), "{html}");
    }
}

#[test]
fn explicit_name_mode_and_nameless_custom_tooltip_have_distinct_contracts() {
    let html = render_element(rsx! {
        Avatar { id: "automatic", name: "Ada", tooltip: AvatarTooltip::Name }
        Avatar { id: "nameless", tooltip: AvatarTooltip::Name }
        Avatar { id: "override", tooltip: AvatarTooltip::Text("  Account settings  ".into()) }
        Avatar { id: "suppressed", name: "Ada", tooltip: AvatarTooltip::None }
    });
    let automatic = root(&html, "automatic");
    assert!(automatic.contains("tabindex=\"0\""), "{automatic}");
    assert!(!automatic.contains("aria-describedby="), "{automatic}");
    let custom = root(&html, "override");
    assert!(custom.contains("tabindex=\"0\""), "{custom}");
    assert!(custom.contains("aria-describedby="), "{custom}");
    assert!(html.contains(">Account settings</div>"), "{html}");
    assert_eq!(html.matches("role=\"tooltip\"").count(), 2, "{html}");
    for id in ["nameless", "suppressed"] {
        let avatar = root(&html, id);
        assert!(!avatar.contains("tabindex="), "{avatar}");
        assert!(!avatar.contains("aria-describedby="), "{avatar}");
    }
}
