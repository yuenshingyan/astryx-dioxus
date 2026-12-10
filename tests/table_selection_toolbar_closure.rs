use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, SectionVariant, Table, TableData, TableDataRow, TableSelectionIdKey,
    TableSelectionState, TableSelectionSummary, TableSelectionToolbar, TableSelectionUpdate,
    UseTableSelectionStateConfig, use_table_selection, use_table_selection_state,
};

#[component]
fn Matrix(size: ElementSize, variant: SectionVariant) -> Element {
    rsx! {
        TableSelectionToolbar {
            size, variant,
            selection: TableSelectionSummary {
                selected_count: 2,
                clear_selection: EventHandler::new(|()| {}),
            },
            start_content: rsx! { Button { label: "Archive" } },
        }
    }
}

#[test]
fn every_size_surface_pair_cascades_to_product_and_clear_actions() {
    for size in [ElementSize::Small, ElementSize::Medium, ElementSize::Large] {
        for (variant, name) in [
            (SectionVariant::SECTION, "section"),
            (SectionVariant::TRANSPARENT, "transparent"),
            (SectionVariant::MUTED, "muted"),
        ] {
            let mut dom = VirtualDom::new_with_props(Matrix, MatrixProps { size, variant });
            dom.rebuild_in_place();
            let html = render(&dom);
            assert!(html.contains(&format!("data-variant=\"{name}\"")), "{html}");
            let size_attribute = format!("data-size=\"{}\"", size.as_str());
            let toolbar = html
                .split('>')
                .find(|tag| tag.contains("role=\"toolbar\""))
                .unwrap();
            assert!(toolbar.contains(&size_attribute), "{html}");
            let buttons: Vec<_> = html.split("<button").skip(1).collect();
            assert_eq!(buttons.len(), 2, "{html}");
            for button in buttons {
                assert!(
                    button.split('>').next().unwrap().contains(&size_attribute),
                    "{html}"
                );
            }
        }
    }
}

#[derive(Default)]
struct SelectionProbe {
    keys: RefCell<HashSet<String>>,
    state: RefCell<Option<TableSelectionState>>,
    summary: RefCell<Option<TableSelectionSummary>>,
}

fn paired_selection(probe: Rc<SelectionProbe>) -> Element {
    let data = TableData {
        header: None,
        rows: ["loaded", "unselected"]
            .into_iter()
            .map(|id| TableDataRow {
                id: id.to_owned(),
                cells: vec![rsx! { "{id}" }],
            })
            .collect(),
        body_modifier: None,
    };
    let receiver = Rc::clone(&probe);
    let result = use_table_selection_state(UseTableSelectionStateConfig {
        data: &data.rows,
        id_key: TableSelectionIdKey::function(|row: &TableDataRow| row.id.clone()),
        selected_keys: probe.keys.borrow().clone(),
        set_selected_keys: EventHandler::new(move |update: TableSelectionUpdate| {
            update(&mut receiver.keys.borrow_mut())
        }),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
    })
    .unwrap();
    probe.state.replace(Some(result.selection_state.clone()));
    let summary = TableSelectionSummary::from(result.selection_state);
    probe.summary.replace(Some(summary.clone()));
    let selection = use_table_selection(result.selection_config.into());
    rsx! {
        TableSelectionToolbar {
            selection: summary,
            start_content: rsx! { Button { label: "Archive" } },
        }
        Table { data, selection }
    }
}

#[test]
fn shared_state_pairs_plugin_rows_with_complete_toolbar_count_and_clear() {
    let probe = Rc::new(SelectionProbe {
        keys: RefCell::new(HashSet::from([
            "loaded".to_owned(),
            "other-server-page".to_owned(),
        ])),
        ..SelectionProbe::default()
    });
    let mut dom = VirtualDom::new_with_props(paired_selection, Rc::clone(&probe));
    dom.rebuild_in_place();
    let html = render(&dom);
    let state = probe.state.borrow().clone().unwrap();
    assert_eq!(state.selected_keys(), &*probe.keys.borrow());
    assert_eq!(state.selected_count(), 2);
    assert!(state.has_selection());
    assert!(html.contains("2 selected"), "{html}");
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("type=\"checkbox\"").count(), 2, "{html}");
    assert!(html.contains("aria-label=\"Bulk actions\""), "{html}");
    assert!(html.contains("data-size=\"sm\""), "{html}");
    assert!(html.contains("data-variant=\"muted\""), "{html}");
    assert!(html.contains("Unselect All"), "{html}");

    // Exercise the exact callback passed to the toolbar, not a separate state clear.
    let summary = probe.summary.borrow().clone().unwrap();
    summary.clear_selection.call(());
    assert!(probe.keys.borrow().is_empty());
    let mut cleared = VirtualDom::new_with_props(paired_selection, Rc::clone(&probe));
    cleared.rebuild_in_place();
    let html = render(&cleared);
    let state = probe.state.borrow().clone().unwrap();
    assert!(state.selected_keys().is_empty());
    assert_eq!(state.selected_count(), 0);
    assert!(!state.has_selection());
    assert!(!html.contains("role=\"toolbar\""), "{html}");
    assert!(!html.contains("aria-selected=\"true\""), "{html}");
    assert!(!html.contains("Unselect All"), "{html}");
}

#[test]
fn caller_labels_and_rich_or_empty_count_content_are_preserved() {
    for is_empty in [false, true] {
        let mut dom = VirtualDom::new_with_props(custom_labels, is_empty);
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains("aria-label=\"Actions sur les rapports\""),
            "{html}"
        );
        assert!(html.contains("Tout désélectionner"), "{html}");
        assert!(!html.contains("7 selected"), "{html}");
        assert_eq!(html.contains("7 rapports"), !is_empty, "{html}");
        assert!(html.contains("Archive"), "{html}");
    }
}

fn custom_labels(is_empty: bool) -> Element {
    rsx! {
        TableSelectionToolbar {
            label: "Actions sur les rapports",
            clear_label: "Tout désélectionner",
            selection: TableSelectionSummary {
                selected_count: 7,
                clear_selection: EventHandler::new(|()| {}),
            },
            render_selection_label: Callback::new(move |count| {
                if is_empty { rsx! {} } else { rsx! { strong { "{count} rapports" } } }
            }),
            start_content: rsx! { Button { label: "Archive" } },
        }
    }
}
