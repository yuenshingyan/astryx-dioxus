use std::cell::Cell;
use std::rc::Rc;

use astryx_dioxus::{
    Heading, HeadingLevel, HeadingType, LayerPlacement, TextColor, TextDisplay, TextJustify,
    TextWeight, TextWrap, WordBreak,
};
use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

fn render<F: FnOnce() -> Element + Clone + 'static>(render: F) -> String {
    let mut dom = VirtualDom::new_with_props(|render: F| render(), render);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn native_levels_have_required_baseline_and_no_synthetic_semantics() {
    for number in 1..=6 {
        let level = HeadingLevel::try_from(number).unwrap();
        assert_eq!(level.number(), number);
        let html = render(move || rsx! { Heading { level, "Title" } });
        assert!(html.starts_with(&format!("<h{number} ")), "{html}");
        assert!(html.ends_with(&format!("Title</h{number}>")), "{html}");
        assert!(html.contains(&format!("astryx-heading--level-{number}")));
        assert!(html.contains(&format!("data-level={number}")), "{html}");
        assert!(html.contains("data-color=\"primary\""));
        assert!(html.contains("astryx-text--block"));
        for forbidden in [
            "aria-level",
            "role=",
            "tabindex",
            "title=",
            "data-type=",
            "data-weight=",
            "aria-describedby",
            "astryx-text--single-line",
            "astryx-text--multi-line",
            "astryx-text--capsize",
            "astryx-text--strikethrough",
        ] {
            assert!(!html.contains(forbidden), "{forbidden}: {html}");
        }
    }
    for number in [0, 7, 255] {
        assert!(HeadingLevel::try_from(number).is_err());
    }
}

#[test]
fn visual_types_and_weights_do_not_change_outline() {
    for heading_type in [
        HeadingType::DISPLAY_1,
        HeadingType::DISPLAY_2,
        HeadingType::DISPLAY_3,
    ] {
        let name = heading_type.as_str().to_string();
        let html = render(move || {
            rsx! {
                Heading { level: HeadingLevel::Two, heading_type: heading_type.clone(), weight: TextWeight::Bold, "Hero" }
            }
        });
        assert!(html.starts_with("<h2 "));
        assert!(html.contains(&format!("data-type=\"{name}\"")));
        assert!(html.contains(&format!("astryx-text--type-{name}")));
        assert!(html.contains("data-weight=\"bold\""));
        assert!(html.contains("astryx-text--weight-bold"));
        assert!(!html.contains("aria-level"));
    }
    let html = render(|| {
        rsx! {
            Heading { level: HeadingLevel::Three, heading_type: HeadingType::new("hero").unwrap(), color: TextColor::new("brand").unwrap(), "Custom" }
        }
    });
    for expected in [
        "data-type=\"hero\"",
        "data-color=\"brand\"",
        "astryx-heading--level-3",
        "astryx-text--color-primary",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("astryx-text--type-hero"));
    assert!(HeadingType::new("").is_err());
    assert!(HeadingType::new("bad name").is_err());
}

#[test]
fn all_weight_color_and_wrap_options_reach_the_heading() {
    for weight in [
        TextWeight::Normal,
        TextWeight::Medium,
        TextWeight::Semibold,
        TextWeight::Bold,
    ] {
        let html = render(move || rsx! { Heading { level: HeadingLevel::Two, weight, "Title" } });
        let name = weight.as_str();
        assert!(html.contains(&format!("data-weight=\"{name}\"")), "{html}");
        assert!(
            html.contains(&format!("astryx-text--weight-{name}")),
            "{html}"
        );
    }
    for color in [
        TextColor::PRIMARY,
        TextColor::SECONDARY,
        TextColor::DISABLED,
        TextColor::PLACEHOLDER,
        TextColor::ACCENT,
        TextColor::INHERIT,
    ] {
        let name = color.as_str().to_owned();
        let html = render(move || {
            rsx! { Heading { level: HeadingLevel::Two, color: color.clone(), "Title" } }
        });
        assert!(html.contains(&format!("data-color=\"{name}\"")), "{html}");
        assert!(
            html.contains(&format!("astryx-text--color-{name}")),
            "{html}"
        );
    }
    for text_wrap in [
        TextWrap::Wrap,
        TextWrap::NoWrap,
        TextWrap::Balance,
        TextWrap::Pretty,
    ] {
        let html =
            render(move || rsx! { Heading { level: HeadingLevel::Two, text_wrap, "Title" } });
        assert!(
            html.contains(&format!("astryx-text--wrap-{}", text_wrap.as_str())),
            "{html}"
        );
    }
}

