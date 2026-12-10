use astryx_dioxus::{Heading, HeadingLevel, HeadingType, TextWeight};
use dioxus::prelude::*;

fn render(
    level: HeadingLevel,
    heading_type: Option<HeadingType>,
    weight: Option<TextWeight>,
) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(level, heading_type, weight)| {
            rsx! { Heading { level, heading_type, weight, "Heading Ag 123" } }
        },
        (level, heading_type, weight),
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn all_levels_types_and_weights_preserve_native_semantics_and_override_metadata() {
    let types = [
        None,
        Some(HeadingType::DISPLAY_1),
        Some(HeadingType::DISPLAY_2),
        Some(HeadingType::DISPLAY_3),
        Some(HeadingType::new("closure-hero").unwrap()),
    ];
    let weights = [
        None,
        Some(TextWeight::Normal),
        Some(TextWeight::Medium),
        Some(TextWeight::Semibold),
        Some(TextWeight::Bold),
    ];
    for number in 1..=6 {
        let level = HeadingLevel::try_from(number).unwrap();
        for heading_type in &types {
            for weight in weights {
                let html = render(level, heading_type.clone(), weight);
                assert!(html.starts_with(&format!("<h{number} ")), "{html}");
                assert!(html.ends_with(&format!("Heading Ag 123</h{number}>")));
                assert!(html.contains(&format!("astryx-heading--level-{number}")));
                assert!(!html.contains("aria-level="));
                assert!(!html.contains("role="));
                match heading_type {
                    Some(value) => {
                        let name = value.as_str();
                        assert!(html.contains(&format!("data-type=\"{name}\"")), "{html}");
                        assert_eq!(
                            html.contains(&format!("astryx-text--type-{name}")),
                            name != "closure-hero",
                            "custom theme names must retain the level baseline: {html}"
                        );
                    }
                    None => assert!(!html.contains("data-type=")),
                }
                match weight {
                    Some(value) => {
                        let name = value.as_str();
                        assert!(html.contains(&format!("data-weight=\"{name}\"")), "{html}");
                        assert!(
                            html.contains(&format!("astryx-text--weight-{name}")),
                            "{html}"
                        );
                    }
                    None => assert!(!html.contains("data-weight=")),
                }
            }
        }
    }
}
