use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DateInput, DateInputPresentation, InternationalizationProvider, NumberInput};

fn render_component(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

fn input_tags(html: &str) -> impl Iterator<Item = &str> {
    html.split("<input ")
        .skip(1)
        .filter_map(|input| input.split_once('>').map(|(tag, _)| tag))
}

fn input_tag<'a>(html: &'a str, id: &str) -> &'a str {
    let id = format!("id=\"{id}\"");
    input_tags(html)
        .find(|tag| tag.contains(&id))
        .unwrap_or_else(|| panic!("Missing input {id}: {html}"))
}

#[test]
fn number_input_ssr_keeps_the_decimal_fallback_and_spinbutton_semantics() {
    let html = render_component(|| {
        rsx! {
            InternationalizationProvider { locale: "ar-EG",
                NumberInput { label: "Amount", value: 1234.5, html_name: "amount" }
            }
        }
    });
    let input = input_tags(&html).next().expect("NumberInput control");
    for marker in [
        "type=\"text\"",
        "role=\"spinbutton\"",
        "inputmode=\"decimal\"",
        "name=\"amount\"",
        "value=\"1234.5\"",
        "aria-valuenow=\"1234.5\"",
    ] {
        assert!(input.contains(marker), "Missing {marker}: {input}");
    }
    let (_, id) = input.split_once(" id=\"").expect("NumberInput control ID");
    let (id, _) = id.split_once('"').expect("closed ID attribute");
    assert!(html.contains(&format!("for=\"{id}\"")), "{html}");
}

#[test]
fn date_input_preserves_platform_constraints_only_on_the_native_control() {
    let html = render_component(|| {
        rsx! {
            DateInput { id: "native-date", label: "Start", html_name: "start",
                presentation: DateInputPresentation::Native,
                min: "2028-01-01", max: "2028-12-31", value: "2028-02-29",
                is_required: true }
            DateInput { id: "custom-date", label: "End", html_name: "end",
                presentation: DateInputPresentation::Popover,
                min: "2028-01-01", max: "2028-12-31", value: "2028-03-01",
                is_required: true }
        }
    });
    let native = input_tag(&html, "native-date");
    for marker in [
        "type=\"date\"",
        "name=\"start\"",
        "value=\"2028-02-29\"",
        "min=\"2028-01-01\"",
        "max=\"2028-12-31\"",
        "aria-required=\"true\"",
    ] {
        assert!(native.contains(marker), "Missing {marker}: {native}");
    }
    assert!(!native.contains("aria-haspopup="), "{native}");
    let custom = input_tag(&html, "custom-date");
    assert!(custom.contains("role=\"combobox\""), "{custom}");
    for marker in ["name=\"end\"", "min=", "max="] {
        assert!(!custom.contains(marker), "Unexpected {marker}: {custom}");
    }
}
