//! Compiled sticky-column recipe and caller-owned configuration/lifetime probes.
use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    STYLES, Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    Theme, ThemeMode, ThemeName, UseTableStickyColumnsConfig, use_table_sticky_columns,
};

#[path = "showcase/use_table_sticky_columns.rs"]
mod showcase;
use showcase::StickyColumnsHookUsage;

const COLUMNS: [(&str, u16); 5] = [("a", 80), ("b", 100), ("c", 120), ("d", 140), ("e", 160)];

#[component]
fn StickyProbe() -> Element {
    let mut start = use_signal(String::new);
    let mut end = use_signal(String::new);
    let mut is_mounted = use_signal(|| true);
    let mut is_reversed = use_signal(|| false);
    let mut is_wide = use_signal(|| false);
    let mut is_neutral = use_signal(|| false);
    let mut is_dark = use_signal(|| false);
    let renders = use_hook(|| Rc::new(Cell::new(0_usize)));
    renders.set(renders.get() + 1);
    let config = use_table_sticky_columns(UseTableStickyColumnsConfig {
        start_keys: start()
            .split('|')
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .collect(),
        end_keys: end()
            .split('|')
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
            .collect(),
    });
    let mut columns = COLUMNS.to_vec();
    if is_reversed() {
        columns.reverse();
    }
    let data = TableData {
        header: Some(rsx! {
            TableHeader { TableRow {
                for (key, width) in columns.iter().copied() {
                    TableHeaderCell { key: "{key}", scope: TableCellScope::Column, "data-column-key": key,
                        style: format!("width:{}px;max-width:none", if key == "b" && is_wide() { 180 } else { width }), "{key}"
                    }
                }
            } }
        }),
        rows: (0..3)
            .map(|row| TableDataRow {
                id: row.to_string(),
                cells: columns
                    .iter()
                    .map(|(key, _)| rsx! { "{key}-{row}" })
                    .collect(),
            })
            .collect(),
        ..TableData::default()
    };
    rsx! {
        section { id: "sticky-probe", "data-renders": renders.get(),
            h2 { "Sticky column boundary probes" }
            p { "Enter pipe-separated column keys. Configuration, theme, data and mounting belong to this caller." }
            input { id: "sticky-start", aria_label: "Start keys", value: start(), oninput: move |event| start.set(event.value()) }
            input { id: "sticky-end", aria_label: "End keys", value: end(), oninput: move |event| end.set(event.value()) }
            button { id: "sticky-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Toggle table mount" }
            button { id: "sticky-reverse", r#type: "button", onclick: move |_| is_reversed.toggle(), "Reverse columns" }
            button { id: "sticky-width", r#type: "button", onclick: move |_| is_wide.toggle(), "Resize column b" }
            button { id: "sticky-theme", r#type: "button", onclick: move |_| is_neutral.toggle(), "Toggle Core and Neutral" }
            button { id: "sticky-mode", r#type: "button", onclick: move |_| is_dark.toggle(), "Toggle light and dark" }
            Theme { theme: if is_neutral() { ThemeName::NEUTRAL } else { ThemeName::CORE }, mode: if is_dark() { ThemeMode::Dark } else { ThemeMode::Light },
                div { id: "sticky-probe-host", style: "width:360px;max-width:100%",
                    if is_mounted() {
                        Table { id: "sticky-probe-table", label: "Sticky boundary table", style: "table-layout:fixed;min-width:600px", data, sticky_columns: config }
                    }
                }
            }
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! { style { "{STYLES}" } main { style: "padding:24px", StickyProbe {} StickyColumnsHookUsage {} } }
}
