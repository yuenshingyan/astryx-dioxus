use astryx_dioxus::{Text, TextColor, TextDisplay, TextSize, TextTag, TextType, TextWeight};
use dioxus::prelude::*;

fn render_element<F: FnOnce() -> Element + Clone + 'static>(render: F) -> String {
    let mut dom = VirtualDom::new_with_props(|render: F| render(), render);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn text_types() -> [TextType; 10] {
    [
        TextType::BODY,
        TextType::LARGE,
        TextType::LABEL,
        TextType::SUPPORTING,
        TextType::CODE,
        TextType::DISPLAY_1,
        TextType::DISPLAY_2,
        TextType::DISPLAY_3,
        TextType::INHERIT,
        TextType::new("closure-caption").unwrap(),
    ]
}

#[test]
fn every_size_preserves_every_type_and_its_default_color() {
    for text_type in text_types() {
        for (size, spelling) in [
            (TextSize::FourExtraSmall, "4xs"),
            (TextSize::ThreeExtraSmall, "3xs"),
            (TextSize::TwoExtraSmall, "2xs"),
            (TextSize::ExtraSmall, "xsm"),
            (TextSize::Small, "sm"),
            (TextSize::Base, "base"),
            (TextSize::Large, "lg"),
            (TextSize::ExtraLarge, "xl"),
            (TextSize::TwoExtraLarge, "2xl"),
            (TextSize::ThreeExtraLarge, "3xl"),
            (TextSize::FourExtraLarge, "4xl"),
        ] {
            let expected_type = text_type.as_str().to_string();
            let baseline = text_type.baseline().to_string();
            let expected_color = if text_type == TextType::SUPPORTING {
                "secondary"
            } else {
                "primary"
            };
            let text_type = text_type.clone();
            let html = render_element(move || rsx! { Text { text_type, size, "Sample" } });
            for expected in [
                format!("data-type=\"{expected_type}\""),
                format!("astryx-text--type-{baseline}"),
                format!("data-size=\"{spelling}\""),
                format!("astryx-text--size-{spelling}"),
                format!("data-color=\"{expected_color}\""),
                format!("astryx-text--color-{expected_color}"),
            ] {
                assert!(html.contains(&expected), "{expected}: {html}");
            }
            assert!(!html.contains("astryx-text--weight-"), "{html}");
        }
    }
}

#[test]
fn size_rules_only_override_font_size_and_follow_type_rules() {
    // This guards the CSS contract, not raster appearance or computed cascade
    // under arbitrary consumer theme styles.
    let css = include_str!("../assets/styles/components/typography-link.css");
    let last_type = css.find(".astryx-text--type-inherit {").unwrap();
    for (size, token) in [
        ("4xs", "4xs"),
        ("3xs", "3xs"),
        ("2xs", "2xs"),
        ("xsm", "xs"),
        ("sm", "sm"),
        ("base", "base"),
        ("lg", "lg"),
        ("xl", "xl"),
        ("2xl", "2xl"),
        ("3xl", "3xl"),
        ("4xl", "4xl"),
    ] {
        let selector = format!(".astryx-text--size-{size} {{");
        let (before, after) = css.split_once(&selector).unwrap();
        let declarations = after.split_once('}').unwrap().0.trim();
        assert_eq!(
            declarations,
            format!("font-size: var(--font-size-{token});")
        );
        assert!(before.len() > last_type, "{selector} must follow types");
    }
    for text_type in text_types().into_iter().take(8) {
        let name = text_type.as_str();
        let selector = format!(".astryx-text--type-{name} {{");
        let rule = css
            .split_once(&selector)
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        assert!(rule.contains(&format!("line-height: var(--text-{name}-leading);")));
        assert!(rule.contains(&format!("font-weight: var(--text-{name}-weight);")));
        if text_type == TextType::CODE {
            assert!(rule.contains("font-family: var(--font-family-code);"));
        }
    }
}

#[test]
fn explicit_builtin_and_custom_colors_override_all_type_defaults() {
    for text_type in text_types() {
        for (color, spelling, baseline) in [
            (TextColor::PRIMARY, "primary", "primary"),
            (TextColor::SECONDARY, "secondary", "secondary"),
            (TextColor::DISABLED, "disabled", "disabled"),
            (TextColor::PLACEHOLDER, "placeholder", "placeholder"),
            (TextColor::ACCENT, "accent", "accent"),
            (TextColor::INHERIT, "inherit", "inherit"),
            (
                TextColor::new("closure-brand").unwrap(),
                "closure-brand",
                "primary",
            ),
        ] {
            let text_type = text_type.clone();
            let html = render_element(move || rsx! { Text { text_type, color, "Sample" } });
            assert!(
                html.contains(&format!("data-color=\"{spelling}\"")),
                "{html}"
            );
            assert!(
                html.contains(&format!("astryx-text--color-{baseline}")),
                "{html}"
            );
            assert_eq!(html.matches("astryx-text--color-").count(), 1, "{html}");
        }
    }
}

#[test]
fn weight_display_and_tag_are_independent_of_type() {
    for text_type in text_types() {
        for (weight, spelling) in [
            (TextWeight::Normal, "normal"),
            (TextWeight::Medium, "medium"),
            (TextWeight::Semibold, "semibold"),
            (TextWeight::Bold, "bold"),
        ] {
            for (display, display_class) in [
                (TextDisplay::Inline, "inline"),
                (TextDisplay::Block, "block"),
            ] {
                for (tag, element) in [
                    (TextTag::Span, "span"),
                    (TextTag::P, "p"),
                    (TextTag::Div, "div"),
                    (TextTag::Label, "label"),
                ] {
                    let expected_type = text_type.as_str().to_string();
                    let text_type = text_type.clone();
                    let html = render_element(move || {
                        rsx! { Text { text_type, weight, display, tag, "Sample" } }
                    });
                    assert!(html.starts_with(&format!("<{element} ")), "{html}");
                    assert!(html.ends_with(&format!(">Sample</{element}>")), "{html}");
                    assert!(
                        html.contains(&format!("data-type=\"{expected_type}\"")),
                        "{html}"
                    );
                    assert!(
                        html.contains(&format!("astryx-text--weight-{spelling}")),
                        "{html}"
                    );
                    assert!(
                        html.contains(&format!("astryx-text--{display_class}")),
                        "{html}"
                    );
                }
            }
        }
    }
    let html = render_element(|| rsx! { Text { "Default" } });
    assert!(html.starts_with("<span "), "{html}");
    assert!(html.contains("astryx-text--inline"), "{html}");
    assert!(!html.contains("astryx-text--weight-"), "{html}");
}
