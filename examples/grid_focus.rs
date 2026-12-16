//! Isolated public-hook controls for grid navigation and lifetime verification.
use dioxus::prelude::*;

use astryx_dioxus::{
    GridFocusElement, GridFocusNavigation, STYLES, UseGridFocusOptions, use_grid_focus,
};

const CELLS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

#[component]
fn GridProbe() -> Element {
    let mut columns = use_signal(|| 3_usize);
    let mut selector = use_signal(|| "[data-probe-cell]".to_string());
    let mut has_roving = use_signal(|| true);
    let mut has_predicate = use_signal(|| true);
    let mut is_second_allowed = use_signal(|| true);
    let mut has_enabled_cells = use_signal(|| true);
    let mut has_boundaries = use_signal(|| true);
    let mut is_event_blocked = use_signal(|| false);
    let mut is_rtl = use_signal(|| false);
    let mut generation = use_signal(|| 0_usize);
    let mut index = use_signal(|| 0_i32);
    let mut outcome = use_signal(|| None::<bool>);
    let mut log = use_signal(Vec::<String>::new);
    let mut bubbled = use_signal(|| 0_usize);
    let version = generation();
    let filter = use_callback(move |cell: GridFocusElement| {
        cell.query_selector("button:not([disabled]):not([aria-disabled=true])")
            .is_some()
            && (is_second_allowed() || cell.query_selector("[data-second]").is_none())
    });
    let resolve = use_callback(|cell: GridFocusElement| cell.query_selector("button"));
    let before = use_callback(move |movement: GridFocusNavigation| {
        log.write().push(format!(
            "before:{}:{}:g{version}",
            movement.column, movement.offset
        ));
    });
    let after = use_callback(move |movement: GridFocusNavigation| {
        log.write().push(format!(
            "after:{}:{}:g{version}",
            movement.column, movement.offset
        ));
    });
    let page_up = use_callback(move |event: KeyboardEvent| {
        log.write().push(format!(
            "up:shift={}:ctrl={}:alt={}:meta={}:default={}:g{version}",
            event.modifiers().shift(),
            event.modifiers().ctrl(),
            event.modifiers().alt(),
            event.modifiers().meta(),
            event.default_action_enabled()
        ));
    });
    let page_down = use_callback(move |event: KeyboardEvent| {
        log.write().push(format!(
            "down:shift={}:ctrl={}:alt={}:meta={}:default={}:g{version}",
            event.modifiers().shift(),
            event.modifiers().ctrl(),
            event.modifiers().alt(),
            event.modifiers().meta(),
            event.default_action_enabled()
        ));
    });
    let focus = use_grid_focus(UseGridFocusOptions {
        cell_selector: selector(),
        is_cell_focusable: has_predicate().then_some(filter),
        get_focus_target: Some(resolve),
        has_roving_tab_index: has_roving(),
        on_navigate_before: has_boundaries().then_some(before),
        on_navigate_after: has_boundaries().then_some(after),
        on_page_up: Some(page_up),
        on_page_down: Some(page_down),
        ..UseGridFocusOptions::new(columns())
    });
    let keyboard = focus.handle_key_down;
    let row_width = columns().clamp(1, CELLS.len());
    let log_text = log.read().join("|");
    rsx! {
        section { id: "probe-host", onkeydown: move |_| bubbled += 1,
            input { id: "probe-columns", aria_label: "Column count", value: columns().to_string(),
                oninput: move |event| { if let Ok(value) = event.value().parse::<usize>() { columns.set(value); } },
            }
            input { id: "probe-selector", aria_label: "Cell selector", value: selector(), oninput: move |event| selector.set(event.value()) }
            input { id: "probe-index", aria_label: "Focus cell index", value: index().to_string(),
                oninput: move |event| { if let Ok(value) = event.value().parse::<i32>() { index.set(value); } },
            }
            button { id: "probe-roving", r#type: "button", onclick: move |_| has_roving.toggle(), "Toggle roving" }
            button { id: "probe-predicate", r#type: "button", onclick: move |_| has_predicate.toggle(), "Toggle predicate" }
            button { id: "probe-second", r#type: "button", onclick: move |_| is_second_allowed.toggle(), "Second allowed: {is_second_allowed()}" }
            button { id: "probe-enabled", r#type: "button", onclick: move |_| has_enabled_cells.toggle(), "Enabled cells: {has_enabled_cells()}" }
            button { id: "probe-boundaries", r#type: "button", onclick: move |_| has_boundaries.toggle(), "Toggle boundary callbacks" }
            button { id: "probe-block-event", r#type: "button", onclick: move |_| is_event_blocked.toggle(), "Event blocked: {is_event_blocked()}" }
            button { id: "probe-direction", r#type: "button", onclick: move |_| is_rtl.toggle(), "Toggle direction" }
            button { id: "probe-generation", r#type: "button", onclick: move |_| generation += 1, "Callback generation: {generation()}" }
            button { id: "probe-focus-cell", r#type: "button", onclick: { let focus = focus.clone(); move |_| outcome.set(Some(focus.focus_cell(index()))) }, "Focus indexed cell" }
            button { id: "probe-focus-first", r#type: "button", onclick: { let focus = focus.clone(); move |_| outcome.set(Some(focus.focus_first())) }, "Focus first" }
            button { id: "probe-focus-last", r#type: "button", onclick: { let focus = focus.clone(); move |_| outcome.set(Some(focus.focus_last())) }, "Focus last" }
            button { id: "probe-before", r#type: "button", "Before grid" }
            div { id: "grid-probe-inner", role: "grid", aria_label: "Geometry probe", dir: if is_rtl() { "rtl" } else { "ltr" },
                onmounted: focus.grid_ref, onkeydown: move |event: KeyboardEvent| {
                    if is_event_blocked() { event.prevent_default(); }
                    keyboard.call(event);
                }, onfocusin: focus.handle_focus,
                for (row, cells) in CELLS.chunks(row_width).enumerate() {
                    div { key: "{row}", role: "row", style: "display:grid;grid-template-columns:repeat({row_width},4rem)",
                        for cell in cells.iter().copied() {
                            div { key: "{cell}", role: "gridcell", "data-probe-cell": "", id: "probe-wrap-{cell}",
                                if cell != 4 {
                                    button { id: "probe-cell-{cell}", r#type: "button", disabled: !has_enabled_cells(),
                                        aria_disabled: (cell == 0).to_string(),
                                        "data-second": (cell == 1).then_some(""),
                                        tabindex: if cell == 1 { 0 } else { -1 }, "Cell {cell}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            button { id: "probe-after", r#type: "button", "After grid" }
            output { id: "probe-outcome", "data-value": format!("{:?}", outcome()), "data-bubbled": bubbled().to_string(), "Bubbled: {bubbled()}" }
            output { id: "probe-log", "data-count": log.read().len().to_string(), "{log_text}" }
        }
    }
}

#[component]
fn CellTargets() -> Element {
    let focus = use_grid_focus(UseGridFocusOptions {
        cell_selector: "[data-cell-target]".into(),
        has_roving_tab_index: true,
        ..UseGridFocusOptions::new(3)
    });
    rsx! {
        div { id: "grid-probe-cells", role: "grid", aria_label: "Direct cell targets",
            onmounted: focus.grid_ref, onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
            div { role: "row",
                div { id: "direct-a", role: "gridcell", "data-cell-target": "", tabindex: 0, span { id: "direct-inner", "Cell A" } }
                div { id: "direct-empty", role: "gridcell", "data-cell-target": "", tabindex: -1 }
                div { id: "direct-aria", role: "gridcell", "data-cell-target": "", tabindex: -1, aria_disabled: "true", "Aria-disabled position" }
            }
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        document::Style { "{STYLES}" }
        main {
            h1 { "Grid focus sampler" }
            button { id: "grid-probe-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Mount or unmount grids" }
            if is_mounted() { GridProbe {} CellTargets {} }
        }
    }
}
