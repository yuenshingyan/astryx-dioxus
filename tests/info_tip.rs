use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{InfoTip, InfoTipSize, InternationalizationProvider, MessagesByLocale};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn closed_button_owns_its_name_description_and_disclosure() {
    let html = render_app(|| {
        rsx! {
            InfoTip {
                content: "Only admins can edit this", label: "Edit permissions",
                "data-testid": "permission-tip", "data-setting": "owner",
                "aria-label": "spoofed name", "aria-expanded": "true", "aria-controls": "other",
                "aria-describedby": "spoofed description", "tabindex": "-1", "role": "link",
                "data-astryx-info-tip-id": "spoofed id",
            }
        }
    });
    let button = html.split('>').next().unwrap();
    assert!(button.starts_with("<button "), "{html}");
    for expected in [
        "type=\"button\"",
        "aria-label=\"Edit permissions\"",
        "aria-expanded=\"false\"",
        "data-testid=\"permission-tip\"",
        "data-setting=\"owner\"",
    ] {
        assert!(button.contains(expected), "missing {expected}: {button}");
    }
    assert!(!button.contains("aria-controls"));
    assert!(!button.contains("tabindex"));
    assert!(!button.contains("role="));
    assert!(!button.contains("spoofed"));
    let id = button
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let (_, help) = html.split_once("</button>").unwrap();
    assert!(help.contains(&format!("id=\"{id}\"")));
    assert!(help.contains("role=\"tooltip\""));
    assert!(help.contains("Only admins can edit this"));
}

#[test]
fn required_help_renders_as_plain_text() {
    let html = render_app(|| rsx! { InfoTip { content: "<a href='/'>Edit</a>" } });
    assert!(
        html.contains("&#60;a href=&#39;/&#39;&#62;Edit&#60;/a&#62;"),
        "{html}"
    );
    assert!(!html.contains("<a "), "{html}");
}

#[test]
fn uses_localized_name_unless_the_caller_specializes_it() {
    let html = render_app(|| {
        let messages = MessagesByLocale::from([(
            "fr".into(),
            [("@astryx.infoTip.label".into(), "En savoir plus".into())].into(),
        )]);
        let overrides = MessagesByLocale::from([(
            "fr-ca".into(),
            [("@astryx.infoTip.label".into(), "  ".into())].into(),
        )]);
        rsx! {
            InfoTip { content: "Default name" }
            InternationalizationProvider { locale: "fr", messages: messages.clone(),
                InfoTip { content: "Localized name", label: "  " }
                InfoTip { content: "Specialized name", label: "Au sujet du taux" }
            }
            InternationalizationProvider { locale: "fr-CA", messages, overrides,
                InfoTip { content: "English fallback for a blank translation" }
            }
        }
    });
    let names: Vec<_> = html
        .split("<button ")
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
        .filter_map(|button| button.split_once("aria-label=\""))
        .filter_map(|(_, label)| label.split('"').next())
        .collect();
    assert_eq!(
        names,
        [
            "More information",
            "En savoir plus",
            "Au sujet du taux",
            "More information"
        ]
    );
}

#[test]
fn content_patterns_share_the_default_trigger_without_style_variants() {
    let html = render_app(|| {
        rsx! {
            InfoTip { content: "30-day rolling average.", label: "Metric definition" }
            InfoTip { content: "Only admins can change the owner.", label: "Permission note" }
            InfoTip { content: "Use the workspace name.", label: "Field help" }
        }
    });
    let buttons: Vec<_> = html
        .split("<button ")
        .skip(1)
        .map(|rest| rest.split('>').next().unwrap())
        .collect();
    assert_eq!(buttons.len(), 3);
    for button in buttons {
        assert!(button.contains("class=\"astryx-info-tip \""), "{button}");
        assert!(button.contains("style=\"\""), "{button}");
        assert!(!button.contains("data-variant"), "{button}");
        assert!(!button.contains("data-placement"), "{button}");
        assert!(!button.contains("data-color"), "{button}");
    }
    assert_eq!(html.matches("data-size=\"sm\"").count(), 3);
    for help in [
        "30-day rolling average.",
        "Only admins can change the owner.",
        "Use the workspace name.",
    ] {
        assert!(html.contains(help), "missing {help}: {html}");
    }
}

#[test]
fn has_four_glyph_sizes_and_defaults_to_small() {
    let html = render_app(|| {
        rsx! {
            InfoTip { content: "Default" }
            InfoTip { content: "Extra small", size: InfoTipSize::ExtraSmall }
            InfoTip { content: "Small", size: InfoTipSize::Small }
            InfoTip { content: "Medium", size: InfoTipSize::Medium }
            InfoTip { content: "Large", size: InfoTipSize::Large }
        }
    });
    let glyphs: Vec<_> = html
        .split("<span class=\"astryx-icon ")
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
        .collect();
    let expected = [
        ("sm", "1rem"),
        ("xsm", "0.75rem"),
        ("sm", "1rem"),
        ("md", "1.25rem"),
        ("lg", "1.5rem"),
    ];
    assert_eq!(glyphs.len(), expected.len(), "{html}");
    for (glyph, (size, dimension)) in glyphs.into_iter().zip(expected) {
        assert!(glyph.contains(&format!("data-size=\"{size}\"")), "{glyph}");
        assert!(
            glyph.contains(&format!("width:var(--_icon-width, {dimension})")),
            "{glyph}"
        );
        assert!(
            glyph.contains(&format!("height:var(--_icon-height, {dimension})")),
            "{glyph}"
        );
    }
}
