use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    PowerSearch, PowerSearchChange, PowerSearchChangeType, PowerSearchChoice, PowerSearchClause,
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchConfiguredOperator,
    PowerSearchEditorKind, PowerSearchEntity, PowerSearchField, PowerSearchFieldDefinition,
    PowerSearchFieldType, PowerSearchFilter, PowerSearchFilterValue, PowerSearchOperator,
    PowerSearchOperatorLabel, PowerSearchPresentation, PowerSearchResultCount, PowerSearchRow,
    PowerSearchRowValue, PowerSearchValue, PowerSearchValueKind, PowerSearchWithConfig, Table,
    use_power_search_config,
};

#[component]
pub(super) fn PowerSearchExamples() -> Element {
    let mut filters = use_signal(|| {
        vec![
            PowerSearchFilter {
                field: "status".into(),
                operator: "is".into(),
                value: PowerSearchValue::Enum("open".into()),
            },
            PowerSearchFilter {
                field: "title".into(),
                operator: "contains".into(),
                value: PowerSearchValue::Text("dashboard".into()),
            },
        ]
    });
    let fields = vec![
        PowerSearchField {
            key: "status".into(),
            label: "Status".into(),
            operators: vec![PowerSearchOperator {
                key: "is".into(),
                label: "is".into(),
                kind: PowerSearchValueKind::Enum(
                    [
                        ("open", "Open"),
                        ("in_progress", "In Progress"),
                        ("closed", "Closed"),
                    ]
                    .into_iter()
                    .map(|(value, label)| PowerSearchChoice {
                        value: value.into(),
                        label: label.into(),
                    })
                    .collect(),
                ),
            }],
        },
        PowerSearchField {
            key: "title".into(),
            label: "Title".into(),
            operators: vec![PowerSearchOperator {
                key: "contains".into(),
                label: "contains".into(),
                kind: PowerSearchValueKind::Text,
            }],
        },
    ];
    rsx! {
        section { id: "power-search-examples",
            h2 { "Power Search" }
            div { style: "max-inline-size:400px",
                PowerSearch { label: "Search filters", fields, filters: filters(),
                    on_change: move |next| filters.set(next), placeholder: "Search by status, title...",
                }
            }
            PowerSearchClosureCases {}
            KeepPopoverOnEveryDevice {}
            PowerSearchContentSearch {}
            PowerSearchFullFeatured {}
            PowerSearchPresetFilters {}
            PowerSearchSearchWithTable {}
            PowerSearchShowcase {}
            UsePowerSearchConfigHookUsage {}
        }
    }
}

