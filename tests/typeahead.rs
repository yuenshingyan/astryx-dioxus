use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    BaseTypeahead, BaseTypeaheadOption, ElementSize, FieldStatusInput, InputGroup, InputGroupText,
    InputStatusType, Typeahead, TypeaheadOption, TypeaheadSearchSource, TypeaheadStatusPlacement,
    TypeaheadWithOptions,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn banana() -> BaseTypeaheadOption {
    BaseTypeaheadOption {
        id: "banana".into(),
        label: "Banana".into(),
        description: None,
    }
}

#[component]
fn Fixture(
    #[props(default)] has_selection: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_base: bool,
) -> Element {
    let value = has_selection.then(banana);
    if is_base {
        return rsx! {
            BaseTypeahead { label: "Fruit", options: vec![banana()], value, on_change: |_| {} }
        };
    }
    rsx! {
        Typeahead { label: "Fruit", options: vec![banana()], value, is_disabled, on_change: |_| {} }
    }
}

#[test]
fn only_enabled_typeahead_with_a_selection_offers_clear() {
    let selected = render_element(rsx! { Fixture { has_selection: true } });
    assert!(selected.contains("value=\"Banana\""));
    assert!(selected.contains("aria-label=\"Fruit: Banana\""));
    assert!(selected.contains("tabindex=\"-1\""));
    let clear = selected
        .split("<button")
        .skip(1)
        .filter_map(|part| part.split('>').next())
        .find(|attrs| attrs.contains("aria-label=\"Clear Fruit selection\""))
        .expect("an accessible clear button for the selection");
    assert!(clear.contains("type=\"button\""));

    let empty = render_element(rsx! { Fixture {} });
    let disabled = render_element(rsx! { Fixture { has_selection: true, is_disabled: true } });
    let base = render_element(rsx! { Fixture { has_selection: true, is_base: true } });
    assert!(!disabled.contains("aria-label=\"Fruit: Banana\""));
    assert!(!disabled.contains("tabindex=\"-1\""));
    for html in [empty, disabled, base] {
        assert!(!html.contains("astryx-input-clear-button"));
    }
}

#[test]
fn disabled_grouped_typeahead_retains_a_described_readonly_combobox() {
    let html = render(|| {
        rsx! {
            InputGroup { label: "Routing", is_disabled: true,
                InputGroupText { "Team" }
                TypeaheadWithOptions {
                    label: "Department", value: Some(TypeaheadOption::from(banana())),
                    search_source: TypeaheadSearchSource::Local(vec![]), on_change: |_| {},
                    disabled_message: "Editor permission required",
                }
                InputGroupText { "Office" }
            }
        }
    });
    assert_eq!(html.matches("class=\"astryx-field ").count(), 1, "{html}");
    let input = html
        .split("<input")
        .nth(1)
        .unwrap()
        .split('>')
        .next()
        .unwrap();
    assert!(input.contains("role=\"combobox\""), "{input}");
    assert!(input.contains("aria-disabled=\"true\""), "{input}");
    assert!(input.contains(" readonly"), "{input}");
    assert!(
        !input.contains(" tabindex=") && !input.contains(" disabled"),
        "{input}"
    );
    let description = input
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("id=\"{description}\"")), "{html}");
    assert!(html.contains("Editor permission required"), "{html}");
}

#[test]
fn tooltip_status_and_full_width_stay_on_the_standalone_field() {
    let html = render(|| {
        rsx! {
            TypeaheadWithOptions {
                label: "Department", value: Some(TypeaheadOption::from(banana())),
                search_source: TypeaheadSearchSource::Local(vec![]), on_change: |_| {},
                has_clear: false, size: ElementSize::Large, width: Some(320.into()),
                is_required: true, is_label_hidden: true,
                status: FieldStatusInput { status_type: InputStatusType::Error,
                    message: Some("Select a department".into()), message_id: None },
                status_variant: TypeaheadStatusPlacement::Tooltip,
            }
        }
    });
    assert!(html.contains("width:320px"), "{html}");
    assert!(html.contains("data-size=\"lg\""), "{html}");
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(html.contains("aria-required=\"true\""), "{html}");
    assert!(html.contains("aria-invalid=\"true\""), "{html}");
    assert!(html.contains("aria-label=\"Validation message\""), "{html}");
    assert!(!html.contains("astryx-input-clear-button"), "{html}");
}
