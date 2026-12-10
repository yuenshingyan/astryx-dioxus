use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Icon, IconSize, Table, TableData, TableDataRow, TableRowStatus, TableRowStatusColor,
    TableRowStatusGetter, TableRowStatusPlugin, UseTableRowStatusConfig, use_table_row_status,
};

fn paints() -> [(TableRowStatusColor, &'static str, &'static str); 10] {
    [
        (
            TableRowStatusColor::Accent,
            "--color-icon-accent",
            "var(--color-accent)",
        ),
        (
            TableRowStatusColor::Success,
            "--color-icon-green",
            "var(--color-icon-success)",
        ),
        (
            TableRowStatusColor::Error,
            "--color-icon-red",
            "var(--color-icon-error)",
        ),
        (
            TableRowStatusColor::Warning,
            "--color-icon-orange",
            "var(--color-icon-warning)",
        ),
        (
            TableRowStatusColor::Red,
            "--color-icon-red",
            "var(--color-icon-red,red)",
        ),
        (
            TableRowStatusColor::Orange,
            "--color-icon-orange",
            "var(--color-icon-warning)",
        ),
        (
            TableRowStatusColor::Green,
            "--color-icon-green",
            "var(--color-icon-green,green)",
        ),
        (
            TableRowStatusColor::Yellow,
            "--color-icon-yellow",
            "var(--color-icon-warning)",
        ),
        (
            TableRowStatusColor::Blue,
            "--color-icon-blue",
            "var(--color-icon-blue,blue)",
        ),
        (
            TableRowStatusColor::Gray,
            "--color-icon-gray",
            "var(--color-icon-gray,gray)",
        ),
    ]
}

#[component]
fn Marker(
    color: TableRowStatusColor,
    icon: Option<String>,
    #[props(default = "Caller label".to_owned())] label: String,
) -> Element {
    let get_status: TableRowStatusGetter = Rc::new(move |_| {
        Some(TableRowStatus::Custom {
            color: color.clone(),
            icon: icon.clone(),
            label: label.clone(),
        })
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        rows: vec![TableDataRow {
            id: "caller-row".to_owned(),
            cells: vec![rsx! { "Caller cell" }],
        }],
        ..TableData::default()
    };
    rsx! { Table { data, row_status } }
}

fn svg(html: &str) -> &str {
    let start = html.find("<svg").expect("SVG glyph");
    let end = html[start..].find("</svg>").expect("SVG end") + start + "</svg>".len();
    &html[start..end]
}

#[test]
fn every_named_paint_is_a_dot_without_icon_and_keeps_released_icon_mapping() {
    let clock = render_element(rsx! { Icon { icon: "clock", size: IconSize::ExtraSmall } });
    for (color, dot_token, icon_paint) in paints() {
        let dot = render_element(rsx! { Marker { color: color.clone(), icon: None } });
        assert!(dot.contains("astryx-table-row-status__dot"), "{dot}");
        assert!(dot.contains(dot_token), "{dot}");
        assert!(!dot.contains("<svg"), "{dot}");
        assert!(dot.contains("aria-label=\"Caller label\""), "{dot}");

        let icon = render_element(rsx! { Marker { color, icon: Some("clock".to_owned()) } });
        assert_eq!(svg(&icon), svg(&clock), "explicit caller glyph must win");
        assert!(icon.contains(&format!("color:{icon_paint}")), "{icon}");
        assert!(!icon.contains("astryx-table-row-status__dot"), "{icon}");
    }
}

#[test]
fn arbitrary_css_paint_is_not_restricted_to_named_choices() {
    for paint in [
        "rebeccapurple",
        "#123456",
        "rgb(1, 2, 3)",
        "var(--caller-paint)",
    ] {
        let color = TableRowStatusColor::Css(paint.to_owned());
        let dot = render_element(rsx! { Marker { color: color.clone(), icon: None } });
        assert!(dot.contains(&format!("background-color:{paint}")), "{dot}");
        let icon = render_element(rsx! { Marker { color, icon: Some("clock".to_owned()) } });
        assert!(icon.contains(&format!("color:{paint}")), "{icon}");
        assert!(icon.contains("color:inherit"), "{icon}");
        assert!(icon.contains("<svg"), "{icon}");
    }
}

#[derive(Clone, Props)]
struct CallbackProbeProps {
    seen: Rc<RefCell<Vec<(String, usize)>>>,
}

impl PartialEq for CallbackProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.seen, &other.seen)
    }
}

fn callback_probe(props: CallbackProbeProps) -> Element {
    let get_status: TableRowStatusGetter = Rc::new(move |row| {
        props
            .seen
            .borrow_mut()
            .push((row.id.clone(), row.cells.len()));
        None
    });
    let row_status = use_table_row_status(UseTableRowStatusConfig { get_status });
    let data = TableData {
        rows: vec![TableDataRow {
            id: "original-item".to_owned(),
            cells: vec![rsx! { "First" }, rsx! { "Second" }],
        }],
        ..TableData::default()
    };
    rsx! { Table { data, row_status } }
}

#[test]
fn required_getter_receives_the_undecorated_item_and_none_leaves_an_empty_cell() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        callback_probe,
        CallbackProbeProps {
            seen: Rc::clone(&seen),
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(*seen.borrow(), vec![("original-item".to_owned(), 2)]);
    let status_cell = html.split("</td>").next().expect("status cell");
    assert!(status_cell.contains("astryx-table-row-status"), "{html}");
    assert!(
        !status_cell.contains("<span") && !status_cell.contains("<svg"),
        "{html}"
    );
    assert!(
        html.contains(">First</td>") && html.contains(">Second</td>"),
        "{html}"
    );
}

#[test]
fn identical_paint_keeps_caller_labels_and_blank_labels_do_not_render_markers() {
    for icon in [None, Some("info".to_owned())] {
        for label in ["Awaiting review", "Review rejected"] {
            let html = render_element(rsx! {
                Marker { color: TableRowStatusColor::Blue, icon: icon.clone(), label }
            });
            assert_eq!(html.matches("role=\"img\"").count(), 1, "{html}");
            assert!(html.contains(&format!("aria-label=\"{label}\"")), "{html}");
            assert!(html.contains("role=\"tooltip\""), "{html}");
            assert!(html.contains(&format!(">{label}</span>")), "{html}");
        }
        for label in ["", " \t\n "] {
            let html = render_element(rsx! {
                Marker { color: TableRowStatusColor::Blue, icon: icon.clone(), label }
            });
            assert!(html.contains("astryx-table-row-status"), "{html}");
            assert!(!html.contains("role=\"img\""), "{html}");
            assert!(!html.contains("role=\"tooltip\""), "{html}");
            assert!(!html.contains("<svg"), "{html}");
            assert!(!html.contains("astryx-table-row-status__dot"), "{html}");
        }
    }
}

fn memoized_getter_probe(plugins: Rc<RefCell<Vec<TableRowStatusPlugin>>>) -> Element {
    let get_status = use_hook(|| -> TableRowStatusGetter { Rc::new(|_| None) });
    let plugin = use_table_row_status(UseTableRowStatusConfig { get_status });
    plugins.borrow_mut().push(plugin);
    rsx! {}
}

#[test]
fn use_hook_memoized_getter_preserves_plugin_identity_across_renders() {
    let plugins = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(memoized_getter_probe, Rc::clone(&plugins));
    dom.rebuild_in_place();
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    let plugins = plugins.borrow();
    assert_eq!(plugins.len(), 2);
    assert!(plugins[0] == plugins[1]);
}
