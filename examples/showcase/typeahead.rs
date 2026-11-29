use dioxus::prelude::*;

use astryx_dioxus::{
    BaseTypeaheadOption, FieldStatusInput, Icon, IconSize, InputStatusType, Typeahead,
    TypeaheadOption, TypeaheadSearchResult, TypeaheadSearchSource, TypeaheadWithOptions,
};

#[component]
pub(super) fn TypeaheadExamples() -> Element {
    let mut value = use_signal(|| None::<BaseTypeaheadOption>);
    let mut should_keep_selection = use_signal(|| false);
    let mut clear_requests = use_signal(|| 0);
    let options = [
        "Apple",
        "Banana",
        "Cherry",
        "Date",
        "Elderberry",
        "Fig",
        "Grape",
        "Honeydew",
    ]
    .into_iter()
    .map(|fruit| BaseTypeaheadOption {
        id: fruit.to_lowercase(),
        label: fruit.into(),
        description: None,
    })
    .collect();
    rsx! {
        section { id: "typeahead-examples",
            h2 { "Typeahead" }
            Typeahead { label: "Fruit", placeholder: "Search fruits...", width: Some(320.into()),
                options, value: value(), on_change: move |next: Option<BaseTypeaheadOption>| {
                    if next.is_none() {
                        clear_requests += 1;
                        if should_keep_selection() { return; }
                    }
                    value.set(next);
                },
                description: "Choose a fruit from the results.",
            }
            label {
                input { id: "typeahead-keep-selection", r#type: "checkbox", checked: should_keep_selection(),
                    onchange: move |event| should_keep_selection.set(event.checked()),
                }
                "Keep the current selection when Clear is requested"
            }
            p { id: "typeahead-clear-requests", "Clear requests: {clear_requests}" }

            h2 { "Typeahead — Limited Results" }
            TypeaheadPattern { label: "Country", placeholder: "Search countries...", has_entries_on_focus: true, max_menu_items: 3,
                labels: &["United States", "United Kingdom", "Canada", "Australia", "Germany", "France", "Japan", "Brazil"] }

            h2 { "Typeahead — Search Field" }
            TypeaheadPattern { label: "Team member", placeholder: "Search people...", has_entries_on_focus: true, start_icon: search_icon(),
                labels: &["Olivia Martin", "Jackson Lee", "Isabella Nguyen", "William Kim", "Sofia Davis", "Lucas Brown", "Mia Wilson", "Ethan Jones"] }

            h2 { "Typeahead — With Helper Text" }
            TypeaheadPattern { label: "Department", placeholder: "Search departments...",
                description: "Select the department this request should be routed to",
                labels: &["Engineering", "Design", "Marketing", "Sales", "Product", "Finance", "Legal", "Operations"] }

            h2 { "Typeahead — With Validation" }
            TypeaheadPattern { label: "Office", placeholder: "Search offices...",
                status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Please select an office location".into()), message_id: None },
                labels: &["New York", "San Francisco", "London", "Berlin", "Tokyo", "Singapore", "Sydney", "Toronto"] }
        }
    }
}

#[component]
fn TypeaheadPattern(
    label: String,
    placeholder: String,
    labels: &'static [&'static str],
    #[props(default)] has_entries_on_focus: bool,
    #[props(default = 10)] max_menu_items: usize,
    #[props(default)] description: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] start_icon: Option<Element>,
) -> Element {
    let mut value = use_signal(|| None::<TypeaheadOption>);
    let search = use_callback(move |(query, _): (String, _)| {
        let query = query.to_lowercase();
        TypeaheadSearchResult::Ready(
            labels
                .iter()
                .copied()
                .filter(|label| label.to_lowercase().contains(&query))
                .map(pattern_option)
                .collect(),
        )
    });
    let bootstrap = use_callback(move |()| {
        TypeaheadSearchResult::Ready(labels.iter().copied().take(5).map(pattern_option).collect())
    });
    rsx! {
        TypeaheadWithOptions {
            label, placeholder, description, status, start_icon, has_entries_on_focus, max_menu_items,
            search_source: TypeaheadSearchSource::Custom { search, bootstrap: Some(bootstrap) },
            value: value(), on_change: move |next| value.set(next), width: Some(320.into()),
        }
    }
}

fn pattern_option(label: &str) -> TypeaheadOption {
    TypeaheadOption::from(BaseTypeaheadOption {
        id: label.to_lowercase(),
        label: label.into(),
        description: None,
    })
}

fn search_icon() -> Element {
    rsx! {
        Icon { size: IconSize::Small, icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "10.5", cy: "10.5", r: "6.5" }
                path { d: "m16 16 4 4" }
            }
        } }
    }
}
