use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Icon, IconSize, InternationalizationProvider, MessagesByLocale, Table, TableData, TableDataRow,
    TableHeader, TableHeaderCell, TableRow, TableRowStatus, TableRowStatusColor,
    TableRowStatusGetter, TableRowStatusPlugin, TableSemanticRowStatus, UseTableGroupedRowsConfig,
    UseTableRowIndexConfig, UseTableRowStatusConfig, use_table_grouped_rows, use_table_row_index,
    use_table_row_status,
};

fn row(id: &str) -> TableDataRow {
    TableDataRow {
        id: id.to_owned(),
        cells: vec![rsx! { "{id}" }],
    }
}

fn header() -> Element {
    rsx! { TableHeader { TableRow { TableHeaderCell { "Job" } } } }
}

fn cells_for<'a>(html: &'a str, label: &str) -> &'a str {
    html.split("<tr")
        .find(|row| row.contains(&format!(">{label}</td>")))
        .expect("row with job name")
}

fn leading_cell<'a>(html: &'a str, label: &str) -> &'a str {
    cells_for(html, label)
        .split_once("</td>")
        .expect("leading status cell")
        .0
}

#[component]
fn Outcomes(is_localized: bool) -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter {
        Rc::new(|row| {
            let status = match row.id.as_str() {
                "build" => TableSemanticRowStatus::Error,
                "deploy" => TableSemanticRowStatus::Warning,
                "test" => TableSemanticRowStatus::Success,
                "blank" => {
                    return Some(TableRowStatus::Semantic {
                        status: TableSemanticRowStatus::Success,
                        label: "  ".to_owned(),
                    });
                }
                _ => return None,
            };
            Some(TableRowStatus::Semantic {
                status,
                label: format!("{} outcome", row.id),
            })
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let row_index = use_table_row_index(UseTableRowIndexConfig::default());
    let data = TableData {
        header: Some(header()),
        rows: ["build", "deploy", "test", "queued", "blank"]
            .into_iter()
            .map(row)
            .collect(),
        body_modifier: None,
    };
    let table = rsx! { Table { data, row_status, row_index } };
    if !is_localized {
        return table;
    }
    let messages = MessagesByLocale::from([(
        "fr".to_owned(),
        [(
            "@astryx.table.rowStatus.columnHeader".to_owned(),
            "Statut de la ligne".to_owned(),
        )]
        .into(),
    )]);
    rsx! { InternationalizationProvider { locale: "fr-CA", messages, {table} } }
}

#[test]
fn names_the_header_and_image_and_preserves_the_empty_column_cells() {
    let html = render_element(rsx! { Outcomes { is_localized: false } });
    let header = html.split_once("</th>").expect("leading column header").0;
    assert!(
        header.contains("data-column-key=\"__rowStatus\""),
        "{header}"
    );
    assert!(header.contains("scope=\"col\""), "{header}");
    assert!(
        header.contains("position:absolute;width:1px;height:1px"),
        "{header}"
    );
    assert!(header.contains(">Row status</span>"), "{header}");
    for (job, tone) in [
        ("build", "error"),
        ("deploy", "warning"),
        ("test", "success"),
    ] {
        let row = cells_for(&html, job);
        let marker = leading_cell(&html, job);
        assert_eq!(marker.matches("role=\"img\"").count(), 1, "{marker}");
        assert!(
            marker.contains(&format!("aria-label=\"{job} outcome\"")),
            "{marker}"
        );
        assert!(
            marker.contains(&format!("color:var(--color-icon-{tone})")),
            "{marker}"
        );
        assert!(
            marker.contains("<svg") && marker.contains("aria-hidden=\"true\""),
            "{marker}"
        );
        assert!(
            marker.contains("role=\"tooltip\"")
                && marker.contains(&format!(">{job} outcome</span>")),
            "{marker}"
        );
        assert!(
            row.split("</td>")
                .nth(1)
                .unwrap()
                .contains("astryx-table-row-index")
        );
    }
    for job in ["queued", "blank"] {
        let marker = leading_cell(&html, job);
        assert!(
            marker.contains("<td class=\"astryx-table-cell astryx-table-row-status\""),
            "{marker}"
        );
        assert!(
            !marker.contains("<span") && !marker.contains("<svg"),
            "{marker}"
        );
    }
    let localized = render_element(rsx! { Outcomes { is_localized: true } });
    assert!(localized.contains(">Statut de la ligne</span>"));
    assert!(!localized.contains(">Row status</span>"));
}

const ICON_NAMES: [&str; 29] = [
    "close",
    "chevronDown",
    "chevronLeft",
    "chevronRight",
    "chevronsLeft",
    "chevronsRight",
    "check",
    "success",
    "error",
    "warning",
    "info",
    "calendar",
    "clock",
    "externalLink",
    "menu",
    "moreHorizontal",
    "search",
    "upload",
    "arrowUp",
    "arrowDown",
    "arrowsUpDown",
    "funnel",
    "eyeSlash",
    "viewColumns",
    "copy",
    "checkDouble",
    "wrench",
    "stop",
    "microphone",
];

#[component]
fn CustomMarkers() -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter {
        Rc::new(|row| {
            let (color, icon) = match row.id.as_str() {
                "yellow-clock" => (TableRowStatusColor::Yellow, Some("clock")),
                "orange-clock" => (TableRowStatusColor::Orange, Some("clock")),
                "success-dot" => (TableRowStatusColor::Success, None),
                "warning-dot" => (TableRowStatusColor::Warning, None),
                "error-dot" => (TableRowStatusColor::Error, None),
                "raw-dot" => (
                    TableRowStatusColor::Css("var(--project-status-paint)".to_owned()),
                    None,
                ),
                icon => (
                    TableRowStatusColor::Css("rgb(1, 2, 3)".to_owned()),
                    Some(icon),
                ),
            };
            Some(TableRowStatus::Custom {
                color,
                icon: icon.map(str::to_owned),
                label: row.id.clone(),
            })
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        rows: ICON_NAMES
            .into_iter()
            .chain([
                "yellow-clock",
                "orange-clock",
                "success-dot",
                "warning-dot",
                "error-dot",
                "raw-dot",
            ])
            .map(row)
            .collect(),
        ..TableData::default()
    };
    rsx! { Table { data, row_status } }
}

#[test]
fn uses_all_shared_icon_names_and_resolves_custom_colors_as_paint_only() {
    let html = render_element(rsx! { CustomMarkers {} });
    for icon in ICON_NAMES {
        let cell = leading_cell(&html, icon);
        assert!(
            cell.contains("<svg") && cell.contains("color:inherit"),
            "{cell}"
        );
        assert!(cell.contains("color:rgb(1, 2, 3)"), "{cell}");
        let shared = render_element(rsx! { Icon { icon, size: IconSize::ExtraSmall } });
        let svg = |html: &str| {
            let start = html.find("<svg").expect("shared glyph");
            let end = start + html[start..].find("</svg>").expect("glyph end") + 6;
            html[start..end].to_owned()
        };
        assert_eq!(svg(cell), svg(&shared), "caller-selected glyph: {icon}");
        assert!(cell.contains(&format!("aria-label=\"{icon}\"")), "{cell}");
        assert!(cell.contains("role=\"tooltip\""), "{cell}");
    }
    for job in ["yellow-clock", "orange-clock"] {
        let cell = leading_cell(&html, job);
        assert!(
            cell.contains("<circle") && cell.contains("--color-icon-warning"),
            "{cell}"
        );
    }
    for (job, paint) in [
        ("success-dot", "--color-icon-green"),
        ("warning-dot", "--color-icon-orange"),
        ("error-dot", "--color-icon-red"),
        ("raw-dot", "--project-status-paint"),
    ] {
        let cell = leading_cell(&html, job);
        assert!(
            !cell.contains("<svg") && cell.contains("astryx-table-row-status__dot"),
            "{cell}"
        );
        assert!(cell.contains(paint), "{cell}");
        assert!(cell.contains("role=\"img\""), "{cell}");
        assert!(cell.contains(&format!("aria-label=\"{job}\"")), "{cell}");
        assert!(cell.contains("role=\"tooltip\""), "{cell}");
    }
}

#[component]
fn GroupedJobs() -> Element {
    let grouped = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: &["job"],
        columns: &[&|name| rsx! { "{name}" }],
        group_by: &|_| "Queue".to_owned(),
        collapsed_groups: &HashSet::new(),
        on_toggle_group: use_callback(|_: String| {}),
        render_group_header: None,
        get_row_key: None,
        group_order: &[],
    });
    let get_status = use_hook(|| -> TableRowStatusGetter { Rc::new(|_| None) });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    rsx! { Table { data: grouped.data, grouped: grouped.plugin, row_status } }
}

#[test]
fn group_headers_span_the_added_column() {
    let html = render_element(rsx! { GroupedJobs {} });
    let group_cell = html
        .split("<td ")
        .skip(1)
        .filter_map(|cell| cell.split_once('>').map(|(attributes, _)| attributes))
        .find(|attributes| attributes.contains("class=\"astryx-table-grouped-row__cell\""))
        .expect("group header cell");
    assert!(
        group_cell
            .split_ascii_whitespace()
            .any(|attribute| matches!(attribute, "colspan=2" | "colspan=\"2\"")),
        "{group_cell}"
    );
    assert!(leading_cell(&html, "job").contains("astryx-table-row-status"));
}

struct IdentityProbe {
    get_status: RefCell<TableRowStatusGetter>,
    plugin: RefCell<Option<TableRowStatusPlugin>>,
}

fn identity_probe(probe: Rc<IdentityProbe>) -> Element {
    let plugin = use_table_row_status(UseTableRowStatusConfig {
        get_status: Rc::clone(&probe.get_status.borrow()),
    });
    probe.plugin.replace(Some(plugin));
    rsx! {}
}

#[test]
fn callback_allocation_is_the_plugins_stable_identity() {
    let probe = Rc::new(IdentityProbe {
        get_status: RefCell::new(Rc::new(|_| None)),
        plugin: RefCell::new(None),
    });
    let mut dom = VirtualDom::new_with_props(identity_probe, Rc::clone(&probe));
    dom.rebuild_in_place();
    let first = probe.plugin.borrow().clone();
    assert!(first.is_some());

    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(*probe.plugin.borrow() == first);

    probe.get_status.replace(Rc::new(|_| None));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(*probe.plugin.borrow() != first);
}
