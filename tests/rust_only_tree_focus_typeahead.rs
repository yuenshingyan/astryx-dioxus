use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::html::{PlatformEventData, set_event_converter};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TreeList, TreeListItemData, UseTreeFocusOptions, UseTypeaheadOptions, use_tree_focus,
    use_typeahead,
};

mod event_conversion;

use event_conversion::{TestEventConverter, TestMouseData};

struct PrintableKey;

impl ModifiersInteraction for PrintableKey {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl HasKeyboardData for PrintableKey {
    fn key(&self) -> Key {
        Key::Character("é".into())
    }

    fn code(&self) -> Code {
        Code::KeyE
    }

    fn location(&self) -> Location {
        Location::Standard
    }

    fn is_auto_repeating(&self) -> bool {
        false
    }

    fn is_composing(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn unmounted_tree_and_typeahead_do_not_consume_a_printable_key() {
    fn app() -> Element {
        let focus = use_tree_focus(UseTreeFocusOptions {
            has_roving_tab_index: true,
            on_active_change: Some(use_callback(|_| panic!("unexpected focus change"))),
            ..UseTreeFocusOptions::default()
        });
        let typeahead = use_typeahead(UseTypeaheadOptions::new(
            use_callback(|()| panic!("unexpected label lookup")),
            use_callback(|_| panic!("unexpected typeahead match")),
        ));
        let key = Event::new(Rc::new(KeyboardData::new(PrintableKey)), true);
        focus.handle_key_down.call(key.clone());
        assert!(!typeahead.on_key_down(&key));
        assert!(key.default_action_enabled());
        assert!(!focus.focus_first());
        assert!(!focus.focus_last());
        typeahead.reset();
        rsx! {
            ul { role: "tree", "aria-label": "Cities",
                li { role: "treeitem", tabindex: 0, "Évora" }
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("tabindex=0>Évora</li>"), "{html}");
}

#[test]
fn tree_activation_can_veto_disclosure_without_changing_selection() {
    set_event_converter(Box::new(TestEventConverter));
    let should_veto = Rc::new(Cell::new(true));
    let calls = Rc::new(Cell::new(0));
    let mut dom = VirtualDom::new_with_props(
        |(should_veto, calls): (Rc<Cell<bool>>, Rc<Cell<usize>>)| {
            let onclick = use_callback(move |event: MouseEvent| {
                calls.set(calls.get() + 1);
                if should_veto.get() {
                    event.prevent_default();
                }
            });
            let branch = TreeListItemData {
                children: vec![TreeListItemData {
                    is_selected: true,
                    ..TreeListItemData::new("leaf", "Ångström")
                }],
                onclick: Some(onclick),
                ..TreeListItemData::new("branch", "Projects")
            };
            rsx! { TreeList { label: "Library", items: vec![branch] } }
        },
        (should_veto.clone(), calls.clone()),
    );
    let branch = dom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "data-actionable",
                value: AttributeValue::Text(value),
                id,
                ..
            } if value == "true" => Some(id),
            _ => None,
        })
        .expect("the actionable branch row receives activation");

    for (is_vetoed, expanded) in [(true, "false"), (false, "true"), (false, "false")] {
        should_veto.set(is_vetoed);
        let event = Event::new(
            Rc::new(PlatformEventData::new(Box::new(TestMouseData))),
            true,
        );
        dom.runtime()
            .handle_event("click", event.into_any(), branch);
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert!(
            html.contains(&format!("aria-expanded=\"{expanded}\"")),
            "{html}"
        );
        assert_eq!(
            html.contains("role=\"group\" hidden"),
            expanded == "false",
            "{html}"
        );
        assert!(
            html.contains("aria-label=\"Ångström\" aria-selected=\"true\""),
            "{html}"
        );
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 1, "{html}");
    }
    assert_eq!(calls.get(), 3);
}
