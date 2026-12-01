use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ControlledHoverCard, HoverCard, HoverCardFocusTrigger, HoverCardOptions, HoverCardProps,
    HoverCardTouchTrigger, HoverCardWithOptions, LayerPlacement, PopoverAlignment,
};

#[test]
fn renders_caller_owned_visibility_and_preserves_uncontrolled_default() {
    let mut dom = VirtualDom::new(|| {
        let uncontrolled = HoverCardProps {
            children: rsx! { button { "Uncontrolled trigger" } },
            content: rsx! { "Uncontrolled preview" },
            label: None,
            placement: LayerPlacement::default(),
            delay: 300,
            hide_delay: 200,
            on_open_change: None,
        };
        rsx! {
            HoverCard { ..uncontrolled }
            ControlledHoverCard {
                is_open: false,
                content: rsx! { "Held closed" },
                button { "Closed trigger" }
            }
            ControlledHoverCard {
                is_open: true,
                label: "Profile preview",
                content: rsx! { "Held open" },
                button { "Open trigger" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let surfaces: Vec<_> = html
        .split("<div ")
        .skip(1)
        .filter(|part| part.contains("class=\"astryx-popover astryx-hover-card\""))
        .collect();
    assert_eq!(surfaces.len(), 3, "{html}");
    for (surface, state, content) in [
        (surfaces[0], "false", "Uncontrolled preview"),
        (surfaces[1], "false", "Held closed"),
        (surfaces[2], "true", "Held open"),
    ] {
        assert!(
            surface.contains(&format!("data-open=\"{state}\"")),
            "{surface}"
        );
        assert!(surface.contains(content), "{surface}");
    }
    for attr in [
        "role=\"group\"",
        "data-placement=\"above\"",
        "data-alignment=\"center\"",
        "data-hover-focus=\"auto\"",
        "data-hover-touch=\"auto\"",
        "data-hover-enabled=\"true\"",
        "data-hover-delay=\"300\"",
        "data-hide-delay=\"200\"",
    ] {
        assert!(surfaces[0].contains(attr), "{html}");
    }
    assert!(surfaces[2].contains("role=\"dialog\""), "{html}");
    assert!(
        surfaces[2].contains("aria-label=\"Profile preview\""),
        "{html}"
    );
}

#[test]
fn renders_text_indication_and_places_rich_content_in_an_inert_host() {
    let mut dom = VirtualDom::new(|| {
        let count = 42;
        let missing: Option<Element> = None;
        rsx! {
            p {
                HoverCard {
                    content: rsx! { div { strong { "Rich preview" } } },
                    "Edited {count}"
                    if false { "absent" }
                    {missing}
                }
            }
            HoverCardWithOptions {
                has_hover_indication: false,
                content: rsx! { "Without underline" },
                "Plain text"
            }
            HoverCardWithOptions {
                has_hover_indication: true,
                content: rsx! { "Element preview" },
                button { "Native trigger" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let openings: Vec<_> = html
        .split("<span ")
        .skip(1)
        .filter_map(|span| span.split('>').next())
        .filter(|attrs| attrs.contains("astryx-hover-card__anchor"))
        .collect();
    assert_eq!(openings.len(), 3, "{html}");
    assert!(openings[0].contains("data-hover-indication=\"true\""));
    for opening in &openings[0..2] {
        // SSR can omit quotes around integer attributes without changing their value.
        assert!(
            opening
                .split_ascii_whitespace()
                .any(|attr| matches!(attr, "tabindex=0" | "tabindex=\"0\"")),
            "{opening}"
        );
    }
    assert!(!openings[1].contains("data-hover-indication"));
    assert!(!openings[2].contains("data-hover-indication"));
    assert!(!openings[2].contains("tabindex"));
    assert!(html.contains("Edited 42"), "{html}");
    assert!(!html.contains("absent"), "{html}");
    let paragraph = html.split_once("</p>").expect("paragraph").0;
    let template = paragraph.split_once("<template ").expect("inert host").1;
    assert!(template.contains("<div><strong>Rich preview</strong></div>"));
    assert!(template.ends_with("</template>"));
}

#[test]
fn renders_configured_policies_and_controlled_false_overrides_initial_open() {
    let mut dom = VirtualDom::new(|| {
        let options = HoverCardOptions {
            is_default_open: true,
            placement: LayerPlacement::End,
            alignment: PopoverAlignment::Start,
            focus_trigger: HoverCardFocusTrigger::Always,
            touch_trigger: HoverCardTouchTrigger::Tap,
            is_enabled: false,
            ..Default::default()
        };
        let controlled = HoverCardOptions {
            is_open: Some(false),
            focus_trigger: HoverCardFocusTrigger::Never,
            touch_trigger: HoverCardTouchTrigger::None,
            alignment: PopoverAlignment::End,
            ..options.clone()
        };
        rsx! {
            HoverCardWithOptions { options, content: rsx! { "Initially open" }, "Uncontrolled" }
            HoverCardWithOptions { options: controlled, content: rsx! { "Held closed" }, "Controlled" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let surfaces: Vec<_> = html
        .split("<div ")
        .filter_map(|div| div.split('>').next())
        .filter(|attrs| attrs.contains("astryx-popover astryx-hover-card"))
        .collect();
    assert_eq!(surfaces.len(), 2, "{html}");
    for (surface, open, alignment, focus, touch) in [
        (surfaces[0], "true", "start", "always", "tap"),
        (surfaces[1], "false", "end", "never", "none"),
    ] {
        for (attr, value) in [
            ("data-open", open),
            ("data-alignment", alignment),
            ("data-hover-focus", focus),
            ("data-hover-touch", touch),
            ("data-placement", "end"),
            ("data-hover-enabled", "false"),
        ] {
            assert!(
                surface.contains(&format!("{attr}=\"{value}\"")),
                "{surface}"
            );
        }
    }
    assert!(!surfaces[0].contains("data-hover-controlled"));
    assert!(surfaces[1].contains("data-hover-controlled=\"true\""));
}
