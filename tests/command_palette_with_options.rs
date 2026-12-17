use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CommandPaletteInput, CommandPaletteItemRenderProps, CommandPaletteWithOptions, SizeValue,
    TypeaheadOption, TypeaheadSearchSource,
};

fn items() -> Vec<TypeaheadOption> {
    [
        ("u", "Ungrouped", None, false),
        ("a", "Alpha", Some("First"), false),
        ("b", "Beta", Some("Second"), false),
        ("a2", "Another", Some("First"), false),
        ("d", "Disabled", Some("Second"), true),
        ("blank", "Blank group", Some(""), false),
    ]
    .into_iter()
    .map(|(id, label, group, is_disabled)| TypeaheadOption {
        id: id.into(),
        label: label.into(),
        group: group.map(str::to_owned),
        is_disabled,
        description: Some("Details".into()),
        element: None,
    })
    .collect()
}

#[test]
fn grouping_merges_headings_in_first_seen_order_then_appends_ungrouped() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteWithOptions { is_open:true,is_inline:true,on_open_change:|_|{},
                search_source:TypeaheadSearchSource::Local(items()),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let positions = [
        "data-value=\"a\"",
        "data-value=\"a2\"",
        "data-value=\"b\"",
        "data-value=\"d\"",
        "data-value=\"blank\"",
        "data-value=\"u\"",
    ]
    .map(|value| {
        html.find(value)
            .unwrap_or_else(|| panic!("missing {value}: {html}"))
    });
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(html.matches("role=\"group\"").count(), 3);
    assert!(html.contains("aria-label=\"First\""));
    assert!(html.contains("aria-label=\"Second\""));
    assert!(html.contains("aria-label=\"\""));
    assert_eq!(html.matches("aria-selected=\"false\"").count(), 6);
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1);
    assert!(!html.contains("aria-activedescendant="));
    assert!(!html.contains("data-highlighted="));
    assert!(!html.contains("autofocus"));
}

#[test]
fn selected_value_and_custom_content_are_independent_of_disabled_highlight() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteWithOptions { is_open:true,is_inline:true,on_open_change:|_|{},
                search_source:TypeaheadSearchSource::Local(items()),value:"d".to_owned(),
                render_item:move |props:CommandPaletteItemRenderProps|rsx! {
                    span { "{props.item.label} / {props.item.description.as_deref().unwrap_or_default()} / {props.is_selected}" }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(html.contains("Disabled / Details / true"));
    assert!(!html.contains("aria-activedescendant="));
    assert!(!html.contains("data-highlighted="));
}

#[test]
fn picker_bootstrap_highlights_only_its_selected_value_without_owning_selection() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteWithOptions { is_open:true,on_open_change:|_|{},
                search_source:TypeaheadSearchSource::Local(items()),value:"b".to_owned(),
                width:SizeValue::from("72vw"),max_height:SizeValue::from(360),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "<dialog ",
        "--_dialog-width:72vw",
        "--_dialog-max-height:360px",
        "aria-activedescendant=",
        "data-autofocus=\"true\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert_eq!(html.matches("data-highlighted=\"highlighted\"").count(), 1);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
}

#[test]
fn empty_bootstrap_preserves_custom_slots_without_fake_listbox_or_live_status() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteWithOptions { is_open:true,is_inline:true,on_open_change:|_|{},
                search_source:TypeaheadSearchSource::Local(Vec::new()),
                input:rsx!{ CommandPaletteInput {label:"Find a command",placeholder:"Custom query"} },
                footer:rsx!{ em {"Custom footer"} },
                empty_bootstrap_text:rsx!{ strong {"Start here"} },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "aria-label=\"Find a command\"",
        "Custom query",
        "<em>Custom footer</em>",
        "<strong>Start here</strong>",
        "aria-expanded=\"false\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in [
        "role=\"listbox\"",
        "role=\"status\"",
        "aria-live=",
        "aria-controls=",
        "Navigate",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}

#[test]
fn duplicate_ids_keep_first_matching_result_like_existing_search_engine() {
    let mut dom = VirtualDom::new(|| {
        let mut entries = items();
        let mut duplicate = entries[1].clone();
        duplicate.label = "Duplicate label".into();
        entries.push(duplicate);
        rsx! { CommandPaletteWithOptions {is_open:true,is_inline:true,on_open_change:|_|{},search_source:TypeaheadSearchSource::Local(entries)} }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-value=\"a\"").count(), 1);
    assert!(!html.contains("Duplicate label"));
}
