use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    ComplexSelector, MultiComboboxCell, MultiSelector, Selector, SelectorChoice, UseMultiCombobox,
    UseMultiComboboxOptions, use_multi_combobox,
};

const CONTROLLED_VALUE: &str = "édition / 01";

fn choices() -> Vec<SelectorChoice> {
    vec![
        SelectorChoice {
            value: CONTROLLED_VALUE.into(),
            label: "Edition".into(),
            is_disabled: false,
        },
        SelectorChoice {
            value: "archived".into(),
            label: "Archive".into(),
            is_disabled: true,
        },
    ]
}

fn native_fields() -> Element {
    rsx! {
        form {
            Selector {
                label: "Primary", options: choices(), value: Some(CONTROLLED_VALUE.into()),
                on_change: |_| (), html_name: "primary",
            }
            MultiSelector {
                label: "All editions", options: choices(), value: vec![CONTROLLED_VALUE.into(), "archived".into()],
                on_change: |_| (), html_name: "editions",
            }
            ComplexSelector {
                label: "Custom", value: (), on_change: |_| (), is_disabled: true,
                disabled_message: "Choose an account first",
            }
        }
    }
}

#[test]
fn native_form_defaults_keep_values_and_complex_tooltip_has_a_description_target() {
    let mut dom = VirtualDom::new(native_fields);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let mut selects = html.split("<select").skip(1);
    let single = selects.next().unwrap().split("</select>").next().unwrap();
    let multi = selects.next().unwrap().split("</select>").next().unwrap();
    assert!(single.contains("name=\"primary\""));
    assert!(single.contains(&format!(
        "data-astryx-selector-value=\"{CONTROLLED_VALUE}\""
    )));
    assert!(multi.contains("name=\"editions\""));
    assert!(multi.contains(" multiple"));
    for select in [single, multi] {
        let choice = select
            .split("<option")
            .find(|element| element.starts_with(' ') && element.contains("Edition</option>"))
            .unwrap();
        assert!(choice.contains(&format!("value=\"{CONTROLLED_VALUE}\"")));
        assert!(choice.contains(" selected"));
    }
    let archived = multi
        .split("<option")
        .find(|tag| tag.contains("Archive</option>"))
        .unwrap();
    assert!(archived.contains(" disabled") && archived.contains(" selected"));
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button") && tag.contains("aria-label=\"Custom\""))
        .unwrap();
    assert!(trigger.contains("aria-disabled=\"true\""));
    assert!(
        !trigger
            .split_whitespace()
            .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
    );
    let tip_id = trigger
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let tooltip = html
        .split('<')
        .find(|tag| tag.contains(&format!("id=\"{tip_id}\"")))
        .unwrap();
    assert!(tooltip.contains("role=\"tooltip\"") && tooltip.contains("Choose an account first"));
}

struct TestKey {
    key: Key,
    is_composing: bool,
}

impl ModifiersInteraction for TestKey {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl HasKeyboardData for TestKey {
    fn key(&self) -> Key {
        self.key.clone()
    }

    fn code(&self) -> Code {
        Code::Unidentified
    }

    fn location(&self) -> Location {
        Location::Standard
    }

    fn is_auto_repeating(&self) -> bool {
        false
    }

    fn is_composing(&self) -> bool {
        self.is_composing
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Default)]
struct ComboboxProbe {
    binding: RefCell<Option<UseMultiCombobox>>,
    commits: RefCell<Vec<String>>,
}

fn combobox(probe: Rc<ComboboxProbe>) -> Element {
    let record = probe.clone();
    let options = UseMultiComboboxOptions::new(
        choices(),
        "editions".into(),
        true,
        Callback::new(|_| false),
        Callback::new(|_| ()),
        Callback::new(move |value| record.commits.borrow_mut().push(value)),
    );
    probe.binding.replace(Some(use_multi_combobox(options)));
    VNode::empty()
}

#[test]
fn combobox_does_not_commit_during_ime_or_after_a_caller_veto() {
    let probe = Rc::new(ComboboxProbe::default());
    let mut dom = VirtualDom::new_with_props(combobox, probe.clone());
    dom.rebuild_in_place();
    let binding = probe.binding.borrow().clone().unwrap();
    binding.set_highlighted_index(0);
    dom.render_immediate_to_vec();
    let binding = probe.binding.borrow().clone().unwrap();
    assert_eq!(binding.highlighted_cell, MultiComboboxCell::Option);
    assert_eq!(
        binding.active_descendant_id.as_deref(),
        Some("editions-item-0")
    );
    for (is_composing, is_vetoed) in [(true, false), (false, true), (false, false)] {
        let event = Event::new(
            Rc::new(KeyboardData::new(TestKey {
                key: Key::Enter,
                is_composing,
            })),
            true,
        );
        if is_vetoed {
            event.prevent_default();
        }
        binding.on_key_down.call(event.clone());
        assert_eq!(event.default_action_enabled(), is_composing);
        assert_eq!(
            probe.commits.borrow().len(),
            usize::from(!is_composing && !is_vetoed)
        );
    }
    assert_eq!(probe.commits.borrow().as_slice(), &[CONTROLLED_VALUE]);
}
