use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    MetadataList, MetadataListItem, MetadataListLabelConfig, MetadataListLabelPosition,
    MetadataListOrientation,
};

#[test]
fn inline_term_and_value_are_direct_siblings() {
    let html = render_element(rsx! { dl {
        MetadataListItem { label: "Owner", id: "term", test_id: "owner",
            icon: rsx! { span { "Icon" } }, a { href: "#", "Alice" }
        }
    } });
    assert!(
        html.starts_with("<dl><dt") && html.ends_with("</dd></dl>"),
        "{html}"
    );
    assert!(
        html.contains("data-testid=\"owner-label\" id=\"term\""),
        "{html}"
    );
    assert!(
        html.contains("</dt><dd") && html.contains("data-testid=\"owner-value\"><a"),
        "{html}"
    );
    assert!(
        html.contains(
            "><span class=\"astryx-metadata-list-item__icon\"><span>Icon</span></span>Owner</dt>"
        ),
        "{html}"
    );
}

#[test]
fn parent_layout_routes_caller_inputs_to_only_the_item_target() {
    for (orientation, position, is_stacked) in [
        (
            MetadataListOrientation::Vertical,
            MetadataListLabelPosition::Start,
            false,
        ),
        (
            MetadataListOrientation::Vertical,
            MetadataListLabelPosition::Top,
            true,
        ),
        (
            MetadataListOrientation::Horizontal,
            MetadataListLabelPosition::Start,
            true,
        ),
    ] {
        let html = render_element(rsx! {
            MetadataList { orientation, label: MetadataListLabelConfig { position: Some(position), width: None },
                MetadataListItem { label: "Owner", test_id: "fallback", "data-testid": "owner",
                    class: "caller", style: "outline-offset:3px", id: "target", lang: "en",
                    attributes: vec![
                        Attribute::new("class", "raw", None, false),
                        Attribute::new("outline-offset", "0px", Some("style"), false),
                        Attribute::new("style", "outline-offset:1px;color:inherit", None, false),
                        Attribute::new("opacity", 0.8, Some("style"), false),
                        Attribute::new("order", 0, Some("style"), false),
                        Attribute::new("font-size", Option::<String>::None, Some("style"), false),
                    ],
                    icon: rsx! { if false { span { "Absent" } } },
                    a { href: "/people/alice", "Alice" }
                }
            }
        });
        let (_, list) = html.split_once("<dl").unwrap();
        let (_, contents) = list.split_once('>').unwrap();
        let (opening_tag, cells) = contents.split_once('>').unwrap();
        assert!(
            opening_tag.starts_with(if is_stacked { "<div " } else { "<dt " }),
            "{html}"
        );
        assert!(
            opening_tag.contains("class=\"astryx-metadata-list-item ")
                && opening_tag.contains(" raw caller\""),
            "{html}"
        );
        assert_eq!(html.matches(" style=").count(), 1, "{html}");
        assert!(
            opening_tag.contains(
                "style=\"outline-offset:0px;outline-offset:1px;color:inherit;opacity:0.8;order:0;outline-offset:3px\""
            ),
            "{html}"
        );
        assert!(
            opening_tag.contains("id=\"target\"") && opening_tag.contains("lang=\"en\""),
            "{html}"
        );
        assert!(
            !cells.contains(" id=\"target\"")
                && !cells.contains(" raw caller")
                && !cells.contains(" style="),
            "{html}"
        );
        assert!(
            !html.contains("fallback") && !html.contains("__icon"),
            "{html}"
        );
        if is_stacked {
            assert!(
                opening_tag.contains("data-testid=\"owner\"") && !cells.contains("data-testid"),
                "{html}"
            );
            assert!(
                cells.starts_with("<dt ")
                    && cells.contains(">Owner</dt><dd ")
                    && cells.ends_with("</dd></div></dl></div>"),
                "{html}"
            );
        } else {
            assert!(
                opening_tag.contains("data-testid=\"owner-label\"")
                    && cells.starts_with("Owner</dt><dd ")
                    && cells.contains("data-testid=\"owner-value\""),
                "{html}"
            );
        }
        assert!(
            cells.contains("<a href=\"/people/alice\">Alice</a></dd>"),
            "{html}"
        );
    }
}

#[test]
fn empty_test_id_is_only_retained_on_the_stacked_wrapper() {
    let html = render_element(rsx! {
        MetadataList {
            MetadataListItem { label: "Inline", test_id: "", "Value" }
        }
        MetadataList { orientation: MetadataListOrientation::Horizontal,
            MetadataListItem { label: "Stacked", test_id: "", "Value" }
        }
    });
    assert_eq!(html.matches("data-testid=").count(), 1, "{html}");
    assert!(html.contains("data-testid=\"\"><dt"), "{html}");
}
