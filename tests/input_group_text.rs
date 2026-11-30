use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::InputGroupText;

#[path = "../examples/showcase/input_group_text.rs"]
mod input_group_text_examples;

use input_group_text_examples::InputGroupTextExamples;

#[test]
fn plain_text_isolated_without_changing_cell_direction() {
    let prefix = "https://";
    let html = render_element(rsx! { InputGroupText { id: "prefix", dir: "rtl", "{prefix}" } });
    assert!(
        html.contains("data-astryx-input-group-item=\"\"") && html.contains("dir=\"rtl\""),
        "{html}"
    );
    assert!(html.contains("<span dir=\"ltr\">https://</span>"), "{html}");
    assert!(
        !html.contains("role=") && !html.contains("tabindex="),
        "{html}"
    );
}

#[test]
fn rich_and_rtl_content_keep_their_direction() {
    let html =
        render_element(rsx! { InputGroupText { strong { "USD" } } InputGroupText { "السعر" } });
    assert!(
        html.contains("<strong>USD</strong>") && html.contains("السعر") && !html.contains("dir="),
        "{html}"
    );
}

#[test]
fn rich_addon_preserves_caller_direction_markup() {
    let html = render_element(rsx! {
        InputGroupText {
            span { dir: "rtl", "الخطة ", bdi { dir: "ltr", "+3 seats" } }
        }
    });
    assert!(
        html.contains("><span dir=\"rtl\">الخطة <bdi dir=\"ltr\">+3 seats</bdi></span></div>"),
        "{html}"
    );
}

#[test]
fn showcase_places_static_addons_around_independently_named_inputs() {
    let html = render_element(rsx! { InputGroupTextExamples {} });
    assert!(html.contains("InputGroup — Basic"), "{html}");
    for (id, prefix, input_name, suffix) in [
        (
            "input-group-text-basic",
            "<span dir=\"ltr\">$</span>",
            "Amount in US dollars",
            ">USD</span>",
        ),
        (
            "input-group-text-rtl-url",
            ">https://</span>",
            "Website domain name",
            ">.com</span>",
        ),
        (
            "input-group-text-rtl-protocol",
            ">https://</span>",
            "اسم نطاق الموقع",
            ">.com</span>",
        ),
        (
            "input-group-text-weight",
            "aria-hidden=\"true\"",
            "Weight in kilograms",
            ">kg</span>",
        ),
    ] {
        let (before_id, _) = html.split_once(&format!("id=\"{id}\"")).expect(id);
        let (before_row, _) = before_id
            .rsplit_once('<')
            .expect("start of row opening tag");
        let (attrs, rest) = html[before_row.len()..]
            .split_once('>')
            .expect("end of row opening tag");
        assert!(
            attrs.contains("role=\"group\"") && attrs.contains("aria-labelledby="),
            "{attrs}"
        );
        let (_, after_prefix) = rest.split_once(prefix).expect("prefix before input");
        let (_, after_input) = after_prefix.split_once("<input").expect("native input");
        let (input, after_input) = after_input.split_once('>').expect("end of input tag");
        assert!(
            input.contains(&format!("aria-label=\"{input_name}\"")),
            "{input}"
        );
        assert!(!input.contains("aria-labelledby="), "{input}");
        assert!(
            after_input.starts_with("<div") && after_input.contains(suffix),
            "{after_input}"
        );
    }
}
