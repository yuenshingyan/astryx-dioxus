use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{IndicatorSize, ItemAlign, RadioList, RadioListItem};

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

#[test]
fn every_alignment_inherits_both_sizes_and_individual_disabled_state() {
    for size in [IndicatorSize::Small, IndicatorSize::Medium] {
        for align in [ItemAlign::Center, ItemAlign::Start, ItemAlign::FirstLine] {
            for is_disabled in [false, true] {
                let mut dom = VirtualDom::new_with_props(
                    |(size, align, is_disabled)| {
                        rsx! {
                            RadioList { label: "Delivery", value: "express", size,
                                RadioListItem { label: rsx! { strong { "Express" } }, value: "express", align, is_disabled }
                                RadioListItem { label: "Standard", value: "standard", align }
                            }
                        }
                    },
                    (size, align, is_disabled),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let rows: Vec<_> = html
                    .split("class=\"astryx-item astryx-radio-list-item ")
                    .skip(1)
                    .collect();
                assert_eq!(rows.len(), 2, "{html}");
                let size_name = match size {
                    IndicatorSize::Small => "sm",
                    IndicatorSize::Medium => "md",
                };
                let align_name = match align {
                    ItemAlign::Center => "center",
                    ItemAlign::Start => "start",
                    ItemAlign::FirstLine => "first-line",
                };
                for (index, row) in rows.iter().enumerate() {
                    let tag = row.split('>').next().unwrap();
                    let input = row
                        .split_once("<input ")
                        .unwrap()
                        .1
                        .split('>')
                        .next()
                        .unwrap();
                    assert_eq!(attribute(tag, "data-size"), Some(size_name));
                    assert_eq!(attribute(tag, "data-align"), Some(align_name));
                    assert_eq!(input.contains(" checked"), index == 0);
                    assert_eq!(input.contains(" disabled"), index == 0 && is_disabled);
                    assert_eq!(
                        attribute(input, "value"),
                        Some(if index == 0 { "express" } else { "standard" })
                    );
                    assert_eq!(attribute(input, "aria-label"), None);
                    let label_id = attribute(input, "aria-labelledby").unwrap();
                    let label_markup = if index == 0 {
                        "<strong>Express</strong>"
                    } else {
                        "Standard"
                    };
                    assert!(
                        html.contains(&format!("id=\"{label_id}\">{label_markup}</span>")),
                        "{html}"
                    );
                }
            }
        }
    }
}
