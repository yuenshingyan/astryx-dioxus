use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, FocusEvent as NativeFocusEvent, window};

use astryx_dioxus::{
    Button, ButtonVariant, ListFocusItem, SpacingStep, StackCrossAlignment, StackRenderProps, Text,
    TextType, UseListFocusOptions, UseTypeaheadOptions, VStack, use_list_focus, use_typeahead,
};

const COUNTRIES: [&str; 8] = [
    "Belgium", "Brazil", "Bulgaria", "Canada", "Chile", "Denmark", "Éire", "Finland",
];

#[component]
pub(super) fn UseTypeaheadExamples() -> Element {
    let mut selected = use_signal(|| None::<&'static str>);
    let focus = use_list_focus(UseListFocusOptions {
        item_selector: "button".into(),
        has_roving_tab_index: true,
        ..UseListFocusOptions::default()
    });
    let labels = focus.clone();
    let matched = focus.clone();
    let current = focus.clone();
    let mut options = UseTypeaheadOptions::new(
        use_callback(move |()| {
            labels
                .get_items()
                .iter()
                .map(ListFocusItem::text_content)
                .collect()
        }),
        use_callback(move |index| {
            if let Ok(index) = i32::try_from(index) {
                matched.focus_item(index);
            }
        }),
    );
    options.get_current_index = Some(use_callback(move |()| current_index(&current.get_items())));
    let typeahead = use_typeahead(options);
    let status = selected().unwrap_or("none");
    let list_ref = focus.list_ref;
    let handle_focus = focus.handle_focus;
    let handle_key_down = focus.handle_key_down;

    rsx! {
        section { id: "use-typeahead-examples",
            h2 { "useTypeahead — Type to Focus a Country" }
            VStack { gap: SpacingStep::Three, h_align: StackCrossAlignment::Start,
                VStack {
                    h_align: StackCrossAlignment::Start,
                    // GlobalAttributes omits bubbling focus events; attach them to the native root.
                    as_element: move |props: StackRenderProps| rsx! {
                        div {
                            id: "use-typeahead-countries", role: "group", aria_label: "Country",
                            onmounted: list_ref, onfocusin: handle_focus,
                            onfocusout: move |event| {
                                if !stays_in_group(&event) {
                                    typeahead.reset();
                                }
                            },
                            onkeydown: move |event| {
                                if typeahead.on_key_down(&event) {
                                    event.prevent_default();
                                } else {
                                    handle_key_down.call(event);
                                }
                            },
                            ..props.attributes,
                            {props.children}
                        }
                    },
                    for country in COUNTRIES {
                        Button { key: "{country}", label: country, variant: ButtonVariant::Ghost,
                            aria_pressed: if selected() == Some(country) { "true" } else { "false" },
                            onclick: move |_| selected.set(Some(country)),
                        }
                    }
                }
                Text { id: "use-typeahead-selection", text_type: TextType::SUPPORTING, "Selected: {status}" }
            }
        }
    }
}

fn current_index(items: &[ListFocusItem]) -> i32 {
    #[cfg(target_arch = "wasm32")]
    if let Some(active) = window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element())
        && let Some(index) = items
            .iter()
            .position(|item| active.is_same_node(Some(item.as_element())))
    {
        return i32::try_from(index).unwrap_or(-1);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = items;
    -1
}

fn stays_in_group(event: &FocusEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<NativeFocusEvent>()
            .and_then(NativeFocusEvent::related_target)
            .and_then(|target| target.dyn_into::<DomElement>().ok())
            .is_some_and(|element| {
                element
                    .closest("#use-typeahead-countries")
                    .is_ok_and(|group| group.is_some())
            })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = event;
        false
    }
}
