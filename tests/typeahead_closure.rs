use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, InputStatusType, TypeaheadOption, TypeaheadSearchSource, TypeaheadWithOptions,
};

#[test]
fn validation_recipe_renders_inline_error_describing_office_combobox() {
    // EventHandler props must be constructed inside the mounted Dioxus runtime.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TypeaheadWithOptions {
                label: "Office", placeholder: "Search offices...",
                value: None::<TypeaheadOption>,
                search_source: TypeaheadSearchSource::Local(vec![]), on_change: |_| {},
                status: FieldStatusInput {
                    status_type: InputStatusType::Error,
                    message: Some("Please select an office location".into()), message_id: None,
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let input = html.split("<input").nth(1).expect("Office input");
    let input = input.split('>').next().expect("input attributes");
    assert!(input.contains("role=\"combobox\""), "{html}");
    assert!(
        input.contains("placeholder=\"Search offices...\""),
        "{html}"
    );
    assert!(input.contains("aria-invalid=\"true\""), "{html}");
    let status_id = input
        .split("aria-describedby=\"")
        .nth(1)
        .expect("error description reference")
        .split('"')
        .next()
        .expect("description ID");
    assert!(!status_id.is_empty(), "{html}");
    assert!(html.contains(&format!("id=\"{status_id}\"")), "{html}");
    assert_eq!(html.matches("Please select an office location").count(), 1);
    assert!(html.contains("astryx-field-status"), "{html}");
    assert!(html.contains("data-status=\"error\""), "{html}");
    assert!(
        !html.contains("aria-label=\"Validation message\""),
        "{html}"
    );
}
