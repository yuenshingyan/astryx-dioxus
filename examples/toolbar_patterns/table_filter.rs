use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, CheckboxIndicatorState, CheckboxList, CheckboxListItem, ElementSize,
    EmptyState, Heading, HeadingLevel, Link, ListDensity, OverflowItem, OverflowList, Popover,
    PopoverTriggerRenderProps, Section, SectionDivider, SectionVariant, Selector, SelectorChoice,
    SpacingStep, Table, TableBody, TableCell, TableCellScope, TableDensity, TableHeader,
    TableHeaderCell, TableRow, TableTextOverflow, TextInput, TextType, Toolbar,
};

use super::glyph;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    Job,
    Customer,
    Status,
    Priority,
}

impl Column {
    const ALL: [Self; 4] = [Self::Job, Self::Customer, Self::Status, Self::Priority];
    const FILTERS: [Self; 3] = [Self::Status, Self::Priority, Self::Customer];

    fn label(self) -> &'static str {
        match self {
            Self::Job => "Job",
            Self::Customer => "Customer",
            Self::Status => "Status",
            Self::Priority => "Priority",
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Job => &[],
            Self::Customer => &[
                "Northgate Dental",
                "Riverside Club",
                "Summit Medical",
                "Harborview Hotel",
            ],
            Self::Status => &[
                "Scheduled",
                "In progress",
                "On hold",
                "Overdue",
                "Completed",
            ],
            Self::Priority => &["High", "Normal", "Low"],
        }
    }
}

type Job = (&'static str, [&'static str; Column::ALL.len()]);

const JOBS: [Job; 5] = [
    (
        "SJ-2136",
        [
            "VAV zones not cooling",
            "Northgate Dental",
            "In progress",
            "High",
        ],
    ),
    (
        "SJ-2135",
        ["Exhaust fan noise", "Riverside Club", "On hold", "Normal"],
    ),
    (
        "SJ-2134",
        [
            "Humidifier board fault",
            "Summit Medical",
            "Overdue",
            "High",
        ],
    ),
    (
        "SJ-2133",
        [
            "Economizer stuck shut",
            "Northgate Dental",
            "Scheduled",
            "Normal",
        ],
    ),
    (
        "SJ-2101",
        [
            "Contactor replacement",
            "Harborview Hotel",
            "Completed",
            "Low",
        ],
    ),
];

const ANY: &str = "any";

// Give OverflowList a width independent of its visible clauses so it can
// unfold when space returns. Reserve the readout's intrinsic width first.
const DEMO_CSS: &str = "
  .toolbar-filter-demo .astryx-toolbar__start { min-inline-size: 0; }
  .toolbar-filter-demo__row {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--spacing-2);
    min-inline-size: 0;
  }
  .toolbar-filter-demo__search { flex: 0 0 min(120px, 100%); min-inline-size: 0; }
  .toolbar-filter-demo__filters {
    display: flex;
    flex: 1 1 174px;
    align-items: center;
    gap: var(--spacing-2);
    min-inline-size: 0;
  }
  .toolbar-filter-demo__filters .astryx-overflow-list {
    flex: 1 1 0;
    min-inline-size: var(--size-element-sm);
  }
  .toolbar-filter-demo__readout {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--spacing-2);
    color: var(--color-text-secondary);
    font-size: var(--text-supporting-size);
    white-space: nowrap;
  }
  .toolbar-filter-demo__clause select {
    field-sizing: content;
    padding-inline: var(--spacing-1);
    font-size: var(--text-supporting-size);
  }
  .toolbar-filter-demo__clause[data-set] select {
    background: linear-gradient(var(--color-overlay-pressed), var(--color-overlay-pressed)),
      var(--color-background-surface);
  }
  .toolbar-filter-demo__clause select:focus-visible { outline-offset: -2px; }
  .toolbar-filter-demo__fold {
    min-inline-size: var(--size-element-sm);
    padding-inline: var(--spacing-1);
    border: var(--border-width) solid var(--color-border-emphasized);
    background: var(--color-background-surface);
  }
  .toolbar-filter-demo__end { margin-inline-start: auto; }
  .toolbar-filter-demo__options { position-area: block-end span-inline-start; }
  .toolbar-filter-demo__panel { display: grid; gap: var(--spacing-2); }
";

