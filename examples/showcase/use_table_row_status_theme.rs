use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    IconFactory, IconRequest, InvalidIconName, Table, TableData, TableDataRow, TableHeader,
    TableHeaderCell, TableRow, TableRowStatus, TableRowStatusGetter, TableSemanticRowStatus, Theme,
    ThemeMode, ThemeName, UseTableRowStatusConfig, use_table_row_status,
};

fn glyph(name: &'static str, request: IconRequest) -> Element {
    rsx! { svg { "data-theme-glyph": name, "data-request-size": request.size.as_str(), "data-request-variant": request.variant,
        view_box: "0 0 24 24", width: "1em", height: "1em", "aria-hidden": "true",
        path { d: "M4 12h16M12 4v16", stroke: "currentColor" }
    } }
}
fn outer_success(request: IconRequest) -> Element {
    glyph("outer-success", request)
}
fn outer_warning(request: IconRequest) -> Element {
    glyph("outer-warning", request)
}
fn outer_error(request: IconRequest) -> Element {
    glyph("outer-error", request)
}
fn inner_success(request: IconRequest) -> Element {
    glyph("inner-success", request)
}
fn inner_warning(request: IconRequest) -> Element {
    glyph("inner-warning", request)
}
fn inner_error(request: IconRequest) -> Element {
    glyph("inner-error", request)
}

#[component]
pub(super) fn ThemedRowStatusExamples() -> Element {
    let mut is_replaced = use_signal(|| false);
    let themes = use_hook(|| {
        let outer = ThemeName::CORE.with_icon_factories([
            ("success".into(), outer_success as IconFactory),
            ("warning".into(), outer_warning as IconFactory),
            ("error".into(), outer_error as IconFactory),
        ])?;
        let inner = ThemeName::CORE.with_icon_factories([
            ("success".into(), inner_success as IconFactory),
            ("warning".into(), inner_warning as IconFactory),
            ("error".into(), inner_error as IconFactory),
        ])?;
        Ok::<_, InvalidIconName>((outer, inner))
    });
    let (outer, inner) = match themes {
        Ok(themes) => themes,
        Err(err) => {
            return rsx! { p { role: "alert", "Theme factories could not be configured: {err}" } };
        }
    };
    rsx! {
        section { id: "row-status-themed-examples",
            button { id: "row-status-theme-replace", onclick: move |_| is_replaced.toggle(), "Replace nearest same-name theme" }
            Theme { theme: outer.clone(), mode: ThemeMode::Light,
                ThemedTable { id: "row-status-theme-outer" }
                Theme { theme: if is_replaced() { outer } else { inner }, mode: ThemeMode::Light,
                    ThemedTable { id: "row-status-theme-inner" }
                }
                ThemedTable { id: "row-status-theme-after" }
            }
        }
    }
}

#[component]
fn ThemedTable(id: &'static str) -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter {
        Rc::new(|row| {
            let status = match row.id.as_str() {
                "success" => TableSemanticRowStatus::Success,
                "warning" => TableSemanticRowStatus::Warning,
                "error" => TableSemanticRowStatus::Error,
                _ => return None,
            };
            Some(TableRowStatus::Semantic {
                status,
                label: format!("Themed {}", row.id),
            })
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        header: Some(rsx! { TableHeader { TableRow { TableHeaderCell { "Outcome" } } } }),
        rows: ["success", "warning", "error"]
            .into_iter()
            .map(|id| TableDataRow {
                id: id.into(),
                cells: vec![rsx! { "{id}" }],
            })
            .collect(),
        ..TableData::default()
    };
    rsx! { Table { id, label: id, data, row_status } }
}
