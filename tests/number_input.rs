use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ElementSize, FormLayout, FormOptionality, NumberInput, SizeProvider};

#[path = "../examples/showcase/number_input.rs"]
mod showcase;

use showcase::NumberInputExamples;

fn input_tags(html: &str) -> impl Iterator<Item = &str> {
    html.split("<input ")
        .skip(1)
        .filter_map(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
}

#[test]
fn number_input_exposes_the_controlled_value_and_disabled_gates() {
    let html = render_element(rsx! {
        NumberInput { label: "Amount", html_name: "amount", value: 2.25,
            min: -0.25, max: 10.5, step: 0.125, units: "kg", has_clear: true,
        }
        NumberInput { label: "Fixed", html_name: "fixed", value: 3.0, is_read_only: true, has_clear: true }
        NumberInput { label: "Unavailable", html_name: "unavailable", value: 4.0,
            is_read_only: true, is_disabled: true, has_clear: true,
        }
    });
    let tags: Vec<_> = input_tags(&html).collect();
    assert_eq!(tags.len(), 3, "{html}");
    for attribute in [
        "role=\"spinbutton\"",
        "inputmode=\"decimal\"",
        "name=\"amount\"",
        "value=\"2.25\"",
        "aria-valuenow=\"2.25\"",
        "aria-valuemin=\"-0.25\"",
        "aria-valuemax=\"10.5\"",
        "aria-describedby=",
    ] {
        assert!(tags[0].contains(attribute), "{}", tags[0]);
    }
    assert!(html.contains(">kg</span>"), "{html}");
    assert_eq!(html.matches("astryx-input-clear-button").count(), 1);
    assert!(html.contains("aria-label=\"Clear Amount\""), "{html}");
    assert!(tags[1].contains("name=\"fixed\"") && tags[1].contains(" readonly"));
    assert!(!tags[1].contains(" disabled"));
    assert!(tags[2].contains(" disabled") && !tags[2].contains("name="));
}

#[test]
fn number_input_inherits_size_and_requiredness_without_changing_native_validation() {
    let html = render_element(rsx! {
        NumberInput { label: "Default", value: None }
        SizeProvider { size: ElementSize::Small,
            FormLayout { default_optionality: FormOptionality::Required,
                NumberInput { label: "Hidden but named", value: None, is_label_hidden: true }
            }
        }
        SizeProvider { size: ElementSize::Large,
            NumberInput { label: "Required", value: None, is_required: true }
        }
    });
    for size in ["sm", "md", "lg"] {
        assert!(html.contains(&format!("data-size=\"{size}\"")), "{html}");
    }
    let tags: Vec<_> = input_tags(&html).collect();
    assert_eq!(tags.len(), 3, "{html}");
    assert!(!tags[0].contains("aria-required"));
    assert!(tags[1].contains("aria-required=\"true\"") && !tags[1].contains(" required"));
    assert!(tags[2].contains("aria-required=\"true\"") && tags[2].contains(" required"));
    let (_, id) = tags[1].split_once("id=\"").unwrap();
    let id = id.split_once('"').unwrap().0;
    assert!(html.contains(&format!("for=\"{id}\"")), "{html}");
    assert!(html.contains("Hidden but named") && html.contains("data-label-hidden=\"true\""));
}

#[test]
fn number_input_fractional_step_showcase_exposes_bounds_units_and_placeholder() {
    let html = render_element(rsx! { NumberInputExamples {} });
    let precision = html.split_once("id=\"number-input-precision\"").unwrap().1;
    let precision = precision.split_once("</h3>").unwrap().1;
    let control = input_tags(precision).next().unwrap();
    for attribute in [
        "value=\"0\"",
        "aria-valuenow=\"0\"",
        "aria-valuemin=\"-0.25\"",
        "aria-valuemax=\"1.125\"",
        "placeholder=\"Enter weight\"",
    ] {
        assert!(control.contains(attribute), "{control}");
    }
    let precision = precision.split("</output>").next().unwrap();
    assert!(precision.contains(">kg</span>"), "{precision}");
    assert!(
        precision.contains("aria-label=\"Clear Weight\""),
        "{precision}"
    );
    assert!(precision.contains("id=\"number-input-precision-changes\""));
}

#[test]
fn number_input_showcase_status_controls_preserve_values_and_error_only_invalidity() {
    let html = render_element(rsx! { NumberInputExamples {} });
    let statuses = html.split_once("id=\"number-input-statuses\"").unwrap().1;
    let statuses = statuses
        .split_once("id=\"number-input-with-units\"")
        .unwrap()
        .0;
    let controls: Vec<_> = input_tags(statuses).collect();
    assert_eq!(controls.len(), 3, "{statuses}");
    for (control, (value, is_invalid)) in
        controls
            .iter()
            .zip([("-5", true), ("150", false), ("25", false)])
    {
        assert!(control.contains(&format!("value=\"{value}\"")), "{control}");
        assert!(
            control.contains(&format!("aria-valuenow=\"{value}\"")),
            "{control}"
        );
        assert_eq!(control.contains("aria-invalid=\"true\""), is_invalid);
        let description = control.split_once("aria-describedby=\"").unwrap().1;
        let description = description.split_once('"').unwrap().0;
        for id in description.split_whitespace() {
            assert!(statuses.contains(&format!("id=\"{id}\"")), "{statuses}");
        }
    }
    assert_eq!(
        statuses.matches("astryx-number-input__status-icon").count(),
        3
    );
    assert_eq!(statuses.matches("data-variant=\"attached\"").count(), 3);
}

#[test]
fn number_input_with_units_preserves_discount_suffix_and_range() {
    let html = render_element(rsx! { NumberInputExamples {} });
    let recipe = html.split_once("id=\"number-input-with-units\"").unwrap().1;
    let recipe = recipe
        .split_once("id=\"number-input-precision\"")
        .unwrap()
        .0;
    let controls: Vec<_> = input_tags(recipe).collect();
    assert_eq!(controls.len(), 1, "{recipe}");
    let control = controls[0];
    for attribute in [
        "role=\"spinbutton\"",
        "placeholder=\"Enter discount\"",
        "value=\"50\"",
        "aria-valuenow=\"50\"",
        "aria-valuemin=\"0\"",
        "aria-valuemax=\"100\"",
    ] {
        assert!(control.contains(attribute), "{control}");
    }
    let id = control
        .split_once("id=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    assert!(recipe.contains(&format!("for=\"{id}\"")), "{recipe}");
    assert!(recipe.contains(">Discount</label>"), "{recipe}");
    let units_id = control
        .split_once("aria-describedby=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    assert_eq!(units_id.split_whitespace().count(), 1, "{control}");
    let suffix = recipe
        .split("<span ")
        .find(|span| {
            span.split_once('>')
                .is_some_and(|(attributes, _)| attributes.contains("astryx-number-input__units"))
        })
        .unwrap()
        .split_once("</span>")
        .unwrap()
        .0;
    assert!(suffix.contains(&format!("id=\"{units_id}\"")), "{suffix}");
    assert!(suffix.ends_with(">%"), "{suffix}");
    assert!(!control.contains("aria-invalid"), "{control}");
    assert!(!recipe.contains("astryx-input-clear-button"), "{recipe}");
}

