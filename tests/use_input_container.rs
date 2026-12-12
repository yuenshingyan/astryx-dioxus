use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::UseInputContainerOptions;

#[path = "../examples/showcase/use_input_container.rs"]
mod showcase;

use showcase::UseInputContainerExamples;

#[test]
fn both_refs_are_configured_with_delegation_enabled_by_default() {
    fn app() -> Element {
        let container_ref = use_signal(|| None::<MountedEvent>);
        let input_ref = use_signal(|| None::<MountedEvent>);
        let options = UseInputContainerOptions::new(container_ref, input_ref);
        assert!(!options.is_disabled);
        let expected_container_ref: ReadSignal<Option<MountedEvent>> = container_ref.into();
        let expected_input_ref: ReadSignal<Option<MountedEvent>> = input_ref.into();
        assert_eq!(options.container_ref, expected_container_ref);
        assert_eq!(options.input_ref, expected_input_ref);
        assert_ne!(options.container_ref, options.input_ref);
        assert!(options.container_ref.peek().is_none());
        assert!(options.input_ref.peek().is_none());
        let disabled = UseInputContainerOptions {
            is_disabled: true,
            ..options
        };
        assert!(disabled.is_disabled);
        assert_eq!(disabled.container_ref, options.container_ref);
        assert_eq!(disabled.input_ref, options.input_ref);
        rsx! { div {} }
    }
    VirtualDom::new(app).rebuild_in_place();
}

#[test]
fn showcase_preserves_native_labels_actions_and_tab_order_in_ssr() {
    let mut dom = VirtualDom::new(UseInputContainerExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("tabindex="), "{html}");
    assert!(html.contains("id=\"uic-search-wrapper\""), "{html}");
    assert!(html.contains("data-pressable-container=\"true\""), "{html}");
    assert!(
        html.contains("aria-describedby=\"uic-search-status\""),
        "{html}"
    );
    assert!(html.contains("type=\"search\""), "{html}");
    assert!(html.contains("<textarea id=\"uic-notes-input\""), "{html}");
    for (id, label) in [
        ("search", "Search projects"),
        ("notes", "Notes"),
        ("quantity", "Quantity"),
        ("subscribe", "Subscribe"),
        ("delivery", "Standard delivery"),
        ("attachment", "Attach a file"),
        ("date", "Delivery date"),
    ] {
        assert!(
            html.contains(&format!("for=\"uic-{id}-input\">{label}")),
            "{html}"
        );
    }
    assert!(html.contains("<button id=\"uic-clear\""), "{html}");
    assert!(
        html.contains("<button id=\"uic-calendar-toggle\""),
        "{html}"
    );
    assert!(html.contains("href=\"#uic-search-help\""), "{html}");
}
