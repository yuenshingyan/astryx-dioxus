use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell,
    TablePaginationAlign, TablePaginationPosition, TablePaginationTotal, TablePaginationVariant,
    TablePlugins, TableRow, TableSelectionIdKey, TableSelectionUpdate, UseTablePaginationConfig,
    UseTableSelectionStateConfig, use_table_pagination, use_table_selection_state,
};

#[path = "use_table_pagination_cases.rs"]
mod cases;
use cases::{LivePagination, RetainedRowsExample};

const USER_COUNT: u32 = 50;
const VARIANTS: [TablePaginationVariant; 5] = [
    TablePaginationVariant::Pages,
    TablePaginationVariant::Count,
    TablePaginationVariant::Compact,
    TablePaginationVariant::Dots,
    TablePaginationVariant::None,
];
const POSITIONS: [TablePaginationPosition; 4] = [
    TablePaginationPosition::Below,
    TablePaginationPosition::Above,
    TablePaginationPosition::Both,
    TablePaginationPosition::None,
];
const ALIGNS: [TablePaginationAlign; 3] = [
    TablePaginationAlign::Center,
    TablePaginationAlign::Start,
    TablePaginationAlign::End,
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum DemoKind {
    #[default]
    Client,
    Server,
    SizeSelector,
    Cursor,
    Selection,
}

#[component]
pub fn TablePaginationExamples(#[props(default)] has_diagnostics: bool) -> Element {
    rsx! {
        section { id: "use-table-pagination-examples",
            h3 { "useTablePagination" }
            div { style: "max-inline-size:600px",
                section { id: "table-pagination-default", h4 { "Default" } PaginationDemo { table_label: "Users" } }
                section { id: "table-pagination-server", h4 { "Server Side" }
                    p { "The caller supplies an already paged response. This example uses local fixture data." }
                    PaginationDemo { table_label: "Server-side users", label: "Server-side pages", kind: DemoKind::Server }
                }
                section { id: "table-pagination-page-size", h4 { "Page Size Selector" }
                    PaginationDemo { table_label: "Users with page sizes", label: "Sized user pages", kind: DemoKind::SizeSelector }
                }
                section { id: "table-pagination-cursor", h4 { "Cursor Based" }
                    p { "The table receives only the availability of the next page, not the total." }
                    PaginationDemo { table_label: "Cursor users", label: "Cursor user pages", kind: DemoKind::Cursor }
                }
                section { id: "table-pagination-above", h4 { "Position Above" }
                    PaginationDemo { table_label: "Users with controls above", label: "Above user pages", position: TablePaginationPosition::Above }
                }
                section { id: "table-pagination-both", h4 { "Position Both" }
                    PaginationDemo { table_label: "Users with both controls", label: "Both user pages", position: TablePaginationPosition::Both }
                }
                section { id: "table-pagination-selection", h4 { "With Selection" }
                    PaginationDemo { table_label: "Selectable users", label: "Selectable user pages", kind: DemoKind::Selection }
                }
            }
            PaginationPlayground {}
            OptionsMatrix {}
            RetainedRowsExample { id: "table-pagination-retained-default" }
            RetainedRowsExample { id: "table-pagination-retained-both", position: TablePaginationPosition::Both }
            RetainedRowsExample { id: "table-pagination-retained-custom", position: TablePaginationPosition::Both, label: "Inventory pages", has_size_options: true }
            if has_diagnostics { LivePagination {} }
        }
    }
}

#[component]
fn PaginationDemo(
    table_label: String,
    #[props(default)] label: Option<String>,
    #[props(default)] kind: DemoKind,
    #[props(default)] variant: TablePaginationVariant,
    #[props(default)] position: TablePaginationPosition,
    #[props(default)] align: TablePaginationAlign,
) -> Element {
    let mut page = use_signal(|| 1u32);
    let mut page_size = use_signal(|| 10u32);
    let mut selected = use_signal(HashSet::<String>::new);
    let mut config =
        UseTablePaginationConfig::new(page(), use_callback(move |next| page.set(next)));
    let change_size = use_callback(move |size| page_size.set(size));
    config.label = label;
    config.variant = variant;
    config.position = position;
    config.align = align;
    config.total = match kind {
        DemoKind::Server => TablePaginationTotal::Pages(USER_COUNT.div_ceil(10)),
        DemoKind::Cursor => TablePaginationTotal::Unknown {
            has_more: page().saturating_mul(10) < USER_COUNT,
        },
        _ => TablePaginationTotal::Items(USER_COUNT),
    };
    if kind == DemoKind::SizeSelector {
        config.page_size = f64::from(page_size());
        config.page_size_options = vec![5, 10, 25, 50];
        config.on_page_size_change = Some(change_size);
    }
    let visible = visible_users(page(), config.page_size as u32);
    let pagination = use_table_pagination(config);
    let first_plugin = use_hook(|| pagination);
    let set_selected_keys = use_callback(move |update: TableSelectionUpdate| {
        update(&mut selected.write());
    });
    let selection = (kind == DemoKind::Selection)
        .then(|| {
            use_table_selection_state(UseTableSelectionStateConfig {
                data: &visible,
                id_key: TableSelectionIdKey::function(u32::to_string),
                selected_keys: selected(),
                set_selected_keys,
                get_is_item_selectable: None,
                get_is_item_enabled: None,
            })
            .ok()
        })
        .flatten();
    let (selection, selected_count) = selection.map_or((None, None), |selection| {
        (
            Some(Rc::new(selection.selection_config)),
            Some(selection.selection_state.selected_count()),
        )
    });
    let has_selection = selection.is_some();
    let rows = visible
        .iter()
        .map(|&user| {
            let roles = ["Engineer", "Designer", "Manager", "Admin", "Analyst"];
            let role = roles[(user as usize - 1) % roles.len()];
            let mut cells = Vec::new();
            if let Some(selection) = &selection {
                let is_selected = selection.get_is_item_selected(&user);
                let selection = Rc::clone(selection);
                cells.push(rsx! {
                    input { r#type: "checkbox", "aria-label": "Select User {user}", checked: is_selected,
                        onchange: move |event| selection.on_select_item(&user, event.checked()),
                    }
                });
            }
            cells.extend([rsx! { "User {user}" }, rsx! { "user{user}@example.com" }, rsx! { "{role}" }]);
            TableDataRow { id: user.to_string(), cells }
        })
        .collect();
    let data = TableData {
        header: Some(rsx! {
            TableHeader {
                TableRow {
                    if has_selection { TableHeaderCell { scope: TableCellScope::Column, "Selection" } }
                    for heading in ["Name", "Email", "Role"] {
                        TableHeaderCell { key: "{heading}", scope: TableCellScope::Column, "{heading}" }
                    }
                }
            }
        }),
        rows,
        ..TableData::default()
    };
    rsx! {
        if let Some(count) = selected_count {
            p { "Selected: {count}" }
        }
        Table { label: table_label, data, plugins: TablePlugins { pagination: Some(pagination), ..TablePlugins::default() } }
        output { "data-pagination-state": "", "data-plugin-stable": (first_plugin == pagination).to_string(), "{page()}:{page_size()}" }
    }
}

fn visible_users(page: u32, size: u32) -> Vec<u32> {
    let start = page.saturating_sub(1).saturating_mul(size);
    (start.saturating_add(1)..=start.saturating_add(size).min(USER_COUNT)).collect()
}

#[component]
fn PaginationPlayground() -> Element {
    let variant = use_signal(|| 0usize);
    let position = use_signal(|| 0usize);
    let align = use_signal(|| 0usize);
    rsx! {
        section { id: "table-pagination-playground", style: "max-inline-size:700px",
            h4 { "Playground" }
            PlaygroundChoice { label: "Variant", value: variant, choices: VARIANTS.map(|item| format!("{item:?}")).to_vec() }
            PlaygroundChoice { label: "Position", value: position, choices: POSITIONS.map(|item| format!("{item:?}")).to_vec() }
            PlaygroundChoice { label: "Alignment", value: align, choices: ALIGNS.map(|item| format!("{item:?}")).to_vec() }
            PaginationDemo { table_label: "Playground users", label: "Playground user pages", variant: VARIANTS[variant()], position: POSITIONS[position()], align: ALIGNS[align()] }
        }
    }
}

#[component]
fn PlaygroundChoice(label: String, value: Signal<usize>, choices: Vec<String>) -> Element {
    let mut value = value;
    let count = choices.len();
    rsx! {
        label {
            "{label} "
            select { value: value().to_string(), onchange: move |event| {
                if let Ok(index) = event.value().parse::<usize>() && index < count { value.set(index); }
            },
                for (index, choice) in choices.into_iter().enumerate() {
                    option { key: "{index}", value: index.to_string(), "{choice}" }
                }
            }
        }
    }
}

#[component]
fn OptionsMatrix() -> Element {
    let choices = VARIANTS[..4].iter().copied().flat_map(|variant| {
        POSITIONS[..3].iter().copied().flat_map(move |position| {
            ALIGNS
                .into_iter()
                .map(move |align| (variant, position, align))
        })
    });
    rsx! {
        details { id: "table-pagination-options-matrix", style: "max-inline-size:700px",
            summary { "Options Matrix" }
            for (variant, position, align) in choices {
                section { key: "{variant:?}-{position:?}-{align:?}",
                    h5 { "{variant:?} · {position:?} · {align:?}" }
                    PaginationDemo { table_label: format!("Users ({variant:?}, {position:?}, {align:?})"),
                        label: format!("Table pagination ({variant:?}, {position:?}, {align:?})"), variant, position, align }
                }
            }
        }
    }
}
