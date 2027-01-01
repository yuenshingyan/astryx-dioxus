use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_mutation_observer::{
    ContentCallback, ContentObservation, observe_content,
};

const GROUP: &str = "[data-astryx-checkbox-list]";
pub(super) const OPTION: &str = "data-astryx-checkbox-list-input";
pub(super) const OPTION_CHANGE: &str = "astryx-checkbox-list-option-change";

pub(super) fn use_required_group(needs_validation: bool) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<RequiredGroup>)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let mut mounted = use_signal(|| None::<Element>);
    let update = controller.clone();
    use_effect(use_reactive(&needs_validation, move |needs_validation| {
        let root = mounted();
        let mut current = update.borrow_mut();
        if let Some(root) = root.filter(|_| needs_validation) {
            if current.as_ref().is_none_or(|current| current.group != root) {
                drop(current.take());
                *current = RequiredGroup::new(root);
            }
        } else {
            drop(current.take());
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        mounted.set(event.data().downcast::<Element>().cloned());
    })
}

struct RequiredGroup {
    group: Element,
    required: Rc<RefCell<Option<HtmlInputElement>>>,
    _content: ContentObservation,
    _option_change: InputSubscription,
}

impl RequiredGroup {
    fn new(group: Element) -> Option<Self> {
        let required = Rc::new(RefCell::new(None));
        let content = observe_content(
            &group,
            ContentCallback::new({
                let group = group.clone();
                let required = required.clone();
                move || Self::update(&group, &required)
            }),
        )?;
        let option_change = listen_input(
            &group,
            OPTION_CHANGE,
            {
                let group = group.clone();
                let required = required.clone();
                move |event| {
                    if let Some(target) = event
                        .target()
                        .and_then(|target| target.dyn_into::<Element>().ok())
                        && owns(&group, &target)
                    {
                        Self::update(&group, &required);
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        Self::update(&group, &required);
        Some(Self {
            group,
            required,
            _content: content,
            _option_change: option_change,
        })
    }

    fn update(group: &Element, required: &RefCell<Option<HtmlInputElement>>) {
        let Some(document) = group.owner_document() else {
            return;
        };
        let Ok(rows) = group.query_selector_all("[data-astryx-checkbox-list-input]") else {
            return;
        };
        let boxes: Vec<_> = (0..rows.length())
            .filter_map(|index| {
                let row = rows.item(index)?.dyn_into::<Element>().ok()?;
                if !owns(group, &row) {
                    return None;
                }
                let input = document.get_element_by_id(&row.get_attribute(OPTION)?)?;
                if !owns(group, &input) {
                    return None;
                }
                input.dyn_into::<HtmlInputElement>().ok()
            })
            .collect();
        // The native checked property is transient during activation; validate the controlled value.
        let next = if boxes
            .iter()
            .any(|input| input.get_attribute("data-checked").as_deref() == Some("true"))
        {
            None
        } else {
            boxes.into_iter().find(|input| {
                !input.read_only()
                    && !input
                        .matches(":disabled,[aria-disabled=true]")
                        .unwrap_or(false)
            })
        };
        let mut required = required.borrow_mut();
        if *required == next {
            return;
        }
        if let Some(input) = required.take() {
            input.set_required(false);
        }
        if let Some(input) = &next {
            input.set_required(true);
        }
        *required = next;
    }
}

impl Drop for RequiredGroup {
    fn drop(&mut self) {
        if let Some(input) = self.required.borrow_mut().take() {
            input.set_required(false);
        }
    }
}

fn owns(group: &Element, element: &Element) -> bool {
    element.closest(GROUP).ok().flatten().as_ref() == Some(group)
}
