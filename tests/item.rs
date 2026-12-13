use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{Item, ItemAlign, ItemTag};

#[path = "../examples/showcase/item.rs"]
mod showcase;

fn render_recipe(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn item_examples_mounts_catalog_recipes_including_metadata() {
    let html = render_recipe(showcase::ItemExamples);
    for id in [
        "item-basic-recipe",
        "item-document-tabs-recipe",
        "item-showcase-recipe",
        "item-media-recipe",
        "item-metadata-recipe",
    ] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    }
}

#[test]
fn basic_recipe_has_three_descriptions_and_trailing_timestamps() {
    let html = render_recipe(showcase::ItemBasicItem);
    assert_eq!(
        html.matches("astryx-item__description").count(),
        3,
        "{html}"
    );
    assert_eq!(html.matches("astryx-item__end").count(), 3, "{html}");
    let positions = [
        "Quarterly planning",
        "Agenda, notes, and action items",
        "Today",
        "Customer research",
        "Interview notes from the latest study",
        "Yesterday",
        "Launch checklist",
        "Remaining tasks before release",
        "Fri",
    ]
    .map(|text| html.find(text).unwrap());
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    assert!(!html.contains("<button"), "{html}");
}

#[test]
fn document_tabs_recipe_has_compact_actions_file_glyphs_and_external_add() {
    let html = render_recipe(showcase::ItemDocumentTabs);
    assert!(html.contains("role=\"group\""), "{html}");
    assert!(html.contains("aria-label=\"Open documents\""), "{html}");
    assert_eq!(
        html.matches("data-density=\"compact\"").count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches("data-selected=\"selected\"").count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("aria-current=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("astryx-item__start").count(), 3, "{html}");
    assert_eq!(html.matches("role=\"separator\"").count(), 2, "{html}");
    assert_eq!(html.matches("astryx-item-demo__close").count(), 3, "{html}");
    for name in ["Project brief", "Research notes", "Interaction prototype"] {
        assert!(
            html.contains(&format!("aria-label=\"Close {name}\"")),
            "{html}"
        );
    }
    let add = html.find("id=\"item-document-add\"").unwrap();
    assert!(
        add > html.rfind("astryx-item-demo__close").unwrap(),
        "{html}"
    );
    assert!(html.contains("aria-label=\"New document\""), "{html}");
}

#[test]
fn showcase_recipe_composes_avatar_badge_icons_and_metadata() {
    let html = render_recipe(showcase::ItemShowcase);
    for text in [
        "Alice Johnson",
        "Engineering Lead",
        "Admin",
        "Build completed successfully",
        "Pipeline #4521 — all 42 tests passed",
        "5h ago",
        "design-spec.pdf",
        "Modified 2 hours ago",
        "2.4 MB",
        "Compact menu item",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert_eq!(html.matches("astryx-item__start").count(), 4, "{html}");
    assert_eq!(html.matches("astryx-item__end").count(), 3, "{html}");
    assert_eq!(html.matches("astryx-item__action").count(), 4, "{html}");
    assert!(html.contains("data-selected=\"selected\""), "{html}");
    assert!(html.contains("--_avatar-size:40px"), "{html}");
}

#[test]
fn media_recipe_leads_with_two_avatars_and_an_icon() {
    let html = render_recipe(showcase::ItemWithMedia);
    for text in [
        "Ada Lovelace",
        "Design systems engineer",
        "Owner",
        "Grace Hopper",
        "Compiler platform",
        "Online",
        "Review handoff notes",
        "Updated guidance is ready for the team",
        "New",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert_eq!(html.matches("astryx-item__start").count(), 3, "{html}");
    assert_eq!(html.matches("astryx-item__end").count(), 3, "{html}");
    assert_eq!(html.matches("astryx-item__action").count(), 3, "{html}");
    assert_eq!(html.matches("--_avatar-size:24px").count(), 2, "{html}");
}

#[test]
fn metadata_recipe_preserves_status_text_tones_slots_and_states() {
    let html = render_recipe(showcase::ItemWithMetadata);
    let rows: Vec<_> = html.split("class=\"astryx-item ").skip(1).collect();
    assert_eq!(rows.len(), 3, "{html}");
    for (row, (label, description, end, tone, state)) in rows.iter().zip([
        (
            "Build passed",
            "Production deploy completed",
            "2m ago",
            "success",
            None,
        ),
        (
            "High memory usage",
            "Worker pool is above the warning threshold",
            "Warning",
            "warning",
            Some("data-highlighted=\"highlighted\""),
        ),
        (
            "Sync failed",
            "Retry after checking service credentials",
            "Action",
            "error",
            Some("data-selected=\"selected\""),
        ),
    ]) {
        let positions = [
            "astryx-item__start",
            label,
            description,
            "astryx-item__end",
            end,
        ]
        .map(|text| row.find(text).unwrap());
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{row}");
        assert!(
            row.contains(&format!("color:var(--color-icon-{tone})")),
            "{row}"
        );
        for attribute in [
            "data-highlighted=\"highlighted\"",
            "data-selected=\"selected\"",
        ] {
            assert_eq!(row.contains(attribute), state == Some(attribute), "{row}");
        }
        assert!(row.contains("aria-hidden=\"true\""), "{row}");
        assert!(
            !row.contains("tabindex") && !row.contains("<button") && !row.contains("<a "),
            "{row}"
        );
    }
    assert_eq!(html.matches("astryx-badge ").count(), 2, "{html}");
    assert!(rows[0].contains("astryx-item-demo__metadata"), "{html}");
    assert!(rows[1].contains("data-variant=\"warning\""), "{html}");
    assert!(rows[2].contains("data-variant=\"error\""), "{html}");
}

#[test]
fn static_row_preserves_slot_order_and_native_root() {
    let html = render_element(rsx! {
        Item { id: "row", tag: ItemTag::Li, align: ItemAlign::FirstLine,
            marker: rsx! { span { "Marker" } }, start_content: rsx! { span { "Start" } },
            label: rsx! { strong { "Title" } }, description: Some("Details".into()),
            end_content: rsx! { button { "Action" } },
        }
    });
    assert!(
        html.starts_with("<li ") && html.contains("id=\"row\""),
        "{html}"
    );
    assert!(
        !html.contains("tabindex") && html.matches("<button").count() == 1,
        "{html}"
    );
    let positions =
        ["Marker", "Start", "Title", "Details", "Action"].map(|text| html.find(text).unwrap());
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
}
