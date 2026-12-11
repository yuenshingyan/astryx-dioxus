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

fn example<'a>(html: &'a str, heading: &str) -> &'a str {
    html.split_once(&format!(">{heading}</h3>"))
        .unwrap_or_else(|| panic!("missing {heading} heading"))
        .1
        .split_once("<h3")
        .unwrap_or_else(|| panic!("missing heading after {heading}"))
        .0
}

#[test]
fn group_recipe_preserves_participant_order_sizes_and_overflow_counts() {
    let html = render_element(rsx! { AvatarExamples {} });
    let group = example(&html, "Group");
    let rows: Vec<_> = group.split("role=\"group\"").skip(1).collect();
    assert_eq!(rows.len(), 2, "{group}");
    for (row, label, count, members) in [
        (
            rows[0],
            "Team members",
            3,
            &[
                "Ami Pena",
                "Drew Young",
                "Gabriela Fernandez",
                "Jihoo Song",
                "Nam Tran",
            ][..],
        ),
        (
            rows[1],
            "Larger group",
            8,
            &["Ami Pena", "Drew Young", "Gabriela Fernandez"][..],
        ),
    ] {
        assert!(row.contains(&format!("aria-label=\"{label}\"")), "{row}");
        assert_eq!(row.matches("astryx-avatar--grouped").count(), members.len());
        let mut previous = 0;
        for member in members {
            let position = row.find(&format!("aria-label=\"{member}\"")).unwrap();
            assert!(position > previous, "participant order: {row}");
            previous = position;
        }
        assert_eq!(row.matches("--_avatar-size:48px;").count(), members.len());
        assert!(
            row.contains(&format!("aria-label=\"{count} more\"")),
            "{row}"
        );
        assert!(row.contains(&format!(">+{count}</span>")), "{row}");
        assert!(!row.contains("data-avatar-item"), "{row}");
        assert!(!row.contains("tabindex="), "{row}");
    }
}

#[test]
fn initials_recipe_preserves_names_notes_and_first_last_initials() {
    let html = render_element(rsx! { AvatarExamples {} });
    let initials = example(&html, "Initials")
        .replace("&#34;", "\"")
        .replace("&quot;", "\"");
    assert_eq!(initials.matches("astryx-avatar--public").count(), 4);
    assert_eq!(initials.matches("data-size=\"lg\"").count(), 8);
    assert!(!initials.contains("<img "));
    assert!(!initials.contains("<svg "));
    let mut previous = 0;
    for (name, letters, note) in [
        ("John Doe", "JD", "First + last"),
        ("Alice", "A", "Single name"),
        ("Bob Smith Johnson", "BJ", "Multi-word"),
        ("Dr. Sarah Connor", "DC", "Prefixed"),
    ] {
        let position = initials.find(&format!("aria-label=\"{name}\"")).unwrap();
        assert!(position > previous, "initials order: {initials}");
        previous = position;
        assert!(initials.contains(&format!("--_avatar-initials:\"{letters}\"")));
        assert!(initials.contains(&format!(">{note}<")), "{initials}");
    }
    assert_eq!(
        initials
            .matches("class=\"astryx-avatar__content\" aria-hidden=\"true\"")
            .count(),
        4
    );
}

#[test]
fn interactive_recipe_uses_native_named_link_and_button() {
    let html = render_element(rsx! { AvatarExamples {} });
    let interactive = example(&html, "Interactive");
    let link = root(interactive, "avatar-profile-link");
    assert!(link.starts_with("a "), "{link}");
    assert!(link.contains("href=\"https://example.com/people/itai-jordaan\""));
    assert!(link.contains("aria-label=\"Itai Jordaan\""));
    assert!(link.contains("target=\"_blank\""));
    assert!(link.contains("rel=\"noopener noreferrer\""));
    let button = root(interactive, "avatar-action");
    assert!(button.starts_with("button "), "{button}");
    assert!(button.contains("type=\"button\""));
    assert!(button.contains("aria-label=\"Margot Schroder\""));
    assert!(!button.contains("href="));
    for trigger in [link, button] {
        assert!(trigger.contains("--_avatar-size:128px;"));
        assert!(!trigger.contains("tabindex=\"-1\""));
    }
    assert!(interactive.contains(">Link (href)<"));
    assert!(interactive.contains(">Button (onClick)<"));
}

