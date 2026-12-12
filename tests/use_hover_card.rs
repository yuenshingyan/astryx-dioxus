use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    HoverCardOptions, HoverCardRenderProps, LayerPlacement, PopoverAlignment, use_hover_card,
};

#[test]
fn composes_a_combined_trigger_description_with_a_named_preview() {
    let mut dom = VirtualDom::new(|| {
        let card = use_hover_card(HoverCardOptions {
            label: Some("Profile preview".to_owned()),
            ..Default::default()
        });
        let id = &card.id;
        let described_by = format!("profile-hint {}", card.described_by());
        let trigger_id = card.r#ref().to_owned();
        rsx! {
            p { id: "profile-hint", "More about Alex" }
            button { id: trigger_id.clone(), "aria-describedby": described_by, "Alex" }
            {card.render_hover_card(rsx! { strong { "Alex Morgan" } })}
            output { "{id}" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, rest) = html.split_once("<output>").expect("surface id");
    let (id, _) = rest.split_once("</output>").expect("surface id");
    for attribute in [
        format!("aria-describedby=\"profile-hint {id}\""),
        format!("data-hover-anchor=\"{id}-trigger\""),
        "role=\"dialog\"".to_owned(),
        "aria-label=\"Profile preview\"".to_owned(),
        "data-open=\"false\"".to_owned(),
    ] {
        assert!(html.contains(&attribute), "missing {attribute}: {html}");
    }
}

#[test]
fn renders_split_bindings_and_surface_overrides_with_a_css_anchor() {
    let mut dom = VirtualDom::new(|| {
        let card = use_hover_card(HoverCardOptions::default());
        let id = &card.id;
        rsx! {
            span { id: card.position_ref(), "Project Orion" }
            button { id: card.interaction_ref(), "Preview project" }
            {card.render_hover_card_with_props(rsx! { dl { dt { "Status" } dd { "In review" } } }, HoverCardRenderProps {
                placement: Some(LayerPlacement::Start),
                alignment: Some(PopoverAlignment::End),
                class: Some("project-preview".to_owned()),
                style: Some("min-inline-size:12rem".to_owned()),
            })}
            output { "{id}" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, rest) = html.split_once("<output>").expect("surface id");
    let (id, _) = rest.split_once("</output>").expect("surface id");
    for attribute in [
        format!("id=\"{id}-position\""),
        format!("id=\"{id}-interaction\""),
        format!("style=\"min-inline-size:12rem;position-anchor:--{id}\""),
        "class=\"astryx-popover astryx-hover-card project-preview\"".to_owned(),
        "data-placement=\"start\"".to_owned(),
        "data-alignment=\"end\"".to_owned(),
        "role=\"group\"".to_owned(),
    ] {
        assert!(html.contains(&attribute), "missing {attribute}: {html}");
    }
    assert!(html.contains("<dt>Status</dt><dd>In review</dd>"), "{html}");
    assert!(!html.contains("aria-label="), "unnamed group: {html}");
}

#[test]
fn render_props_keep_the_owned_anchor_and_render_rich_children() {
    let mut dom = VirtualDom::new(|| {
        let card = use_hover_card(HoverCardOptions {
            placement: LayerPlacement::Above,
            alignment: PopoverAlignment::Center,
            ..Default::default()
        });
        // Exhaustively construct the public render props: there is no positioning opt-out.
        let props = HoverCardRenderProps {
            placement: Some(LayerPlacement::Below),
            alignment: Some(PopoverAlignment::End),
            class: Some("rich-preview".to_owned()),
            style: Some("position-anchor:--caller-anchor;color:inherit".to_owned()),
        };
        rsx! {
            a { id: card.interaction_ref(), style: "anchor-name:{card.anchor_id}",
                href: "#documentation", "aria-describedby": card.described_by().to_owned(),
                "Documentation"
            }
            {card.render_hover_card_with_props(rsx! {
                article {
                    h3 { "Documentation" }
                    p { "Team practices and release notes." }
                }
            }, props)}
            output { "{card.anchor_id}" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, rest) = html.split_once("<output>").expect("anchor name");
    let (anchor, _) = rest.split_once("</output>").expect("anchor name");
    assert!(
        html.contains(&format!("style=\"anchor-name:{anchor}\"")),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "style=\"position-anchor:--caller-anchor;color:inherit;position-anchor:{anchor}\""
        )),
        "hook anchor wins over caller styling: {html}"
    );
    for expected in [
        "data-placement=\"below\"",
        "data-alignment=\"end\"",
        "class=\"astryx-popover astryx-hover-card rich-preview\"",
        "<article><h3>Documentation</h3><p>Team practices and release notes.</p></article>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