#[component]
pub(super) fn TableFilter() -> Element {
    let mut search = use_signal(String::new);
    let mut clauses = use_signal(|| [const { None::<String> }; Column::ALL.len()]);
    let mut shown = use_signal(|| [true; Column::ALL.len()]);
    let query = search.read().trim().to_lowercase();
    let has_filters = !search.read().is_empty() || clauses.read().iter().any(Option::is_some);
    let results = JOBS
        .iter()
        .filter(|(_, cells)| {
            (query.is_empty()
                || format!("{} {}", cells[0], cells[1])
                    .to_lowercase()
                    .contains(&query))
                && Column::FILTERS.iter().all(|&column| {
                    clauses.read()[column as usize]
                        .as_deref()
                        .is_none_or(|value| cells[column as usize] == value)
                })
        })
        .collect::<Vec<_>>();
    let count = results.len();
    let total = JOBS.len();
    let clear = use_callback(move |_: MouseEvent| {
        search.set(String::new());
        clauses.set(Default::default());
    });
    let controls = Column::FILTERS
        .into_iter()
        .map(|column| {
            let label = column.label();
            let value = clauses.read()[column as usize].clone();
            rsx! {
                FilterClause { key: "{label}", column, value,
                    on_change: move |value: String| {
                        clauses.write()[column as usize] = (value != ANY).then_some(value);
                    },
                }
            }
        })
        .collect::<Vec<_>>();
    let columns = Column::ALL
        .into_iter()
        .filter(|&column| shown.read()[column as usize])
        .collect::<Vec<_>>();
    rsx! {
        document::Style { "{DEMO_CSS}" }
        Section { class: "toolbar-filter-demo", variant: SectionVariant::TRANSPARENT, padding: SpacingStep::Two,
            Toolbar { label: "Job filters", size: ElementSize::Small, dividers: vec![SectionDivider::Bottom],
                start_content: rsx! {
                    div { class: "toolbar-filter-demo__row",
                        div { class: "toolbar-filter-demo__search",
                            TextInput { label: "Search jobs", is_label_hidden: true, placeholder: "Search",
                                value: search(), on_change: move |value| search.set(value), has_clear: true,
                                start_icon: glyph("M20 20l-4-4M17 11a6 6 0 1 1-12 0 6 6 0 0 1 12 0z"),
                            }
                        }
                        div { class: "toolbar-filter-demo__filters",
                            OverflowList { items: controls, overflow_renderer: |items: Vec<OverflowItem>| rsx! {
                                FoldedFilters { items }
                            } }
                            div { class: "toolbar-filter-demo__readout",
                                span { role: "status", "{count} of {total}" }
                                if has_filters {
                                    span { "aria-hidden": "true", "•" }
                                    Link { onclick: clear, text_type: TextType::SUPPORTING, "Clear all" }
                                }
                            }
                        }
                        div { class: "toolbar-filter-demo__end",
                            Popover { label: "View options", class: "toolbar-filter-demo__options", width: Some(320.into()),
                                trigger: |props: PopoverTriggerRenderProps| rsx! {
                                    Button { id: props.anchor_id, label: "View options", onclick: props.onclick,
                                        "aria-haspopup": "dialog", "aria-controls": props.controls,
                                        "aria-expanded": props.is_expanded.to_string(),
                                        is_icon_only: true, variant: ButtonVariant::Ghost,
                                        icon: glyph("M3 4h18v16H3zM9 4v16m6-16v8m0 3v5m-2-5h4"),
                                    }
                                },
                                content: rsx! {
                                    div { class: "toolbar-filter-demo__panel",
                                        Heading { level: HeadingLevel::Three, "Columns" }
                                        CheckboxList { label: "Displayed columns", is_label_hidden: true, density: ListDensity::Compact,
                                            for column in Column::ALL {
                                                CheckboxListItem { key: "{column.label()}", label: column.label(),
                                                    is_checked: if shown.read()[column as usize] { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                                                    on_check: move |checked| shown.write()[column as usize] = checked,
                                                }
                                            }
                                        }
                                    }
                                },
                            }
                        }
                    }
                },
            }
            if results.is_empty() {
                EmptyState { title: "No jobs match these filters", is_compact: true,
                    actions: rsx! { Button { label: "Clear all", size: ElementSize::Small, onclick: clear } },
                }
            } else {
                Table { label: "Jobs", density: TableDensity::Compact, text_overflow: TableTextOverflow::Truncate,
                    TableHeader { TableRow {
                        for column in columns.iter().copied() {
                            TableHeaderCell { key: "{column.label()}", scope: TableCellScope::Column, {column.label()} }
                        }
                    } }
                    TableBody {
                        for (id, cells) in results {
                            TableRow { key: "{id}",
                                for column in columns.iter().copied() {
                                    TableCell { key: "{column.label()}", {cells[column as usize]} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FilterClause(column: Column, value: Option<String>, on_change: EventHandler<String>) -> Element {
    let label = column.label();
    // The native Selector has no clear button. Its first enabled choice
    // restores the unset clause in both the row and the folded panel.
    let options = std::iter::once(SelectorChoice {
        value: ANY.to_owned(),
        label: label.to_owned(),
        is_disabled: false,
    })
    .chain(column.choices().iter().map(|&choice| SelectorChoice {
        value: choice.to_owned(),
        label: format!("{label} is {choice}"),
        is_disabled: false,
    }))
    .collect();
    let is_set = value.is_some();
    let selected_value = value.unwrap_or_else(|| ANY.to_owned());
    rsx! {
        div { class: "toolbar-filter-demo__clause", "data-set": is_set.then_some("true"),
            Selector { label: format!("{label} filter"), is_label_hidden: true, options, on_change,
                value: Some(selected_value),
            }
        }
    }
}

#[component]
fn FoldedFilters(items: Vec<OverflowItem>) -> Element {
    let count = items.len();
    let label = format!("{count} more filters");
    rsx! {
        Popover { label: label.clone(), width: Some(240.into()),
            trigger: move |props: PopoverTriggerRenderProps| rsx! {
                Button { id: props.anchor_id, label: "+{count}", tooltip: label.clone(),
                    class: "toolbar-filter-demo__fold", variant: ButtonVariant::Ghost,
                    onclick: props.onclick, "aria-label": "+{count} ({label})", "aria-haspopup": "dialog",
                    "aria-controls": props.controls, "aria-expanded": props.is_expanded.to_string(),
                }
            },
            content: rsx! {
                div { class: "toolbar-filter-demo__panel",
                    for item in items {
                        div { key: "{item.index}", {item.child} }
                    }
                }
            },
        }
    }
}