#[test]
fn showcase_recipe_keeps_pinned_photos_statuses_and_added_medium_initials() {
    let html = render_element(rsx! { AvatarExamples {} });
    let showcase = example(&html, "Showcase");
    assert_eq!(showcase.matches("astryx-avatar--public").count(), 5);
    assert_eq!(showcase.matches("<img ").count(), 4);
    assert_eq!(showcase.matches("alt=\"\"").count(), 4);
    assert_eq!(showcase.matches("--_avatar-size:128px;").count(), 4);
    assert_eq!(showcase.matches("--_avatar-size:36px;").count(), 1);
    let mut previous = 0;
    for name in [
        "Ana Thomas",
        "Drew Young",
        "Jihoo Song",
        "Nam Tran",
        "John Doe",
    ] {
        let position = showcase.find(&format!("aria-label=\"{name}\"")).unwrap();
        assert!(position > previous, "showcase order: {showcase}");
        previous = position;
    }
    // Automatic status names are mounted behavior, not a first-render SSR claim.
    assert_eq!(showcase.matches("astryx-avatar__status").count(), 2);
    assert!(showcase.contains("aria-label=\"Online\""), "{showcase}");
    assert!(showcase.contains("aria-label=\"Busy\""), "{showcase}");
    assert!(showcase.contains("data-variant=\"success\""), "{showcase}");
    assert!(showcase.contains("data-variant=\"error\""), "{showcase}");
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
fn photo_recipe_preserves_four_photo_sizes_and_failure_input() {
    let html = render_element(rsx! { AvatarExamples {} });
    let photo = example(&html, "Photo");
    let faces: Vec<_> = photo.split("astryx-avatar--public").skip(1).collect();
    assert_eq!(faces.len(), 5, "{photo}");
    for (face, name, size, pixels) in [
        (faces[0], "Ami Pena", "xsm", 20),
        (faces[1], "Ana Thomas", "md", 36),
        (faces[2], "Daniela Gimenez", "lg", 48),
        (faces[3], "Gabriela Fernandez", "xl", 128),
        (faces[4], "Ami Pena", "sm", 24),
    ] {
        assert!(face.contains(&format!("aria-label=\"{name}\"")), "{face}");
        assert!(face.contains(&format!("data-size=\"{size}\"")), "{face}");
        assert!(
            face.contains(&format!("--_avatar-size:{pixels}px;")),
            "{face}"
        );
        assert!(
            face.contains("<img ") && face.contains("alt=\"\""),
            "{face}"
        );
    }
    assert!(faces[4].contains("src=\"/missing-avatar-primary.png\""));
    // The error transition is browser-owned; SSR only proves the initial source.
    assert!(photo.contains(">Photo load failure<"));
}

#[test]
fn user_card_recipe_pairs_each_avatar_with_its_name_and_role() {
    let html = render_element(rsx! { AvatarExamples {} });
    let cards = example(&html, "User Card");
    let faces: Vec<_> = cards.split("astryx-avatar--public").skip(1).collect();
    assert_eq!(faces.len(), 3, "{cards}");
    for (face, name, role, variant) in [
        (faces[0], "Itai Jordaan", "Engineering Lead", "success"),
        (faces[1], "Margot Schroder", "Product Designer", "neutral"),
        (faces[2], "Daniela Gimenez", "Engineering Manager", "error"),
    ] {
        assert!(face.contains(&format!("aria-label=\"{name}\"")), "{face}");
        assert!(face.contains("--_avatar-size:48px;"), "{face}");
        assert!(
            face.contains("<img ") && face.contains("alt=\"\""),
            "{face}"
        );
        assert!(
            face.contains(&format!("data-variant=\"{variant}\"")),
            "{face}"
        );
        let name_position = face.find(&format!(">{name}<")).expect("visible name");
        let role_position = face.find(&format!(">{role}<")).expect("visible role");
        assert!(name_position < role_position, "{face}");
        assert!(face.contains("astryx-text--weight-bold"), "{face}");
        assert!(face.contains("data-color=\"secondary\""), "{face}");
    }
}

#[test]
fn availability_recipe_preserves_names_photos_and_three_status_variants() {
    let html = render_element(rsx! { AvatarExamples {} });
    let statuses = example(&html, "Status Dot");
    let faces: Vec<_> = statuses.split("astryx-avatar--public").skip(1).collect();
    assert_eq!(faces.len(), 3, "{statuses}");
    for (face, name, label, variant) in [
        (faces[0], "Itai Jordaan", "Online", "success"),
        (faces[1], "Margot Schroder", "Offline", "neutral"),
        (faces[2], "Pablo Morales", "Busy", "error"),
    ] {
        assert!(face.contains(&format!("aria-label=\"{name}\"")), "{face}");
        assert!(face.contains("--_avatar-size:128px;"), "{face}");
        assert!(
            face.contains("<img ") && face.contains("alt=\"\""),
            "{face}"
        );
        assert!(face.contains("astryx-avatar__status"), "{face}");
        assert!(face.contains(&format!("aria-label=\"{label}\"")), "{face}");
        assert!(
            face.contains(&format!("data-variant=\"{variant}\"")),
            "{face}"
        );
    }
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
