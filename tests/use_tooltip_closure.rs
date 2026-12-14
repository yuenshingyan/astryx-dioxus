use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    LayerPlacement, PopoverAlignment, TooltipProps, TooltipRenderOptions, use_tooltip,
};

#[path = "../examples/showcase/tooltip.rs"]
mod showcase;

#[test]
fn combined_binding_exposes_anchor_and_composable_description() {
    let mut dom = VirtualDom::new(|| {
        let tooltip = use_tooltip(TooltipProps::options());
        assert_eq!(tooltip.anchor_id, format!("--{}", tooltip.described_by));
        rsx! {
            p { id: "existing", "Supplemental context" }
            button {
                id: tooltip.trigger_id.clone(),
                "aria-label": "Save document",
                "aria-describedby": format!("existing {}", tooltip.described_by),
                "data-test-description": tooltip.described_by.clone(),
                "Save"
            }
            {tooltip.render_tooltip(rsx! { "Shift+S" })}
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let description = html
        .split("data-test-description=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("fixture exposes the hook's description ID");
    assert!(html.contains(&format!("id=\"{description}\"")), "{html}");
    assert!(
        html.contains(&format!("aria-describedby=\"existing {description}\"")),
        "{html}"
    );
    assert!(
        html.contains("data-tooltip-anchor=\"astryx-tooltip-trigger-"),
        "{html}"
    );
    assert!(html.contains("aria-label=\"Save document\""), "{html}");
    assert!(html.contains("data-placement=\"above\""), "{html}");
    assert!(html.contains("data-alignment=\"center\""), "{html}");
}

#[test]
fn render_overrides_placement_and_alignment_without_custom_positioning() {
    let mut dom = VirtualDom::new(|| {
        let mut options = TooltipProps::options();
        options.placement = LayerPlacement::End;
        options.alignment = PopoverAlignment::End;
        let tooltip = use_tooltip(options);
        tooltip.render_tooltip_with_options(
            rsx! { "Compact control label" },
            TooltipRenderOptions {
                placement: Some(LayerPlacement::Below),
                alignment: Some(PopoverAlignment::Start),
            },
        )
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-placement=\"below\""), "{html}");
    assert!(html.contains("data-alignment=\"start\""), "{html}");
    assert!(
        html.contains("data-tooltip-anchor=\"astryx-tooltip-trigger-"),
        "{html}"
    );
    assert!(html.contains("role=\"tooltip\""), "{html}");
    assert!(html.contains("Compact control label"), "{html}");
}

#[test]
fn toggle_recipe_has_independent_name_composed_description_and_plain_help() {
    let mut dom = VirtualDom::new(showcase::TooltipExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let toggle = html
        .split("id=\"tooltip-toggle-example\"")
        .nth(1)
        .expect("toggle recipe");
    assert!(
        toggle.contains("aria-label=\"Toggle shortcut hint\""),
        "{toggle}"
    );
    assert!(toggle.contains("aria-expanded=\"false\""), "{toggle}");
    let controlled_id = toggle
        .split("aria-controls=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("tooltip control ID");
    assert!(
        toggle.contains(&format!(
            "aria-describedby=\"tooltip-toggle-existing {controlled_id}\""
        )),
        "{toggle}"
    );
    assert!(
        toggle.contains(&format!("id=\"{controlled_id}\"")),
        "{toggle}"
    );
    let surface = toggle
        .split("role=\"tooltip\"")
        .next()
        .expect("tooltip surface");
    assert!(
        surface.contains(&format!("id=\"{controlled_id}\"")),
        "{toggle}"
    );
    assert!(
        toggle.contains("Shift+S saves your changes</span>"),
        "{toggle}"
    );
}

#[test]
fn hook_recipe_binds_one_caller_owned_button_to_its_sibling_surface() {
    let mut dom = VirtualDom::new(showcase::TooltipExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, recipe) = html.split_once("Tooltip — Hook Usage</h3>").unwrap();
    let (recipe, _) = recipe.split_once("Tooltip — Inline Text</h3>").unwrap();
    let (_, anchor) = recipe.split_once("data-tooltip-anchor=\"").unwrap();
    let (anchor_id, _) = anchor.split_once('"').unwrap();
    assert_eq!(recipe.matches(&format!("id=\"{anchor_id}\"")).count(), 1);
    let (before, _) = recipe.split_once(&format!("id=\"{anchor_id}\"")).unwrap();
    let (_, trigger_start) = before.rsplit_once('<').unwrap();
    assert!(trigger_start.starts_with("button "), "{recipe}");
    assert!(recipe.contains("Using hook directly"), "{recipe}");
    assert!(recipe.contains("Tooltip via hook</span>"), "{recipe}");
    assert_eq!(recipe.matches("role=\"tooltip\"").count(), 1);
    for attribute in [
        "popover=\"manual\"",
        "data-placement=\"above\"",
        "data-alignment=\"center\"",
        "data-tooltip-delay=\"100\"",
        "id=\"tooltip-hook-show\"",
        "id=\"tooltip-hook-hide\"",
    ] {
        assert!(recipe.contains(attribute), "{attribute}: {recipe}");
    }
    assert!(!recipe.contains("astryx-tooltip-anchor"), "{recipe}");
    assert!(!recipe.contains("data-tooltip-open="), "{recipe}");
}

#[test]
fn disabled_and_toggle_fixtures_do_not_expand_the_primary_recipe_boundary() {
    let mut dom = VirtualDom::new(showcase::TooltipExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let primary = html
        .split("Tooltip — Hook Usage</h3>")
        .nth(1)
        .and_then(|rest| rest.split("Tooltip — Inline Text</h3>").next())
        .expect("original primary hook recipe boundary");
    assert_eq!(primary.matches("role=\"tooltip\"").count(), 1, "{primary}");
    assert!(primary.contains("Using hook directly"), "{primary}");
    assert!(primary.contains("Tooltip via hook"), "{primary}");
    assert!(primary.contains("id=\"tooltip-hook-show\""), "{primary}");
    assert!(primary.contains("id=\"tooltip-hook-hide\""), "{primary}");
    assert!(primary.contains("data-tooltip-delay=\"100\""), "{primary}");
    assert!(primary.contains("data-placement=\"above\""), "{primary}");
    assert!(primary.contains("data-alignment=\"center\""), "{primary}");
    assert!(!primary.contains("Disabled hook"), "{primary}");
    assert!(!primary.contains("Toggle shortcut hint"), "{primary}");

    let disabled = html
        .split("id=\"tooltip-hook-disabled-example\"")
        .nth(1)
        .and_then(|rest| rest.split("id=\"tooltip-toggle-example\"").next())
        .expect("disabled fixture is a sibling before the toggle fixture");
    assert_eq!(
        disabled.matches("role=\"tooltip\"").count(),
        1,
        "{disabled}"
    );
    assert_eq!(
        disabled.matches("data-tooltip-enabled=\"false\"").count(),
        1,
        "{disabled}"
    );
    assert!(
        !disabled.contains("data-tooltip-enabled=\"true\""),
        "{disabled}"
    );
    assert!(disabled.contains("Disabled hook trigger"), "{disabled}");
    assert!(disabled.contains("Disabled hook help"), "{disabled}");
    assert!(
        disabled.contains("id=\"tooltip-hook-disabled-show\""),
        "{disabled}"
    );
}
