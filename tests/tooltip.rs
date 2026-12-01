use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LayerPlacement, PopoverAlignment, TooltipProps};

#[test]
fn wrapped_trigger_keeps_native_semantics_and_accepts_rich_help() {
    let mut dom = VirtualDom::new(|| {
        TooltipProps::wrap(
            TooltipProps::options(),
            rsx! { strong { "Keyboard shortcut:" } " Shift+S" },
            rsx! { button { id: "save", r#type: "button", "aria-describedby": "existing", "Save" } },
        )
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"save\""), "{html}");
    assert!(html.contains("aria-describedby=\"existing\""), "{html}");
    assert!(
        html.contains("<strong>Keyboard shortcut:</strong>"),
        "{html}"
    );
    assert!(!html.contains("data-hover-indication"), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    for attribute in [
        "role=\"tooltip\"",
        "popover=\"manual\"",
        "data-tooltip-wraps-element=\"true\"",
        "data-placement=\"above\"",
        "data-alignment=\"center\"",
        "data-tooltip-enabled=\"true\"",
        "data-tooltip-focus=\"auto\"",
        "data-tooltip-touch=\"auto\"",
        "data-tooltip-delay=\"200\"",
        "data-tooltip-hide-delay=\"0\"",
    ] {
        assert!(html.contains(attribute), "{attribute}: {html}");
    }
}

#[test]
fn external_anchor_keeps_caller_markup_and_configures_its_sibling() {
    let mut dom = VirtualDom::new(|| {
        let mut options = TooltipProps::options();
        options.placement = LayerPlacement::End;
        options.alignment = PopoverAlignment::Start;
        options.is_open = Some(false);
        options.focus_trigger = TooltipProps::FOCUS_ALWAYS;
        options.touch_trigger = TooltipProps::TOUCH_TAP;
        options.has_hover_indication = Some(true);
        rsx! {
            button { id: "external", "External" }
            {TooltipProps::anchored(options, rsx! { "More about this action" }, "external".to_owned())}
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("astryx-tooltip-anchor"), "{html}");
    assert_eq!(html.matches("id=\"external\"").count(), 1, "{html}");
    for attribute in [
        "data-tooltip-anchor=\"external\"",
        "data-tooltip-open=\"false\"",
        "data-placement=\"end\"",
        "data-alignment=\"start\"",
        "data-tooltip-focus=\"always\"",
        "data-tooltip-touch=\"tap\"",
        "data-tooltip-indication=\"true\"",
    ] {
        assert!(html.contains(attribute), "{attribute}: {html}");
    }
}

#[test]
fn default_open_and_controlled_open_are_separate_options() {
    let mut dom = VirtualDom::new(|| {
        let mut options = TooltipProps::options();
        options.is_default_open = true;
        TooltipProps::inline(
            options,
            rsx! { "Initially visible help" },
            "Term".to_owned(),
        )
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("data-tooltip-default-open=\"true\""),
        "{html}"
    );
    assert!(!html.contains("data-tooltip-open="), "{html}");
}

#[test]
fn disabled_inline_help_adds_neither_indication_nor_a_tab_stop() {
    let mut dom = VirtualDom::new(|| {
        let mut options = TooltipProps::options();
        options.is_enabled = false;
        TooltipProps::inline(options, rsx! { "Not available" }, "Term".to_owned())
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-tooltip-enabled=\"false\""), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains("data-hover-indication"), "{html}");
}
