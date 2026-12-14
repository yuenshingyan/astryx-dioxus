use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LayerPlacement, PopoverAlignment, TooltipProps};

fn hook_fixture(props: (LayerPlacement, PopoverAlignment, bool)) -> Element {
    let mut options = TooltipProps::options();
    options.placement = props.0;
    options.alignment = props.1;
    if props.2 {
        options.focus_trigger = TooltipProps::FOCUS_NEVER;
        options.touch_trigger = TooltipProps::TOUCH_NONE;
    }
    let tooltip = TooltipProps::use_tooltip(options);
    rsx! {
        button { id: tooltip.trigger_id.clone(), "Caller-owned trigger" }
        {tooltip.render_tooltip(rsx! { "Hook help" })}
    }
}

#[test]
fn hook_placement_alignment_matrix_preserves_external_trigger() {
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
            let mut dom = VirtualDom::new_with_props(hook_fixture, (placement, alignment, false));
            dom.rebuild_in_place();
            let html = render(&dom);
            for attribute in [
                format!("data-placement=\"{placement_name}\""),
                format!("data-alignment=\"{alignment_name}\""),
                "data-tooltip-focus=\"auto\"".to_owned(),
                "data-tooltip-touch=\"auto\"".to_owned(),
                "data-tooltip-delay=\"200\"".to_owned(),
                "data-tooltip-hide-delay=\"0\"".to_owned(),
            ] {
                assert!(html.contains(&attribute), "{attribute}: {html}");
            }
            assert!(
                html.contains("data-tooltip-anchor=\"astryx-tooltip-trigger-"),
                "{html}"
            );
            assert_eq!(html.matches("<button").count(), 1, "{html}");
            assert!(!html.contains("astryx-tooltip-anchor"), "{html}");
        }
    }
}

#[test]
fn hook_forwards_never_focus_and_none_touch_policies() {
    let mut dom = VirtualDom::new_with_props(
        hook_fixture,
        (LayerPlacement::Above, PopoverAlignment::Center, true),
    );
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-tooltip-focus=\"never\""), "{html}");
    assert!(html.contains("data-tooltip-touch=\"none\""), "{html}");
}

#[test]
fn sibling_hooks_have_distinct_anchors_and_independent_enablement() {
    let mut dom = VirtualDom::new(|| {
        let enabled = TooltipProps::use_tooltip(TooltipProps::options());
        let mut options = TooltipProps::options();
        options.is_enabled = false;
        let disabled = TooltipProps::use_tooltip(options);
        assert_ne!(enabled.trigger_id, disabled.trigger_id);
        assert_ne!(enabled.described_by, disabled.described_by);
        assert_ne!(enabled.anchor_id, disabled.anchor_id);
        rsx! {
            button { id: enabled.trigger_id.clone(), "Enabled" }
            {enabled.render_tooltip(rsx! { "Enabled help" })}
            button { id: disabled.trigger_id.clone(), "Disabled" }
            {disabled.render_tooltip(rsx! { "Disabled help" })}
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-tooltip-anchor=\"").count(), 2, "{html}");
    assert_eq!(
        html.matches("data-tooltip-enabled=\"true\"").count(),
        1,
        "{html}"
    );
    assert_eq!(
        html.matches("data-tooltip-enabled=\"false\"").count(),
        1,
        "{html}"
    );
}

#[test]
fn sibling_hook_bindings_remain_stable_when_the_owner_rerenders() {
    let mut dom = VirtualDom::new(|| {
        let first = TooltipProps::use_tooltip(TooltipProps::options());
        let second = TooltipProps::use_tooltip(TooltipProps::options());
        assert_ne!(first.trigger_id, second.trigger_id);
        assert_ne!(first.described_by, second.described_by);
        assert_ne!(first.anchor_id, second.anchor_id);
        rsx! {
            button {
                id: first.trigger_id.clone(),
                "aria-describedby": first.described_by.clone(),
                "data-anchor-name": first.anchor_id.clone(),
                "First"
            }
            {first.render_tooltip(rsx! { "First help" })}
            button {
                id: second.trigger_id.clone(),
                "aria-describedby": second.described_by.clone(),
                "data-anchor-name": second.anchor_id.clone(),
                "Second"
            }
            {second.render_tooltip(rsx! { "Second help" })}
        }
    });
    dom.rebuild_in_place();
    let initial = render(&dom);
    for _ in 0..3 {
        dom.mark_dirty(ScopeId::APP);
        dom.render_immediate_to_vec();
        assert_eq!(render(&dom), initial);
    }
}
