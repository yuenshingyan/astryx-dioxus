use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{MetadataList, MetadataListItem, MetadataListOrientation, Token};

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
