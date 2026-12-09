use std::cell::{Cell, RefCell};
use std::env;
use std::process::Command;
use std::rc::Rc;

use dioxus::core::Runtime;
use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableBody, TableBodyModifier, TableCell, TableData, TableDataRow, TableInfiniteScroll,
    TablePlugins, TableRow, TableRowModel, use_table_infinite_scroll,
};

type Handles = Rc<RefCell<Vec<TableInfiniteScroll>>>;

#[derive(Clone, Copy, PartialEq)]
enum AdmissionMode {
    Children,
    Data,
    Modified(Option<TableRowModel>),
}

#[derive(Clone, Copy, PartialEq)]
struct AdmissionConfig {
    mode: AdmissionMode,
    table_revision: u32,
    dataset: u32,
}

type LoadCalls = Rc<Cell<usize>>;

#[derive(Clone, Default)]
struct AdmissionMounts {
    owners: Rc<Cell<usize>>,
    tables: Rc<Cell<usize>>,
}

fn admission_fixture() -> Element {
    let config = use_signal(|| AdmissionConfig {
        mode: AdmissionMode::Children,
        table_revision: 0,
        dataset: 0,
    });
    use_context_provider(|| config);
    // Dioxus reconciles keys in dynamic lists, not on a lone static child.
    rsx! {
        for dataset in [config().dataset] {
            AdmissionOwner { key: "{dataset}" }
        }
    }
}

#[component]
fn AdmissionOwner() -> Element {
    let config = use_context::<Signal<AdmissionConfig>>()();
    let calls = use_context::<LoadCalls>();
    let mounts = use_context::<AdmissionMounts>();
    use_hook(move || mounts.owners.set(mounts.owners.get() + 1));
    let plugin = use_table_infinite_scroll(true, false, move || {
        calls.set(calls.get() + 1);
        async { Ok(()) }
    });
    rsx! {
        for revision in [config.table_revision] {
            AdmissionTable { key: "{revision}", plugin }
        }
    }
}

#[component]
fn AdmissionTable(plugin: TableInfiniteScroll) -> Element {
    let config = use_context::<Signal<AdmissionConfig>>()();
    let mounts = use_context::<AdmissionMounts>();
    use_hook(move || mounts.tables.set(mounts.tables.get() + 1));
    let plugins = TablePlugins {
        infinite_scroll: Some(plugin),
    };
    if config.mode == AdmissionMode::Children {
        return rsx! {
            Table { plugins,
                TableBody { TableRow { TableCell { "Preserved caller row" } } }
            }
        };
    }
    let body_modifier = match config.mode {
        AdmissionMode::Modified(row_model) => Some(TableBodyModifier {
            row_model,
            render: Callback::new(|body| body),
        }),
        _ => None,
    };
    rsx! {
        Table { plugins,
            data: TableData {
                rows: vec![TableDataRow {
                    id: "preserved".into(),
                    cells: vec![rsx! { "Preserved data row" }],
                }],
                body_modifier,
                ..TableData::default()
            },
        }
    }
}

