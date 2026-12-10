use std::num::NonZeroU32;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    MetadataList, MetadataListColumns, MetadataListItem, MetadataListLabelConfig,
    MetadataListLabelPosition, MetadataListOrientation, Token,
};

use showcase::MetadataListExamples;

#[path = "../examples/showcase/metadata_list.rs"]
mod showcase;

#[test]
fn column_and_position_matrix_resolves_native_pair_structure() {
    for columns in [
        MetadataListColumns::Single,
        MetadataListColumns::Multi,
        MetadataListColumns::Fixed(NonZeroU32::new(1).unwrap()),
        MetadataListColumns::Fixed(NonZeroU32::new(3).unwrap()),
        MetadataListColumns::Fixed(NonZeroU32::new(11).unwrap()),
    ] {
        for orientation in [
            MetadataListOrientation::Vertical,
            MetadataListOrientation::Horizontal,
        ] {
            for position in [
                None,
                Some(MetadataListLabelPosition::Start),
                Some(MetadataListLabelPosition::Top),
            ] {
                let is_multi = match columns {
                    MetadataListColumns::Single => false,
                    MetadataListColumns::Multi => true,
                    MetadataListColumns::Fixed(count) => count.get() > 1,
                };
                let is_horizontal = orientation == MetadataListOrientation::Horizontal;
                let is_stacked = is_horizontal
                    || position.map_or(is_multi, |value| value == MetadataListLabelPosition::Top);
                let html = render_element(rsx! { MetadataList {
                    columns, orientation, label: MetadataListLabelConfig { position, width: None },
                    MetadataListItem { label: "Owner", "Joey" }
                    MetadataListItem { label: "Status", "Active" }
                } });
                assert_eq!(html.matches("<dt ").count(), 2, "{html}");
                assert_eq!(html.matches("<dd ").count(), 2, "{html}");
                assert_eq!(
                    html.matches("astryx-metadata-list-item--stacked").count(),
                    if is_stacked { 2 } else { 0 },
                    "{columns:?}, {orientation:?}, {position:?}: {html}"
                );
                let (_, list) = html.split_once("<dl").unwrap();
                let (_, contents) = list.split_once('>').unwrap();
                assert_eq!(contents.starts_with("<div "), is_stacked, "{html}");
                assert!(contents.contains(">Owner</dt><dd "), "{html}");
                if is_horizontal {
                    assert!(
                        html.contains("astryx-metadata-list__items--horizontal"),
                        "{html}"
                    );
                    assert!(!html.contains("grid-template-columns"), "{html}");
                } else if let MetadataListColumns::Fixed(count) = columns {
                    assert!(
                        html.contains(&format!("data-columns=\"{count}\"")),
                        "{html}"
                    );
                    if count.get() > 1 {
                        let tracks = if is_stacked {
                            "1fr"
                        } else {
                            "auto minmax(0, 1fr)"
                        };
                        assert!(
                            html.contains(&format!(
                                "grid-template-columns:repeat({count}, {tracks})"
                            )),
                            "{html}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn collapse_limit_is_runtime_data_including_zero_and_horizontal_override() {
    for limit in [0, 1, 5, 8, 13] {
        for orientation in [
            MetadataListOrientation::Vertical,
            MetadataListOrientation::Horizontal,
        ] {
            let html = render_element(rsx! { MetadataList {
                orientation, max_num_of_items: limit, show_more_label: "More fields",
                for index in 0..8 {
                    MetadataListItem { key: "{index}", label: format!("Field {index}"), "Value" }
                }
            } });
            let has_toggle = orientation == MetadataListOrientation::Vertical && limit < 8;
            let visible_count = if has_toggle { limit } else { 8 };
            assert_eq!(html.matches("<dt ").count(), visible_count, "{html}");
            assert_eq!(html.matches("<dd ").count(), visible_count, "{html}");
            assert_eq!(html.contains("<button"), has_toggle, "{html}");
            assert_eq!(
                html.contains("aria-expanded=\"false\""),
                has_toggle,
                "{html}"
            );
            assert_eq!(html.contains("More fields"), has_toggle, "{html}");
            assert!(!html.contains("Show more"), "{html}");
        }
    }
}

#[test]
fn rich_tokens_remain_inside_native_definitions_in_both_orientations() {
    for orientation in [
        MetadataListOrientation::Vertical,
        MetadataListOrientation::Horizontal,
    ] {
        let html = render_element(rsx! { MetadataList { orientation,
            MetadataListItem { label: "Tags",
                Token { label: "component" }
                Token { label: "xds" }
            }
            MetadataListItem { label: "Owner", "Joey" }
        } });
        assert_eq!(html.matches("<dt ").count(), 2, "{html}");
        assert_eq!(html.matches("<dd ").count(), 2, "{html}");
        let (term, after_term) = html.split_once("</dt>").unwrap();
        assert!(term.ends_with(">Tags"), "{html}");
        assert!(after_term.starts_with("<dd "), "{html}");
        let (definition, rest) = after_term.split_once("</dd>").unwrap();
        assert_eq!(
            definition.matches("class=\"astryx-token ").count(),
            2,
            "{html}"
        );
        assert!(
            definition.contains("component") && definition.contains("xds"),
            "{html}"
        );
        assert!(
            rest.contains(">Owner</dt>") && rest.contains(">Joey</dd>"),
            "{html}"
        );
        assert!(
            !html.contains("role="),
            "native semantics must not be replaced: {html}"
        );
    }
}

#[test]
fn assigned_showcase_examples_render_pinned_rows_and_real_tokens() {
    let html = render_element(rsx! { MetadataListExamples {} });
    for (id, heading, expected_rows) in [
        ("showcase", "MetadataList", 3),
        ("multi", "MetadataList — Multi-Column", 6),
    ] {
        assert!(html.contains(&format!("<h3>{heading}</h3>")), "{html}");
        let (_, example) = html
            .split_once(&format!("id=\"metadata-list-{id}\""))
            .unwrap();
        let (list, _) = example.split_once("</dl>").unwrap();
        assert_eq!(list.matches("<dt ").count(), expected_rows, "{list}");
        assert_eq!(list.matches("<dd ").count(), expected_rows, "{list}");
        for (label, value) in [
            ("Name", "MetadataList"),
            ("Status", "Active"),
            ("Owner", "Joey"),
        ] {
            assert!(list.contains(&format!(">{label}</dt>")), "{list}");
            assert!(list.contains(&format!(">{value}</dd>")), "{list}");
        }
        if id == "multi" {
            assert!(
                list.contains("astryx-metadata-list__items--multi"),
                "{list}"
            );
            assert_eq!(
                list.matches("astryx-metadata-list-item--stacked").count(),
                6,
                "{list}"
            );
            let (_, tags) = list.split_once(">Tags</dt>").unwrap();
            let (definition, _) = tags.split_once("</dd>").unwrap();
            assert_eq!(
                definition.matches("class=\"astryx-token ").count(),
                2,
                "{definition}"
            );
            assert!(
                definition.contains("component") && definition.contains("xds"),
                "{definition}"
            );
            assert!(
                list.contains(">Created</dt>") && list.contains(">Jan 15, 2026</dd>"),
                "{list}"
            );
            assert!(
                list.contains(">Priority</dt>") && list.contains(">Tier 1</dd>"),
                "{list}"
            );
        }
    }
}

#[test]
fn show_more_is_present_only_above_the_three_item_threshold() {
    for (item_count, visible_count, has_toggle) in [(2, 2, false), (3, 3, false), (4, 3, true)] {
        let html = render_element(rsx! { MetadataList { max_num_of_items: 3,
            for index in 0..item_count {
                MetadataListItem { key: "{index}", label: format!("Key {index}"), "Value {index}" }
            }
        } });
        assert_eq!(html.matches("<dt ").count(), visible_count, "{html}");
        assert_eq!(html.matches("<dd ").count(), visible_count, "{html}");
        assert_eq!(html.contains("<button"), has_toggle, "{html}");
        assert_eq!(
            html.contains("aria-expanded=\"false\""),
            has_toggle,
            "{html}"
        );
        assert_eq!(html.contains("Show more"), has_toggle, "{html}");
        assert!(!html.contains("Key 3"), "{html}");
    }
}