#[component]
fn PowerSearchClosureCases() -> Element {
    let mut filters = use_signal(|| {
        let mut locked = clause(
            "title",
            "contains",
            PowerSearchFilterValue::String("locked".into()),
        );
        locked.is_read_only = true;
        vec![
            locked,
            clause(
                "title",
                "contains",
                PowerSearchFilterValue::String("editable".into()),
            ),
        ]
    });
    let mut changes = use_signal(Vec::<String>::new);
    let mut is_read_only = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    let mut has_clear = use_signal(|| true);
    let mut is_label_hidden = use_signal(|| true);
    let mut presentation = use_signal(PowerSearchPresentation::default);
    let mut autofocus = use_signal(|| None::<bool>);
    rsx! {
        section { id: "power-search-closure",
            h3 { "Controlled state contract" }
            label { input { r#type: "checkbox", checked: is_read_only(), onchange: move |event| is_read_only.set(event.checked()) } "Read only" }
            label { input { r#type: "checkbox", checked: is_disabled(), onchange: move |event| is_disabled.set(event.checked()) } "Disabled" }
            label { input { r#type: "checkbox", checked: has_clear(), onchange: move |event| has_clear.set(event.checked()) } "Has clear" }
            label { input { r#type: "checkbox", checked: is_label_hidden(), onchange: move |event| is_label_hidden.set(event.checked()) } "Hidden label" }
            select { "aria-label": "Closure presentation", onchange: move |event| presentation.set(match event.value().as_str() {
                "popover" => PowerSearchPresentation::Popover,
                "bottom-sheet" => PowerSearchPresentation::BottomSheet,
                _ => PowerSearchPresentation::Adaptive,
            }),
                option { value: "adaptive", "Adaptive" }
                option { value: "popover", "Popover" }
                option { value: "bottom-sheet", "Bottom sheet" }
            }
            PowerSearchWithConfig { config: config(false, false), filters: filters(), presentation: presentation(),
                is_read_only: is_read_only(), is_disabled: is_disabled(), has_clear: has_clear(), is_label_hidden: is_label_hidden(),
                label: "Closure search", "data-testid": "closure-control",
                on_change: move |change: PowerSearchChange| {
                    let kind = match change.change_type {
                        PowerSearchChangeType::Add => "add",
                        PowerSearchChangeType::Edit => "edit",
                        PowerSearchChangeType::Remove => "remove",
                    };
                    changes.write().push(format!("{kind}:{}:{}", change.index, change.filters.len()));
                    filters.set(change.filters);
                },
            }
            ol { "data-testid": "closure-changes", for change in changes() { li { "{change}" } } }
            button { r#type: "button", onclick: move |_| autofocus.set(Some(false)), "Mount without autofocus" }
            button { r#type: "button", onclick: move |_| autofocus.set(Some(true)), "Mount with autofocus" }
            if let Some(has_auto_focus) = autofocus() {
                div { key: "{has_auto_focus}",
                    PowerSearchWithConfig { config: config(false, false), filters: Vec::new(), on_change: |_| {},
                        presentation: PowerSearchPresentation::Popover, has_auto_focus, label: "Autofocus probe",
                    }
                }
            }
        }
    }
}

fn choices(entries: &[(&str, &str)]) -> Vec<PowerSearchChoice> {
    entries
        .iter()
        .map(|&(value, label)| PowerSearchChoice {
            value: value.into(),
            label: label.into(),
        })
        .collect()
}

fn operator(key: &str, label: &str, kind: PowerSearchEditorKind) -> PowerSearchConfiguredOperator {
    PowerSearchConfiguredOperator {
        key: key.into(),
        label: PowerSearchOperatorLabel::Text(label.into()),
        kind,
    }
}

fn config(has_content_search: bool, is_full: bool) -> PowerSearchConfig {
    let status = choices(&[
        ("open", "Open"),
        ("in_progress", "In Progress"),
        ("closed", "Closed"),
    ]);
    let priority = choices(&[("p1", "High"), ("p2", "Medium"), ("p3", "Low")]);
    let mut fields = vec![
        PowerSearchConfiguredField {
            key: "title".into(),
            label: "Title".into(),
            default_operator: Some("contains".into()),
            operators: vec![
                operator("contains", "contains", PowerSearchEditorKind::String(None)),
                operator(
                    "not_contains",
                    "does not contain",
                    PowerSearchEditorKind::String(None),
                ),
            ],
        },
        PowerSearchConfiguredField {
            key: "status".into(),
            label: "Status".into(),
            default_operator: None,
            operators: if is_full {
                vec![
                    operator(
                        "is_any_of",
                        "is any of",
                        PowerSearchEditorKind::EnumList(status.clone()),
                    ),
                    operator(
                        "is_none_of",
                        "is none of",
                        PowerSearchEditorKind::EnumList(status),
                    ),
                ]
            } else {
                vec![operator("is", "is", PowerSearchEditorKind::Enum(status))]
            },
        },
        PowerSearchConfiguredField {
            key: "priority".into(),
            label: "Priority".into(),
            default_operator: None,
            operators: vec![operator("is", "is", PowerSearchEditorKind::Enum(priority))],
        },
    ];
    if is_full {
        fields.push(PowerSearchConfiguredField {
            key: "assignee".into(),
            label: "Assignee".into(),
            default_operator: None,
            operators: vec![operator(
                "is_any_of",
                "is any of",
                PowerSearchEditorKind::EntityList {
                    entities: [
                        ("1", "Alice Chen"),
                        ("2", "Bob Martinez"),
                        ("3", "Carol Johnson"),
                    ]
                    .into_iter()
                    .map(|(id, label)| PowerSearchEntity {
                        id: id.into(),
                        label: label.into(),
                        photo: None,
                    })
                    .collect(),
                    is_arbitrary_string_allowed: false,
                    render_item: None,
                },
            )],
        });
    }
    PowerSearchConfig {
        name: "IssueSearch".into(),
        fields,
        content_search_field_key: has_content_search.then(|| "title".into()),
    }
}

fn clause(field: &str, operator: &str, value: PowerSearchFilterValue) -> PowerSearchClause {
    PowerSearchClause {
        field: field.into(),
        operator: operator.into(),
        value,
        is_read_only: false,
    }
}

#[component]
fn PowerSearchShowcase() -> Element {
    let mut filters = use_signal(|| {
        vec![
            clause("status", "is", PowerSearchFilterValue::Enum("open".into())),
            clause(
                "title",
                "contains",
                PowerSearchFilterValue::String("dashboard".into()),
            ),
        ]
    });
    rsx! {
        h3 { "PowerSearch" }
        PowerSearchWithConfig { config: config(false, false),
            filters: filters(), on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Search by status, title...",
        }
    }
}

#[component]
fn KeepPopoverOnEveryDevice() -> Element {
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "Keep the popover on every device" }
        PowerSearchWithConfig { config: config(false, false), presentation: PowerSearchPresentation::Popover,
            filters: filters(), on_change: move |change: PowerSearchChange| filters.set(change.filters),
            "data-power-search-example": "fixed-popover",
        }
    }
}

#[component]
fn PowerSearchContentSearch() -> Element {
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "PowerSearch — Content Search" }
        PowerSearchWithConfig { config: config(true, false), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Type to search by title, or pick a field...",
        }
    }
}

#[component]
fn PowerSearchPresetFilters() -> Element {
    let mut filters = use_signal(|| {
        vec![
            clause("status", "is", PowerSearchFilterValue::Enum("open".into())),
            clause("priority", "is", PowerSearchFilterValue::Enum("p1".into())),
        ]
    });
    rsx! {
        h3 { "PowerSearch — Preset Filters" }
        PowerSearchWithConfig { config: config(false, false), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
        }
    }
}

#[component]
fn PowerSearchFullFeatured() -> Element {
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "PowerSearch — Full Featured" }
        PowerSearchWithConfig { config: config(false, true), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Search by status, title, priority or assignee...",
        }
    }
}

struct Book {
    id: &'static str,
    title: &'static str,
    author: &'static str,
    year: u16,
    genre: &'static str,
}

const BOOKS: [Book; 5] = [
    Book {
        id: "1",
        title: "Dune",
        author: "Frank Herbert",
        year: 1965,
        genre: "sci-fi",
    },
    Book {
        id: "2",
        title: "Pride and Prejudice",
        author: "Jane Austen",
        year: 1813,
        genre: "romance",
    },
    Book {
        id: "3",
        title: "1984",
        author: "George Orwell",
        year: 1949,
        genre: "sci-fi",
    },
    Book {
        id: "4",
        title: "The Hobbit",
        author: "J.R.R. Tolkien",
        year: 1937,
        genre: "fantasy",
    },
    Book {
        id: "5",
        title: "Sapiens",
        author: "Yuval Noah Harari",
        year: 2011,
        genre: "non-fiction",
    },
];
const GENRES: [(&str, &str); 5] = [
    ("sci-fi", "Science Fiction"),
    ("fantasy", "Fantasy"),
    ("non-fiction", "Non-Fiction"),
    ("romance", "Romance"),
    ("mystery", "Mystery"),
];

#[component]
fn PowerSearchSearchWithTable() -> Element {
    let mut filters = use_signal(Vec::new);
    let config = use_hook(|| {
        PowerSearchConfig::for_table(
            "Books",
            [
                PowerSearchConfiguredField::table_text("title", "Title"),
                PowerSearchConfiguredField::table_text("author", "Author"),
                PowerSearchConfiguredField::table_number("year", "Publication Year"),
                PowerSearchConfiguredField::table_enum("genre", "Genre", choices(&GENRES)),
            ],
        )
    });
    let visible = config.apply_filters(&filters.read(), &BOOKS, |book, key| {
        Some(match key {
            "title" => PowerSearchFilterValue::String(book.title.into()),
            "author" => PowerSearchFilterValue::String(book.author.into()),
            "year" => PowerSearchFilterValue::Float(f64::from(book.year)),
            "genre" => PowerSearchFilterValue::Enum(book.genre.into()),
            _ => return None,
        })
    });
    let count = visible.len();
    rsx! {
        div { id: "power-search-with-table", style: "max-inline-size:500px",
            h3 { "PowerSearch — Search with Table" }
            PowerSearchWithConfig { config, filters: filters(), on_change: move |change: PowerSearchChange| filters.set(change.filters),
                placeholder: "Filter books by title, author, year, genre...", result_count: PowerSearchResultCount::Count(count),
            }
            Table { label: "Books", has_hover: true,
                thead { tr { th { scope: "col", "Title" } th { scope: "col", "Author" } th { scope: "col", "Year" } th { scope: "col", "Genre" } } }
                tbody { for book in visible { tr { key: "{book.id}", td { "{book.title}" } td { "{book.author}" } td { "{book.year}" } td { {choice_label(&GENRES, book.genre)} } } } }
            }
        }
    }
}

struct Person {
    id: &'static str,
    name: &'static str,
    status: &'static str,
    start_seconds: i64,
    start_label: &'static str,
}

impl PowerSearchRow for Person {
    fn power_search_value(&self, key: &str) -> Option<PowerSearchRowValue<'_>> {
        Some(match key {
            "name" => PowerSearchRowValue::String(self.name),
            "status" => PowerSearchRowValue::Enum(self.status),
            "startDate" => PowerSearchRowValue::Date(self.start_seconds),
            _ => return None,
        })
    }
}

const PEOPLE: [Person; 5] = [
    Person {
        id: "1",
        name: "Alice Chen",
        status: "active",
        start_seconds: 1672531200,
        start_label: "Jan 1, 2023",
    },
    Person {
        id: "2",
        name: "Bob Dylan",
        status: "on-leave",
        start_seconds: 1680307200,
        start_label: "Apr 1, 2023",
    },
    Person {
        id: "3",
        name: "Charlie Kim",
        status: "active",
        start_seconds: 1688169600,
        start_label: "Jul 1, 2023",
    },
    Person {
        id: "4",
        name: "Dana Scully",
        status: "contractor",
        start_seconds: 1696118400,
        start_label: "Oct 1, 2023",
    },
    Person {
        id: "5",
        name: "Evan Wright",
        status: "active",
        start_seconds: 1704067200,
        start_label: "Jan 1, 2024",
    },
];
const DIRECTORY_STATUSES: [(&str, &str); 3] = [
    ("active", "Active"),
    ("on-leave", "On Leave"),
    ("contractor", "Contractor"),
];

#[component]
fn UsePowerSearchConfigHookUsage() -> Element {
    let mut filters = use_signal(Vec::new);
    let definitions = use_hook(|| {
        Rc::new([
            PowerSearchFieldDefinition {
                key: "name".into(),
                label: Some("Name".into()),
                field_type: PowerSearchFieldType::String,
            },
            PowerSearchFieldDefinition {
                key: "status".into(),
                label: Some("Status".into()),
                field_type: PowerSearchFieldType::Enum {
                    enum_values: choices(&DIRECTORY_STATUSES),
                },
            },
            PowerSearchFieldDefinition {
                key: "startDate".into(),
                label: Some("Start date".into()),
                field_type: PowerSearchFieldType::Date,
            },
        ])
    });
    let search = use_power_search_config(definitions.as_slice(), Some("PeopleDirectory"));
    let visible = search.apply_filters(&filters.read(), &PEOPLE);
    let config = (*search.config).clone();
    let count = visible.len();
    rsx! {
        div { id: "power-search-directory",
            h3 { "usePowerSearchConfig — Filtered Directory Table" }
            PowerSearchWithConfig { config, filters: filters(), on_change: move |change: PowerSearchChange| filters.set(change.filters),
                placeholder: "Filter directory by name, status, start date...", result_count: PowerSearchResultCount::Count(count),
            }
            Table { label: "People directory", has_hover: true,
                thead { tr { th { scope: "col", "Name" } th { scope: "col", "Status" } th { scope: "col", "Start Date" } } }
                tbody { for person in visible { tr { key: "{person.id}", td { "{person.name}" } td { {choice_label(&DIRECTORY_STATUSES, person.status)} } td { "{person.start_label}" } } } }
            }
        }
    }
}

fn choice_label<'a>(choices: &[(&str, &'a str)], value: &'a str) -> &'a str {
    choices
        .iter()
        .find_map(|(key, label)| (*key == value).then_some(*label))
        .unwrap_or(value)
}
