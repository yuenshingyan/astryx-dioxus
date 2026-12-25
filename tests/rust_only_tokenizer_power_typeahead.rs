use std::cell::RefCell;
use std::future::pending;
use std::rc::Rc;

use dioxus::core::{ElementId, Mutation, Mutations};
use dioxus::html::{PlatformEventData, set_event_converter};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    BaseTypeaheadOption, PowerSearchClause, PowerSearchConfig, PowerSearchConfiguredField,
    PowerSearchFilterValue, PowerSearchPresentation, PowerSearchWithConfig, SelectorPresentation,
    TokenizerEdit, TokenizerOverflowBehavior, TokenizerWithOptions, TypeaheadOption,
    TypeaheadSearchContext, TypeaheadSearchResult, TypeaheadSearchSource, TypeaheadWithOptions,
};

mod event_conversion;

use event_conversion::{TestEventConverter, TestFormData, TestKeyboardData};

fn option(id: &str, label: &str) -> BaseTypeaheadOption {
    BaseTypeaheadOption {
        id: id.into(),
        label: label.into(),
        description: None,
    }
}

fn input_target(mutations: &Mutations) -> ElementId {
    mutations
        .edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        })
        .expect("the combobox receives native input")
}

fn type_query(dom: &VirtualDom, input: ElementId, query: &str) {
    let data = TestFormData {
        value: query.to_owned(),
    };
    let event = Event::new(Rc::new(PlatformEventData::new(Box::new(data))), true);
    dom.runtime().handle_event("input", event.into_any(), input);
}

fn key(dom: &VirtualDom, input: ElementId, key: Key, code: Code, is_composing: bool) -> bool {
    let data = TestKeyboardData {
        key,
        code,
        location: Location::Standard,
        is_auto_repeating: false,
        modifiers: Modifiers::empty(),
        is_composing,
    };
    let event = Event::new(Rc::new(PlatformEventData::new(Box::new(data))), true);
    dom.runtime()
        .handle_event("keydown", event.clone().into_any(), input);
    event.default_action_enabled()
}

type SearchRequests = Rc<RefCell<Vec<(String, TypeaheadSearchContext)>>>;

#[test]
fn typeahead_ignores_the_previous_query_publisher_after_replacement() {
    set_event_converter(Box::new(TestEventConverter));
    let requests = SearchRequests::default();
    let mut dom = VirtualDom::new_with_props(
        |requests: SearchRequests| {
            let search = use_callback(move |(query, context): (String, TypeaheadSearchContext)| {
                requests.borrow_mut().push((query, context));
                TypeaheadSearchResult::Pending(Box::pin(pending()))
            });
            rsx! {
                TypeaheadWithOptions { label: "City", value: None::<TypeaheadOption>,
                    on_change: |_| {}, debounce_ms: 0,
                    search_source: TypeaheadSearchSource::Custom { search, bootstrap: None },
                }
            }
        },
        requests.clone(),
    );
    let input = input_target(&dom.rebuild_to_vec());

    type_query(&dom, input, "a");
    let first = requests.borrow()[0].1.clone();
    first.update(vec![option("a", "Athens").into()]);
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(
        html.contains("Athens") && html.contains("aria-busy=\"true\""),
        "{html}"
    );

    type_query(&dom, input, "b");
    let second = requests.borrow()[1].1.clone();
    first.update(vec![option("late", "Late obsolete row").into()]);
    second.update(vec![
        option("b", "Berlin").into(),
        option("b", "Duplicate Berlin").into(),
    ]);
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(
        html.contains("Berlin") && html.contains("aria-activedescendant="),
        "{html}"
    );
    for stale in ["Athens", "Late obsolete row", "Duplicate Berlin"] {
        assert!(!html.contains(stale), "{html}");
    }
    let requests = requests.borrow();
    assert_eq!(
        requests
            .iter()
            .map(|(query, _)| query.as_str())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
}

type Edits = Rc<RefCell<Vec<(Vec<BaseTypeaheadOption>, TokenizerEdit)>>>;

#[test]
fn tokenizer_ignores_composing_enter_and_preserves_controlled_edit_metadata() {
    set_event_converter(Box::new(TestEventConverter));
    let edits = Edits::default();
    let mut dom = VirtualDom::new_with_props(
        |edits: Edits| {
            rsx! {
                TokenizerWithOptions { id: "labels", label: "Labels", html_name: "labelIds",
                    value: vec![option("existing", "Existing")], options: vec![option("incoming", "Incoming")],
                    presentation: SelectorPresentation::Popover,
                    on_change: move |edit| edits.borrow_mut().push(edit),
                }
            }
        },
        edits.clone(),
    );
    let input = input_target(&dom.rebuild_to_vec());
    type_query(&dom, input, "Incom");
    dom.render_immediate_to_vec();
    assert!(render(&dom).contains("role=\"option\""));
    assert!(!key(&dom, input, Key::ArrowDown, Code::ArrowDown, false));
    dom.render_immediate_to_vec();

    assert!(
        key(&dom, input, Key::Enter, Code::Enter, true),
        "IME confirmation must not be intercepted"
    );
    assert!(edits.borrow().is_empty());
    assert!(
        !key(&dom, input, Key::Enter, Code::Enter, false),
        "accepting a suggestion consumes Enter"
    );
    assert_eq!(
        *edits.borrow(),
        [(
            vec![
                option("existing", "Existing"),
                option("incoming", "Incoming")
            ],
            TokenizerEdit::Add(option("incoming", "Incoming")),
        )]
    );
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert_eq!(html.matches("name=\"labelIds\"").count(), 1, "{html}");
    assert!(html.contains("value=\"existing\""), "{html}");
}

#[test]
fn power_search_server_renders_locked_clauses_with_the_same_adaptive_overflow_contract() {
    let mut dom = VirtualDom::new(|| {
        let config = PowerSearchConfig::for_table(
            "Search",
            [PowerSearchConfiguredField::table_text("title", "Title")],
        );
        let filters = vec![PowerSearchClause {
            field: "title".into(),
            operator: "contains".into(),
            is_read_only: true,
            value: PowerSearchFilterValue::String("Caller-owned clause".into()),
        }];
        rsx! {
            PowerSearchWithConfig { config, filters, on_change: |_| {},
                presentation: PowerSearchPresentation::Adaptive,
                token_overflow_behavior: TokenizerOverflowBehavior::UnfocusedLayer,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "data-overflow=\"layer\"",
        "role=\"combobox\"",
        "Caller-owned clause",
        "astryx-tokenizer__overflow",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("astryx-token__remove"), "{html}");
}
