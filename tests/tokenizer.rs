use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{BaseTypeaheadOption, SelectorPresentation, TokenizerWithOptions};

fn tag() -> BaseTypeaheadOption {
    BaseTypeaheadOption {
        id: "design".into(),
        label: "Design".into(),
        description: None,
    }
}

#[test]
fn adaptive_starts_inline_with_the_callers_control_attributes() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TokenizerWithOptions {
                id: "adaptive-tags", label: "Tags", "aria-describedby": "caller-help", "data-test": "primary",
                description: "Pick tags.", value: vec![tag()], html_name: "tags", on_change: |_| {},
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-presentation=\"popover\""), "{html}");
    assert!(html.contains("for=\"adaptive-tags\""), "{html}");
    let input = html
        .split('<')
        .find(|tag| tag.starts_with("input ") && tag.contains("role=\"combobox\""))
        .expect("inline input");
    assert!(input.contains("id=\"adaptive-tags\""), "{input}");
    assert!(input.contains("data-test=\"primary\""), "{input}");
    assert!(
        input.contains("aria-describedby=\"caller-help adaptive-tags-desc\""),
        "{input}"
    );
    assert!(
        html.split('<').any(|tag| tag.starts_with("input ")
            && tag.contains("type=\"hidden\"")
            && tag.contains("name=\"tags\"")
            && tag.contains("value=\"design\"")),
        "{html}"
    );
}

#[test]
fn sheet_renders_only_the_trigger_and_keeps_slots_outside_it() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TokenizerWithOptions {
                id: "sheet-tags", label: "Tags", "aria-describedby": "caller-help", "data-test": "trigger",
                presentation: SelectorPresentation::BottomSheet, value: vec![tag()], max_entries: 1_usize,
                has_clear: true, has_entries_on_focus: true, on_change: |_| {},
                end_content: rsx! { button { r#type: "button", "End action" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("for=\"sheet-tags\""), "{html}");
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button ") && tag.contains("id=\"sheet-tags\""))
        .expect("sheet trigger");
    assert!(trigger.contains("aria-haspopup=\"dialog\""), "{trigger}");
    assert!(trigger.contains("aria-expanded=\"false\""), "{trigger}");
    assert!(
        trigger.contains("aria-describedby=\"caller-help sheet-tags-selected\""),
        "{trigger}"
    );
    assert!(trigger.contains("data-test=\"trigger\""), "{trigger}");
    assert!(html.contains("1 selected: Design"), "{html}");
    assert!(html.contains("End action"), "{html}");
    assert!(!html.contains("role=\"combobox\""), "{html}");
    assert!(!html.contains("<dialog"), "{html}");
    assert!(!html.contains("aria-label=\"Clear all\""), "{html}");
    assert!(!html.contains("aria-label=\"Remove Design\""), "{html}");
}
