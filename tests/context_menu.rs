use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ContextMenu, ContextMenuItem, ContextMenuProps, DropdownMenuPresentation, ElementSize,
    SizeValue,
};

#[test]
fn defaults_to_a_block_trigger_and_a_named_medium_popover() {
    let html = render_element(rsx! {
        ContextMenu { menu_content: rsx! { ContextMenuItem { label: "Copy" } }, "Report" }
    });

    assert!(html.starts_with("<div"), "{html}");
    for expected in [
        "data-context-menu-disabled=\"false\"",
        "data-menu-presentation=\"popover\"",
        "data-menu-row-size=\"md\"",
        "aria-label=\"Context menu\"",
        "role=\"menu\"",
        "role=\"menuitem\"",
        "Report",
        "Copy",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn supports_an_inline_styled_trigger_and_explicit_menu_configuration() {
    let html = render_element(rsx! {
        ContextMenu { label: "Report actions", trigger_as: ContextMenuProps::INLINE_TRIGGER,
            trigger_xstyle: "text-decoration:underline", presentation: DropdownMenuPresentation::BottomSheet,
            size: ElementSize::Small, menu_width: SizeValue::from("200px"), is_disabled: true,
            menu_content: rsx! { ContextMenuItem { label: "Copy" } },
            "Report"
        }
    });

    assert!(html.starts_with("<span"), "{html}");
    for expected in [
        "style=\"text-decoration:underline\"",
        "data-context-menu-disabled=\"true\"",
        "data-menu-presentation=\"sheet\"",
        "data-menu-row-size=\"sm\"",
        "data-menu-width=\"200px\"",
        "aria-label=\"Report actions\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
