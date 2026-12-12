use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Center, SizeValue, TypeaheadItem, TypeaheadItemContent, TypeaheadOption,
    TypeaheadSearchResult, TypeaheadSearchSource, TypeaheadWithOptions,
};

static PEOPLE: [(&str, &str); 5] = [
    ("Alice Johnson", "Engineer"),
    ("Bob Smith", "Designer"),
    ("Charlie Brown", "Product Manager"),
    ("Diana Prince", "Data Scientist"),
    ("Eve Davis", "QA Engineer"),
];

#[component]
pub(super) fn TypeaheadItemExamples() -> Element {
    rsx! {
        section { id: "typeahead-item-examples", "data-astryx-theme": "neutral",
            h2 { "TypeaheadItem" }
            h3 { "TypeaheadItem — Basic" }
            AssigneeTypeahead { id: "typeahead-item-basic", people: &PEOPLE[..3], bootstrap_count: 3 }
            h3 { "Typeahead Item" }
            AssigneeTypeahead { id: "typeahead-item-people", people: &PEOPLE, bootstrap_count: 4, has_avatar: true }
            h3 { "Narrow result" }
            TypeaheadItem { id: "typeahead-item-narrow", dir: "rtl", style: "width:120px", is_disabled: true,
                item: TypeaheadItemContent { label: "Charlie Brown — Product Manager".into(), element: None },
                description: "Product management and planning", icon: rsx! { Avatar { name: "Charlie Brown", "aria-hidden": "true" } },
            }
            h3 { "Grouped source results" }
            GroupedAssigneeTypeahead {}
        }
    }
}

#[component]
fn GroupedAssigneeTypeahead() -> Element {
    let mut value = use_signal(|| None::<TypeaheadOption>);
    let options = [None, Some("Design and Product"), Some("Design and Product")]
        .into_iter()
        .zip(PEOPLE)
        .enumerate()
        .map(|(index, (group, person))| TypeaheadOption {
            group: group.map(String::from),
            ..person_option((index, person))
        })
        .collect();
    rsx! {
        div { id: "typeahead-item-grouped",
            TypeaheadWithOptions {
                label: "Grouped assignees", value: value(), on_change: move |next| value.set(next),
                has_entries_on_focus: true, search_source: TypeaheadSearchSource::Local(options),
            }
        }
    }
}

#[component]
fn AssigneeTypeahead(
    id: String,
    people: &'static [(&'static str, &'static str)],
    bootstrap_count: usize,
    #[props(default)] has_avatar: bool,
) -> Element {
    let mut value = use_signal(|| None::<TypeaheadOption>);
    let search = use_callback(move |(query, _): (String, _)| {
        let query = query.to_lowercase();
        TypeaheadSearchResult::Ready(
            people
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, (label, _))| label.to_lowercase().contains(&query))
                .map(person_option)
                .collect(),
        )
    });
    let bootstrap = use_callback(move |()| {
        TypeaheadSearchResult::Ready(
            people
                .iter()
                .copied()
                .take(bootstrap_count)
                .enumerate()
                .map(person_option)
                .collect(),
        )
    });
    let render_item = use_callback(move |option: TypeaheadOption| {
        let icon = has_avatar.then(|| {
            let name = option.label.clone();
            rsx! { Avatar { name, size: AvatarSize::Medium, "aria-hidden": "true" } }
        });
        rsx! {
            TypeaheadItem {
                item: TypeaheadItemContent { label: option.label, element: option.element },
                description: option.description, icon, is_disabled: option.is_disabled,
            }
        }
    });
    rsx! {
        Center { id, width: SizeValue::from(320), max_width: SizeValue::from("100%"),
            TypeaheadWithOptions {
                label: "Assignee", placeholder: "Search people...", has_entries_on_focus: true,
                width: Some("100%".into()), value: value(), on_change: move |next| value.set(next),
                search_source: TypeaheadSearchSource::Custom { search, bootstrap: Some(bootstrap) },
                render_item: Some(render_item),
            }
        }
    }
}

fn person_option((index, (label, role)): (usize, (&str, &str))) -> TypeaheadOption {
    TypeaheadOption {
        id: (index + 1).to_string(),
        label: label.into(),
        description: Some(role.into()),
        group: None,
        is_disabled: false,
        element: None,
    }
}
