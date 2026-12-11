use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/slider.rs"]
mod showcase;

use showcase::SliderExamples;

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!("{name}=\""))?
        .1
        .split_once('"')
        .map(|(value, _)| value)
}

#[test]
fn marks_recipe_has_five_labeled_ticks_at_pinned_values() {
    let html = render_element(rsx! { SliderExamples {} });
    let recipe = html
        .split_once("Slider — With Marks</h3>")
        .unwrap()
        .1
        .split_once("<h3>")
        .unwrap()
        .0;
    assert!(recipe.contains("inline-size:300px"));
    assert!(recipe.contains(">Volume</label>"));
    let input = recipe.split("<input ").nth(1).unwrap();
    assert_eq!(attribute(input, "aria-valuenow"), Some("50"));
    assert_eq!(attribute(input, "aria-valuemin"), Some("0"));
    assert_eq!(attribute(input, "aria-valuemax"), Some("100"));
    assert!(recipe.contains("class=\"astryx-slider__marks\" aria-hidden=\"true\""));
    let labels: Vec<_> = recipe
        .split("class=\"astryx-slider__mark-label\"")
        .skip(1)
        .map(|label| {
            let value = attribute(label, "data-mark-value").unwrap();
            let text = label.split_once('>').unwrap().1.split_once('<').unwrap().0;
            (value, text)
        })
        .collect();
    assert_eq!(
        labels,
        [
            ("0", "0"),
            ("25", "25"),
            ("50", "50"),
            ("75", "75"),
            ("100", "100")
        ]
    );
    assert_eq!(recipe.matches("class=\"astryx-slider__tick\"").count(), 5);
    assert_eq!(recipe.matches("data-filled=\"true\"").count(), 3);
}

#[test]
fn validation_recipe_pairs_each_severity_with_its_value_and_description() {
    let html = render_element(rsx! { SliderExamples {} });
    let recipe = html
        .split_once("Slider — Validation States</h3>")
        .unwrap()
        .1
        .split_once("<form")
        .unwrap()
        .0;
    let inputs: Vec<_> = recipe
        .split("<input ")
        .skip(1)
        .map(|input| input.split_once('>').unwrap().0)
        .collect();
    assert_eq!(inputs.len(), 3);
    for (input, (label, value, severity, message)) in inputs.into_iter().zip([
        ("CPU Usage", "95", "error", "CPU usage is critically high"),
        ("Memory", "50", "warning", "Memory usage is moderate"),
        ("Disk", "75", "success", "Disk usage is healthy"),
    ]) {
        assert_eq!(attribute(input, "aria-valuenow"), Some(value));
        assert_eq!(
            attribute(input, "aria-invalid"),
            (severity == "error").then_some("true")
        );
        let input_id = attribute(input, "id").unwrap();
        assert!(recipe.contains(&format!("for=\"{input_id}\"")));
        assert!(recipe.contains(&format!(">{label}</label>")));
        let status_id = attribute(input, "aria-describedby").unwrap();
        assert_eq!(status_id, format!("{input_id}-status"));
        let status = recipe.split_once(&format!("id=\"{status_id}\"")).unwrap().1;
        let status = status.split_once("</div>").unwrap().0;
        assert!(status.contains(message), "{label}: {status}");
        // The scale immediately preceding this input carries its severity.
        let before_input = recipe.split_once(&format!("id=\"{input_id}\"")).unwrap().0;
        assert_eq!(
            before_input
                .rsplit("data-status=\"")
                .next()
                .unwrap()
                .split('"')
                .next(),
            Some(severity)
        );
    }
}
