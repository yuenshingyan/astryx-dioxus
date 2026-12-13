use dioxus::prelude::*;

use astryx_dioxus::{
    ButtonGroup, ButtonSize, DropdownMenuAlignment, DropdownMenuItemData, DropdownMenuOption,
    DropdownMenuPresentation, LayerPlacement, MoreMenu, SizeProvider, Toolbar,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("rendered attribute")
        .0
}

#[test]
fn presentation_and_controlled_state_remain_independent() {
    let html = render(|| {
        rsx! {
            for presentation in [None, Some(DropdownMenuPresentation::Popover), Some(DropdownMenuPresentation::BottomSheet), Some(DropdownMenuPresentation::Adaptive)] {
                for is_menu_open in [None, Some(false), Some(true)] {
                    MoreMenu { presentation, is_menu_open,
                        on_open_change: move |_| {},
                        items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Duplicate"))],
                    }
                }
            }
        }
    });
    let panels: Vec<_> = html
        .split('<')
        .filter(|tag| tag.contains(" data-menu-presentation=\""))
        .collect();
    assert_eq!(panels.len(), 12);
    for (panels, presentation) in panels
        .as_chunks::<3>()
        .0
        .iter()
        .zip(["default", "popover", "sheet", "adaptive"])
    {
        for (panel, state) in panels.iter().zip([None, Some("false"), Some("true")]) {
            assert_eq!(attr(panel, "data-menu-presentation"), presentation);
            match state {
                Some(state) => assert_eq!(attr(panel, "data-menu-controlled"), state),
                None => assert!(!panel.contains("data-menu-controlled=")),
            }
        }
    }
    let expanded: Vec<_> = html
        .split('<')
        .filter(|tag| tag.starts_with("button ") && tag.contains(" aria-expanded=\""))
        .map(|tag| attr(tag, "aria-expanded"))
        .collect();
    assert_eq!(expanded, ["false", "false", "true"].repeat(4));
}

#[test]
fn every_explicit_size_overrides_provider_group_and_toolbar() {
    let html = render(|| {
        rsx! {
            SizeProvider { size: ButtonSize::Large,
                for size in [ButtonSize::Small, ButtonSize::Medium, ButtonSize::Large] {
                    MoreMenu { label: "Provider override", size }
                    ButtonGroup { label: "Group", size: ButtonSize::Small,
                        MoreMenu { label: "Group override", size }
                    }
                    Toolbar { label: "Toolbar", size: ButtonSize::Medium,
                        end_content: rsx! { MoreMenu { label: "Toolbar override", size } },
                    }
                }
            }
        }
    });
    for label in ["Provider override", "Group override", "Toolbar override"] {
        let sizes: Vec<_> = html
            .split('<')
            .filter(|tag| tag.starts_with("button "))
            .filter(|tag| tag.contains(&format!(" aria-label=\"{label}\"")))
            .map(|tag| attr(tag, "data-size"))
            .collect();
        assert_eq!(sizes, ["sm", "md", "lg"], "{label}");
    }
}

#[test]
fn all_logical_placement_alignment_pairs_render_in_both_directions() {
    let html = render(|| {
        rsx! {
            for direction in ["ltr", "rtl"] {
                div { dir: direction,
                    for placement in [LayerPlacement::Above, LayerPlacement::Below, LayerPlacement::Start, LayerPlacement::End] {
                        for alignment in [DropdownMenuAlignment::Start, DropdownMenuAlignment::Center, DropdownMenuAlignment::End] {
                            MoreMenu { placement, alignment,
                                items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Edit"))],
                            }
                        }
                    }
                }
            }
        }
    });
    let actual: Vec<_> = html
        .split('<')
        .filter(|tag| tag.contains(" data-menu-presentation=\""))
        .map(|tag| (attr(tag, "data-placement"), attr(tag, "data-alignment")))
        .collect();
    let expected: Vec<_> = ["ltr", "rtl"]
        .iter()
        .flat_map(|_| {
            ["above", "below", "start", "end"]
                .into_iter()
                .flat_map(|placement| {
                    ["start", "center", "end"].map(|alignment| (placement, alignment))
                })
        })
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(html.matches("dir=\"rtl\"").count(), 1);
    assert_eq!(html.matches("dir=\"ltr\"").count(), 1);
}