#[test]
fn accessibility_override_and_raw_caller_precedence() {
    for native in 1..=6 {
        for outline in 1..=6 {
            let level = HeadingLevel::try_from(native).unwrap();
            let accessibility_level = HeadingLevel::try_from(outline).unwrap();
            let html = render(move || rsx! { Heading { level, accessibility_level, "Outline" } });
            assert!(html.starts_with(&format!("<h{native} ")), "{html}");
            if native == outline {
                assert!(!html.contains("aria-level="), "{html}");
            } else {
                assert_eq!(html.matches("aria-level=").count(), 1, "{html}");
                assert!(html.contains(&format!("aria-level={outline}")), "{html}");
            }
        }
    }
    let caller = render(|| {
        rsx! {
            Heading { level: HeadingLevel::Two, accessibility_level: HeadingLevel::Three, "aria-level": "4", "Caller" }
        }
    });
    assert!(caller.contains("aria-level=\"4\""), "{caller}");
    assert_eq!(caller.matches("aria-level=").count(), 1, "{caller}");
}

#[test]
fn removing_caller_aria_level_restores_the_typed_override_on_the_same_root() {
    type Outline = (HeadingLevel, Option<&'static str>);
    let outline = Rc::new(Cell::new((HeadingLevel::Three, Some("4"))));
    let mut dom = VirtualDom::new_with_props(
        |outline: Rc<Cell<Outline>>| {
            let (accessibility_level, caller_level) = outline.get();
            let attributes: Vec<_> = caller_level
                .map(|value| Attribute::new("aria-level", value, None, false))
                .into_iter()
                .collect();
            rsx! {
                Heading { level: HeadingLevel::Two, accessibility_level, attributes,
                    id: "outline", heading_type: HeadingType::DISPLAY_1, "Title"
                }
            }
        },
        outline.clone(),
    );
    let initial = dom.rebuild_to_vec();
    let root = initial.edits.iter().find_map(|edit| match edit {
        Mutation::SetAttribute {
            name: "id",
            value: AttributeValue::Text(value),
            id,
            ..
        } if value == "outline" => Some(*id),
        _ => None,
    });
    let root = root.expect("heading ID mutation");

    for (next, expected) in [
        ((HeadingLevel::Three, None), AttributeValue::Int(3)),
        (
            (HeadingLevel::Three, Some("4")),
            AttributeValue::Text("4".to_string()),
        ),
        ((HeadingLevel::Three, None), AttributeValue::Int(3)),
        ((HeadingLevel::Two, None), AttributeValue::None),
    ] {
        outline.set(next);
        dom.mark_dirty(ScopeId::APP);
        let changes = dom.render_immediate_to_vec();
        let outline_edits: Vec<_> = changes
            .edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::SetAttribute {
                    name: "aria-level",
                    value,
                    id,
                    ..
                } => Some((*id, value)),
                _ => None,
            })
            .collect();
        assert_eq!(outline_edits, [(root, &expected)], "outline {next:?}");
    }
}

