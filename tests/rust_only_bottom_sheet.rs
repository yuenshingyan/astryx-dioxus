use astryx_dioxus::{BottomSheet, BottomSheetSwitcher};
use dioxus::prelude::*;
use dioxus_ssr::render;

fn host<'a>(markup: &'a str, label: &str) -> &'a str {
    markup
        .split('<')
        .filter(|part| part.starts_with("dialog "))
        .filter_map(|part| part.split_once('>').map(|(attributes, _)| attributes))
        .find(|attributes| attributes.contains(&format!("aria-label=\"{label}\"")))
        .expect("named sheet dialog")
}

#[test]
fn switcher_owns_named_sheet_requests_but_ssr_never_presents_them() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            BottomSheetSwitcher {
                active_sheet: Some("confirm".to_owned()),
                on_active_sheet_change: |_| {},
                BottomSheet { sheet_id: "review", is_open: true, has_scrim: false, label: "Review",
                    button { "Continue" }
                }
                BottomSheet { sheet_id: "confirm", has_scrim: false, label: "Confirm",
                    button { "Save" }
                }
                BottomSheet { sheet_id: " ", is_open: true, has_scrim: false, label: "Independent",
                    button { "Done" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let markup = render(&dom);
    for (label, is_requested, is_switcher) in [
        ("Review", false, true),
        ("Confirm", true, true),
        ("Independent", false, false),
    ] {
        let attributes = host(&markup, label);
        assert!(
            attributes.contains(&format!("data-open=\"{is_requested}\"")),
            "{attributes}"
        );
        assert!(
            attributes.contains(&format!("data-switcher=\"{is_switcher}\"")),
            "{attributes}"
        );
        assert!(
            attributes.contains(&format!("data-scrim=\"{is_switcher}\"")),
            "{attributes}"
        );
        assert!(
            !attributes
                .split_ascii_whitespace()
                .any(|attr| attr == "open"
                    || attr.starts_with("open=")
                    || attr.starts_with("popover=")),
            "{attributes}"
        );
    }
}

#[test]
fn a_nested_sheet_keeps_its_own_dialog_and_scroll_region_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            BottomSheet { label: "Saved places",
                button { "View details" }
                BottomSheet { label: "Place details", final_focus_ref: "places-trigger",
                    button { "Done" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let markup = render(&dom);
    let outer = host(&markup, "Saved places");
    let inner = host(&markup, "Place details");
    let owner = |attributes: &str| {
        attributes
            .split_ascii_whitespace()
            .find(|attr| attr.starts_with("data-astryx-sheet="))
            .map(str::to_owned)
            .expect("sheet owner identifier")
    };
    assert_ne!(owner(outer), owner(inner));
    assert!(inner.contains("data-final-focus=\"places-trigger\""));
    for name in ["Saved places", "Place details"] {
        assert!(
            markup.split('<').any(|part| part
                .starts_with("div class=\"astryx-bottom-sheet__body\"")
                && part
                    .split_once('>')
                    .is_some_and(|(attributes, _)| attributes.contains("role=\"region\"")
                        && attributes.contains(&format!("aria-label=\"{name}\"")))),
            "{markup}"
        );
    }
}