// Capture the actual native diagnostic boundary in a separate process, rather
// than adding a test-only warning sink to the production hook.
#[test]
fn admission_warnings_are_development_only_and_deduplicated_per_reason_per_hook() {
    let output = Command::new(env::current_exe().expect("integration test executable"))
        .args(["--exact", "admission_warning_subprocess", "--nocapture"])
        .env("ASTRYX_ADMISSION_WARNING_CHILD", "1")
        .output()
        .expect("run isolated diagnostic fixture");
    assert!(
        output.status.success(),
        "fixture failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "the isolated admission fixture must actually execute"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = if cfg!(debug_assertions) { 2 } else { 0 };
    assert_eq!(
        stderr
            .matches("use_table_infinite_scroll: requires data mode; children mode does not load")
            .count(),
        expected,
        "one children warning for each of two hook owners: {stderr}"
    );
    assert_eq!(
        stderr.matches("use_table_infinite_scroll: requires a flat row model; declare Flat on compatible body modifiers").count(),
        expected,
        "one shared row-model warning per owner, not per unsupported model: {stderr}"
    );
}

#[test]
fn admission_warning_subprocess() {
    if env::var_os("ASTRYX_ADMISSION_WARNING_CHILD").is_none() {
        return;
    }
    let calls = LoadCalls::default();
    let mounts = AdmissionMounts::default();
    let mut dom = VirtualDom::new(admission_fixture);
    dom.provide_root_context(Rc::clone(&calls));
    dom.provide_root_context(mounts.clone());
    dom.rebuild_in_place();
    let mut config = dom.in_runtime(|| {
        Runtime::current()
            .consume_context::<Signal<AdmissionConfig>>(ScopeId::APP)
            .expect("fixture publishes admission config")
    });
    let modes = [
        AdmissionMode::Children,
        AdmissionMode::Modified(None),
        AdmissionMode::Modified(Some(TableRowModel::Tree)),
        AdmissionMode::Modified(Some(TableRowModel::Grouped)),
        AdmissionMode::Modified(Some(TableRowModel::Detail)),
        AdmissionMode::Modified(Some(TableRowModel::Custom)),
        AdmissionMode::Modified(Some(TableRowModel::Flat)),
        AdmissionMode::Data,
        AdmissionMode::Children,
        AdmissionMode::Modified(None),
    ];
    for dataset in 0..2 {
        for (revision, mode) in modes.into_iter().enumerate() {
            // Every update replaces the callback and remounts only the Table.
            // Only the dataset key remounts the hook and resets warning history.
            dom.in_runtime(|| {
                config.set(AdmissionConfig {
                    mode,
                    table_revision: revision as u32,
                    dataset,
                });
            });
            for _ in 0..12 {
                dom.render_immediate_to_vec();
            }
            assert_eq!(
                mounts.owners.get(),
                dataset as usize + 1,
                "only dataset changes remount the hook owner"
            );
            assert_eq!(
                mounts.tables.get(),
                dataset as usize * modes.len() + revision + 1,
                "every revision remounts the Table subtree"
            );
            let html = dioxus_ssr::render(&dom);
            let is_admitted = matches!(
                mode,
                AdmissionMode::Data | AdmissionMode::Modified(Some(TableRowModel::Flat))
            );
            assert_eq!(
                html.contains("infinite-scroll__command"),
                is_admitted,
                "{html}"
            );
            assert_eq!(
                html.contains("infinite-scroll__sentinel"),
                is_admitted,
                "{html}"
            );
            assert!(html.contains("Preserved"), "legacy rows survive: {html}");
            assert_eq!(calls.get(), 0, "rendering never invokes caller loading");
        }
    }
}

fn identity_fixture() -> Element {
    let config = use_signal(|| (true, false, 0u32));
    use_context_provider(|| config);
    let handles = use_context::<Handles>();
    let (has_more, is_loading, revision) = config();
    // A new callback captures each caller revision; neither callback replacement
    // nor controlled availability/loading updates should replace the plugin.
    let plugin = use_table_infinite_scroll(has_more, is_loading, move || async move {
        let _ = revision;
        Ok(())
    });
    handles.borrow_mut().push(plugin);
    rsx! { span { "{revision}" } }
}

#[test]
fn plugin_identity_survives_callback_and_controlled_config_updates() {
    let handles = Handles::default();
    let mut dom = VirtualDom::new(identity_fixture);
    dom.provide_root_context(Rc::clone(&handles));
    dom.rebuild_in_place();
    let mut config = dom.in_runtime(|| {
        Runtime::current()
            .consume_context::<Signal<(bool, bool, u32)>>(ScopeId::APP)
            .expect("fixture publishes caller configuration")
    });
    for next in [
        (true, true, 1),
        (false, true, 2),
        (false, false, 3),
        (true, false, 4),
    ] {
        let previous_renders = handles.borrow().len();
        dom.in_runtime(|| config.set(next));
        dom.render_immediate_to_vec();
        assert!(handles.borrow().len() > previous_renders);
        let handles = handles.borrow();
        assert!(handles.iter().all(|handle| *handle == handles[0]));
    }
}