#[test]
fn clamp_and_shared_layout_precedence() {
    let html = render(|| {
        rsx! {
            Heading {
                level: HeadingLevel::Two, max_lines: 3, display: TextDisplay::Inline,
                style: "opacity:0.5;-webkit-line-clamp:5", class: "consumer",
                text_wrap: TextWrap::Balance, justify: TextJustify::End,
                has_capsize: true, has_strikethrough: true,
                "Rich " strong { "text" }
            }
        }
    });
    for expected in [
        "astryx-text--multi-line",
        "astryx-text--break-word",
        "astryx-text--capsize",
        "astryx-text--wrap-balance",
        "astryx-text--justify-end",
        "astryx-text--strikethrough",
        "consumer",
        "opacity:0.5;-webkit-line-clamp:5;-webkit-line-clamp:3",
        "<strong>text</strong>",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    let single = render(|| {
        rsx! { Heading { level: HeadingLevel::One, max_lines: 1, display: TextDisplay::Inline, "Full text" } }
    });
    assert!(single.contains("astryx-text--single-line"));
    assert!(!single.contains("astryx-text--inline"));
    assert!(single.contains("astryx-text--break-all"));
    assert!(!single.contains("title="));
    let custom = render(
        || rsx! { Heading { level: HeadingLevel::One, max_lines: 1, word_break: WordBreak::BreakWord, "Full text" } },
    );
    assert!(custom.contains("astryx-text--break-word"));
    let inline = render(
        || rsx! { Heading { level: HeadingLevel::Four, display: TextDisplay::Inline, word_break: WordBreak::BreakAll, "Inline" } },
    );
    assert!(inline.contains("astryx-text--inline"));
    assert!(!inline.contains("astryx-text--break-all"));
}

#[test]
fn decoration_flags_are_independent_and_zero_lines_is_unclamped() {
    for has_capsize in [false, true] {
        for has_strikethrough in [false, true] {
            let html = render(move || {
                rsx! {
                    Heading { level: HeadingLevel::Two, has_capsize, has_strikethrough,
                        max_lines: 0, "Required " strong { "rich child" } }
                }
            });
            assert_eq!(html.contains("astryx-text--capsize"), has_capsize);
            assert_eq!(
                html.contains("astryx-text--strikethrough"),
                has_strikethrough
            );
            assert!(!html.contains("astryx-text--single-line"));
            assert!(!html.contains("astryx-text--multi-line"));
            assert!(!html.contains("-webkit-line-clamp"));
            assert!(
                html.contains("Required <strong>rich child</strong>"),
                "{html}"
            );
        }
    }
    let implicit = render(|| rsx! { Heading { level: HeadingLevel::Two, "Title" } });
    let explicit = render(|| {
        rsx! { Heading { level: HeadingLevel::Two, max_lines: 0,
        has_capsize: false, has_strikethrough: false, has_truncate_tooltip: true, "Title" } }
    });
    assert_eq!(
        implicit, explicit,
        "explicit defaults must preserve the rendered contract"
    );
}

#[test]
fn placement_disabled_tooltip_and_native_passthrough() {
    for placement in [
        LayerPlacement::Above,
        LayerPlacement::Below,
        LayerPlacement::Start,
        LayerPlacement::End,
    ] {
        let html = render(move || {
            rsx! {
                Heading {
                    level: HeadingLevel::Six, max_lines: 2, has_truncate_tooltip: false,
                    truncate_tooltip_placement: placement, id: "native", lang: "fr", dir: "rtl",
                    "data-native": "kept", "aria-describedby": "caller",
                    onclick: move |_| {}, onwheel: move |_| {}, oncopy: move |_| {},
                    ondragstart: move |_| {}, onmounted: move |_| {},
                    "Full text remains"
                }
            }
        });
        for expected in [
            "id=\"native\"",
            "lang=\"fr\"",
            "dir=\"rtl\"",
            "data-native=\"kept\"",
            "aria-describedby=\"caller\"",
            "Full text remains",
        ] {
            assert!(html.contains(expected), "{html}");
        }
        assert!(html.contains(&format!(
            "data-astryx-truncation-placement=\"{}\"",
            placement.as_str()
        )));
        assert!(!html.contains("role=\"tooltip\""));
        assert!(!html.contains("tabindex"));
    }
}
