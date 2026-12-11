use dioxus::prelude::*;

use astryx_dioxus::{Badge, DialogHeader, Icon, IconSize, Link};

#[path = "../examples/showcase/dialog_header.rs"]
mod showcase;

use showcase::DialogHeaderExamples;

fn render<F: FnOnce() -> Element + Clone + 'static>(app: F) -> String {
    let mut dom = VirtualDom::new_with_props(|app: F| app(), app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn catalog_templates_compose_inline_dialog_layout_header_and_secondary_body() {
    let html = render(|| rsx! { DialogHeaderExamples {} });
    for (id, next_id, title, subtitle, has_card) in [
        (
            "dialog-header-template-basic",
            "dialog-header-template-showcase",
            "Invite teammates",
            "Send invitations to join your workspace",
            false,
        ),
        (
            "dialog-header-template-showcase",
            "dialog-header-inline-basic",
            "Edit Profile",
            "Update your personal information",
            true,
        ),
    ] {
        let template = html.split_once(&format!("id=\"{id}\"")).unwrap().1;
        let template = template.split_once(&format!("id=\"{next_id}\"")).unwrap().0;
        let dialog = template.find("astryx-dialog ").unwrap();
        let layout = template.find("astryx-layout ").unwrap();
        let header = template.find("astryx-dialog-header-title-block").unwrap();
        let content = template.find("astryx-layout__content-slot").unwrap();
        assert!(
            dialog < layout && layout < header && header < content,
            "{template}"
        );
        assert!(template[header..content].contains(title), "{template}");
        assert!(template[header..content].contains(subtitle), "{template}");
        assert!(template.contains("<h2 "), "{template}");
        assert_eq!(template.matches("<button ").count(), 1, "{template}");
        assert!(template.contains("aria-label=\"Close\""), "{template}");
        assert!(template.contains("type=\"button\""), "{template}");
        assert!(!template.contains("data-autofocus"), "{template}");
        assert!(
            template[content..].contains("Dialog body content goes here."),
            "{template}"
        );
        assert!(
            template[content..].contains("data-color=\"secondary\""),
            "{template}"
        );
        assert_eq!(
            template[content..].contains("data-variant=\"muted\""),
            has_card,
            "{template}"
        );
    }
}

#[test]
fn inline_basic_recipe_has_title_subtitle_and_no_close_control() {
    let html = render(|| {
        rsx! {
            DialogHeader { title: rsx! { "Delete file?" },
                subtitle: rsx! { "This action cannot be undone." }, is_inline: true,
            }
        }
    });
    assert!(html.contains("<h2 "), "{html}");
    assert!(html.contains("Delete file?"), "{html}");
    assert!(html.contains("This action cannot be undone."), "{html}");
    assert!(!html.contains("<button"), "{html}");
    assert!(!html.contains("data-autofocus"), "{html}");
}

#[test]
fn inline_close_recipe_keeps_settings_and_a_named_non_submit_button() {
    let html = render(|| {
        rsx! {
            DialogHeader { title: rsx! { "Settings" }, is_inline: true,
                on_open_change: |_| {},
            }
        }
    });
    assert!(html.contains("Settings"), "{html}");
    assert_eq!(html.matches("<button ").count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Close\""), "{html}");
    assert!(html.contains("type=\"button\""), "{html}");
    assert!(!html.contains("data-autofocus"), "{html}");
}

#[test]
fn inline_link_recipe_preserves_policy_fragment_and_surrounding_sentence() {
    let html = render(|| {
        rsx! {
            DialogHeader { title: rsx! { "Share conversation" }, is_inline: true,
                subtitle: rsx! {
                    "Anyone with the link can view it. Review the "
                    Link { href: "#sharing-policy", "sharing policy" }
                    " first."
                },
            }
        }
    });
    assert!(html.contains("Share conversation"), "{html}");
    assert!(
        html.contains("Anyone with the link can view it. Review the "),
        "{html}"
    );
    assert!(html.contains("href=\"#sharing-policy\""), "{html}");
    assert!(html.contains("sharing policy"), "{html}");
    assert!(html.contains(" first."), "{html}");
    assert!(!html.contains("<button"), "{html}");
}

#[test]
fn inline_slots_recipe_orders_small_chevron_title_and_badge_without_close() {
    let html = render(|| {
        rsx! {
            DialogHeader { title: rsx! { "Notifications" }, is_inline: true,
                start_content: rsx! { Icon { icon: "chevronLeft", size: IconSize::Small } },
                end_content: rsx! { Badge { label: "3" } },
            }
        }
    });
    let start = html.find("astryx-dialog-header-start-content").unwrap();
    let title = html.find("Notifications").unwrap();
    let end = html.find("astryx-dialog-header-end-content").unwrap();
    let badge = html.find("astryx-badge").unwrap();
    assert!(start < title && title < end && end < badge, "{html}");
    assert!(html[start..title].contains("data-size=\"sm\""), "{html}");
    assert!(
        html[start..title].contains("aria-hidden=\"true\""),
        "{html}"
    );
    assert!(
        html[start..title].contains("d=\"M15 6l-6 6 6 6\""),
        "{html}"
    );
    assert!(html[badge..].contains("title=\"3\""), "{html}");
    assert!(!html.contains("<button"), "{html}");
    assert!(!html.contains("data-compensation"), "{html}");
}
