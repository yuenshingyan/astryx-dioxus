use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    HoverCardFocusTrigger, HoverCardOptions, LayerPlacement, PopoverAlignment, use_hover_card,
};

#[component]
fn HookFixture(options: HoverCardOptions) -> Element {
    let card = use_hover_card(options);
    rsx! {
        button { id: card.r#ref().to_owned(), "Preview" }
        {card.render_hover_card(rsx! { p { "Supplementary information" } })}
    }
}

fn render_options(options: HoverCardOptions) -> String {
    let mut dom = VirtualDom::new_with_props(HookFixture, HookFixtureProps { options });
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn hook_defaults_are_above_center_auto_and_300_200_ms() {
    let html = render_options(HoverCardOptions::default());
    for attribute in [
        "data-placement=\"above\"",
        "data-alignment=\"center\"",
        "data-hover-focus=\"auto\"",
        "data-hover-delay=\"300\"",
        "data-hide-delay=\"200\"",
        "data-open=\"false\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
}

#[test]
fn hook_serializes_every_placement_alignment_pair_without_render_overrides() {
    for (placement, placement_name) in [
        (LayerPlacement::Above, "above"),
        (LayerPlacement::Below, "below"),
        (LayerPlacement::Start, "start"),
        (LayerPlacement::End, "end"),
    ] {
        for (alignment, alignment_name) in [
            (PopoverAlignment::Start, "start"),
            (PopoverAlignment::Center, "center"),
            (PopoverAlignment::End, "end"),
        ] {
            let html = render_options(HoverCardOptions {
                placement,
                alignment,
                ..Default::default()
            });
            assert!(
                html.contains(&format!("data-placement=\"{placement_name}\"")),
                "{html}"
            );
            assert!(
                html.contains(&format!("data-alignment=\"{alignment_name}\"")),
                "{html}"
            );
        }
    }
}

#[test]
fn hook_serializes_all_focus_policies_and_custom_delays() {
    for (focus_trigger, policy) in [
        (HoverCardFocusTrigger::Auto, "auto"),
        (HoverCardFocusTrigger::Always, "always"),
        (HoverCardFocusTrigger::Never, "never"),
    ] {
        let html = render_options(HoverCardOptions {
            focus_trigger,
            delay: 650,
            hide_delay: 400,
            ..Default::default()
        });
        assert!(
            html.contains(&format!("data-hover-focus=\"{policy}\"")),
            "{html}"
        );
        assert!(html.contains("data-hover-delay=\"650\""), "{html}");
        assert!(html.contains("data-hide-delay=\"400\""), "{html}");
    }
}
