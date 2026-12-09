use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/avatar_group_overflow.rs"]
mod showcase;

use showcase::AvatarGroupOverflowExamples;

#[test]
fn assigned_showcase_rows_preserve_members_visible_text_and_numeric_count_names() {
    let html = render_element(rsx! { AvatarGroupOverflowExamples {} });
    for heading in [
        "Inline examples",
        "AvatarGroupOverflow — Custom Text",
        "AvatarGroupOverflow — Default Count",
        "Showcase",
        "Team members",
        "Reviewers",
    ] {
        assert!(html.contains(heading), "missing {heading}: {html}");
    }
    let groups: Vec<_> = html.split("class=\"astryx-avatar-group ").skip(1).collect();
    assert_eq!(groups.len(), 6, "{html}");
    // Inline default/custom, Default Count, Custom Text, then the two Showcase rows.
    for (group, (member_count, text, name)) in groups.iter().zip([
        (3, "+2", "2 more"),
        (3, "12+", "12 more"),
        (3, "+2", "2 more"),
        (3, "12+", "12 more"),
        (3, "+5", "5 more"),
        (2, "12+", "12 more"),
    ]) {
        let (members, overflow) = group
            .split_once("class=\"astryx-avatar-group-overflow\"")
            .expect("each example ends in an overflow indicator");
        assert!(members.contains("data-size=\"lg\""), "{members}");
        assert_eq!(
            members.matches("astryx-avatar--public").count(),
            member_count
        );
        let mut previous = 0;
        for member in ["Alex Daniels", "Ann Smith", "Carol Davis"]
            .into_iter()
            .take(member_count)
        {
            let position = members
                .find(&format!("aria-label=\"{member}\""))
                .expect("visible member name");
            assert!(position > previous, "member order: {members}");
            previous = position;
        }
        assert!(!members.contains("Gina Wilson") && !members.contains("Eve Park"));
        if member_count == 2 {
            assert!(!members.contains("Carol Davis"), "{members}");
        }
        let overflow = overflow.split("</span>").next().expect("overflow content");
        assert!(overflow.contains("role=\"img\""), "{overflow}");
        assert!(
            overflow.contains(&format!("aria-label=\"{name}\"")),
            "{overflow}"
        );
        assert!(overflow.ends_with(&format!(">{text}")), "{overflow}");
        assert!(!overflow.contains("tabindex=") && !overflow.contains("data-avatar-item"));
        if text == "12+" {
            assert!(!overflow.contains(">+12"), "{overflow}");
        }
    }
}