#[test]
fn number_input_showcase_renders_the_named_patterns() {
    let html = render_element(rsx! { NumberInputExamples {} });
    assert!(html.contains("<h2>NumberInput</h2>"));
    let quantity = input_tags(&html).next().unwrap();
    assert!(
        quantity.contains("placeholder=\"Enter quantity\"") && quantity.contains("value=\"0\"")
    );
    for (id, expected) in [
        (
            "clearable",
            &[
                "NumberInput — Clearable",
                "Clear Progress",
                "value=\"75\"",
                "aria-valuemin=\"0\"",
                "aria-valuemax=\"100\"",
                ">%<",
            ][..],
        ),
        (
            "range",
            &[
                "NumberInput — Range Constrained",
                "Team Size",
                "placeholder=\"1–50\"",
                "Number of people on the team",
                "value=\"3\"",
                "aria-valuemin=\"1\"",
                "aria-valuemax=\"50\"",
            ],
        ),
        (
            "statuses",
            &[
                "NumberInput — Status Variants",
                "Must be a positive amount",
                "Exceeds typical team size",
                "On track",
                "data-status=\"error\"",
                "data-status=\"warning\"",
                "data-status=\"success\"",
            ],
        ),
        (
            "with-units",
            &[
                "NumberInput — With Units",
                "Discount",
                "value=\"50\"",
                "aria-valuemin=\"0\"",
                "aria-valuemax=\"100\"",
                ">%<",
            ],
        ),
    ] {
        let (_, pattern) = html
            .split_once(&format!("id=\"number-input-{id}\""))
            .unwrap();
        let pattern = pattern.split_once("</h3>").unwrap().1;
        let pattern = pattern.split("<h3>").next().unwrap();
        for &text in expected.iter().skip(1) {
            assert!(pattern.contains(text), "{id} is missing {text}: {pattern}");
        }
        assert!(html.contains(&format!("<h3>{}</h3>", expected[0])));
    }
}
