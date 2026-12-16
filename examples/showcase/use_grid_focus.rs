use dioxus::core::queue_effect;
use dioxus::prelude::*;

use astryx_dioxus::{
    Card, GridFocusElement, GridFocusNavigation, SpacingStep, Text, UseCalendarDaysOptions,
    UseGridFocusOptions, VStack, use_calendar_days, use_grid_focus,
};

#[component]
pub(super) fn UseGridFocusExamples() -> Element {
    rsx! {
        section { id: "use-grid-focus-examples",
            h2 { "useGridFocus" }
            FocusOnlyGrid {}
            ColorSwatchGrid {}
            CalendarGrid {}
        }
    }
}

#[component]
fn FocusOnlyGrid() -> Element {
    let focus = use_grid_focus(UseGridFocusOptions::new(3));
    rsx! {
        h3 { "Focus-only grid" }
        p { "Use the arrows or Home and End to move; Tab still visits each button." }
        div { id: "grid-focus-basic", role: "grid", aria_label: "Number grid",
            onmounted: focus.grid_ref, onkeydown: focus.handle_key_down,
            for row in 0..2 {
                div { key: "{row}", role: "row",
                    style: "display:grid;grid-template-columns:repeat(3,4rem);gap:0.25rem",
                    for column in 0..3 {
                        button { key: "{column}", r#type: "button", role: "gridcell",
                            "{row * 3 + column + 1}"
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct ColorSwatch {
    name: &'static str,
    value: &'static str,
}

const SWATCHES: [ColorSwatch; 16] = [
    ColorSwatch {
        name: "Red",
        value: "#e5484d",
    },
    ColorSwatch {
        name: "Tomato",
        value: "#f76b15",
    },
    ColorSwatch {
        name: "Amber",
        value: "#ffc53d",
    },
    ColorSwatch {
        name: "Lime",
        value: "#bdee63",
    },
    ColorSwatch {
        name: "Green",
        value: "#30a46c",
    },
    ColorSwatch {
        name: "Teal",
        value: "#12a594",
    },
    ColorSwatch {
        name: "Cyan",
        value: "#00a2c7",
    },
    ColorSwatch {
        name: "Blue",
        value: "#0090ff",
    },
    ColorSwatch {
        name: "Indigo",
        value: "#3e63dd",
    },
    ColorSwatch {
        name: "Violet",
        value: "#6e56cf",
    },
    ColorSwatch {
        name: "Purple",
        value: "#8e4ec6",
    },
    ColorSwatch {
        name: "Plum",
        value: "#ab4aba",
    },
    ColorSwatch {
        name: "Pink",
        value: "#d6409f",
    },
    ColorSwatch {
        name: "Brown",
        value: "#ad7f58",
    },
    ColorSwatch {
        name: "Gray",
        value: "#8d8d8d",
    },
    ColorSwatch {
        name: "Black",
        value: "#111111",
    },
];

#[component]
fn ColorSwatchGrid() -> Element {
    let mut selected = use_signal(|| SWATCHES[0]);
    let resolve = use_callback(|cell: GridFocusElement| cell.query_selector("button"));
    let focus = use_grid_focus(UseGridFocusOptions {
        cell_selector: "[role=gridcell]".into(),
        get_focus_target: Some(resolve),
        has_roving_tab_index: true,
        ..UseGridFocusOptions::new(8)
    });
    rsx! {
        h3 { "useGridFocus — Color Swatch Grid" }
        Card { padding: SpacingStep::Four,
            VStack { gap: SpacingStep::Three,
                Text { id: "grid-focus-color-selection", "Selected: {selected().name}" }
                div { id: "grid-focus-colors", role: "grid", aria_label: "Colors",
                    onmounted: focus.grid_ref, onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
                    style: "display:flex;flex-direction:column;gap:var(--spacing-1)",
                    for (index, row) in SWATCHES.chunks(8).enumerate() {
                        div { key: "{index}", role: "row", style: "display:flex;gap:var(--spacing-1)",
                            for swatch in row.iter().copied() {
                                div { key: "{swatch.name}", role: "gridcell", aria_selected: (selected() == swatch).to_string(),
                                    button { r#type: "button", aria_label: swatch.name, aria_pressed: (selected() == swatch).to_string(),
                                        onclick: move |_| selected.set(swatch),
                                        style: "width:28px;height:28px;border:none;box-shadow:inset 0 0 0 1px var(--color-border-emphasized);border-radius:var(--radius-inner);background:{swatch.value}",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum CalendarDestination {
    Day(u8),
    Before(GridFocusNavigation),
    After(GridFocusNavigation),
}

#[component]
fn CalendarGrid() -> Element {
    const COLUMNS: usize = 7;
    let mut month_index = use_signal(|| 2026 * 12 + 3_i32);
    let mut destination = use_signal(|| None::<CalendarDestination>);
    let mut active_day = use_signal(|| 1_u8);
    let mut selected = use_signal(|| None::<String>);
    let navigate = use_callback(move |(step, target): (i32, CalendarDestination)| {
        let next = *month_index.peek() + step;
        if (12..120_000).contains(&next) {
            destination.set(Some(target));
            month_index.set(next);
        }
    });
    let is_cell_focusable = use_callback(|cell: GridFocusElement| {
        cell.query_selector("button:not([disabled])").is_some()
    });
    let get_focus_target = use_callback(|cell: GridFocusElement| cell.query_selector("button"));
    let focus = use_grid_focus(UseGridFocusOptions {
        cell_selector: "[role=gridcell]".into(),
        is_cell_focusable: Some(is_cell_focusable),
        get_focus_target: Some(get_focus_target),
        has_roving_tab_index: true,
        on_navigate_before: Some(use_callback(move |movement| {
            navigate.call((-1, CalendarDestination::Before(movement)));
        })),
        on_navigate_after: Some(use_callback(move |movement| {
            navigate.call((1, CalendarDestination::After(movement)));
        })),
        on_page_up: Some(use_callback(move |event: KeyboardEvent| {
            let step = if event.modifiers().shift() { -12 } else { -1 };
            navigate.call((step, CalendarDestination::Day(*active_day.peek())));
        })),
        on_page_down: Some(use_callback(move |event: KeyboardEvent| {
            let step = if event.modifiers().shift() { 12 } else { 1 };
            navigate.call((step, CalendarDestination::Day(*active_day.peek())));
        })),
        ..UseGridFocusOptions::new(COLUMNS)
    });
    let year = month_index() / 12;
    let month = (month_index() % 12 + 1) as u8;
    let Ok(grid) = use_calendar_days(UseCalendarDaysOptions {
        has_variable_row_count: true,
        ..UseCalendarDaysOptions::new(year, month)
    }) else {
        return rsx! { p { "Unable to display this month." } };
    };

    if let Some(target) = destination() {
        let mut days = grid
            .days()
            .iter()
            .enumerate()
            .filter(|(_, day)| !day.is_outside);
        let position =
            match target {
                CalendarDestination::Day(number) => days.rfind(|(_, day)| day.day_number <= number),
                CalendarDestination::Before(movement) => days
                    .rfind(|(index, _)| movement.offset == 1 || index % COLUMNS == movement.column),
                CalendarDestination::After(movement) => days
                    .find(|(index, _)| movement.offset == 1 || index % COLUMNS == movement.column),
            };
        let index = position.map(|(index, _)| index as i32);
        let navigation = focus.clone();
        queue_effect(move || {
            destination.set(None);
            if let Some(index) = index {
                navigation.focus_cell(index);
            }
        });
    }

    let summary =
        selected().map_or_else(|| "Choose a day".into(), |day| format!("Selected: {day}"));
    rsx! {
        h3 { "Roving-tabindex calendar grid" }
        p { "Page Up and Page Down change the month. Hold Shift to move by a year." }
        table { id: "grid-focus-calendar", role: "grid", aria_label: "Calendar month",
            onmounted: focus.grid_ref, onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
            caption { id: "grid-focus-month", aria_live: "polite", "{year:04}-{month:02}" }
            thead { tr { role: "row",
                for (column, name) in grid.day_names.iter().enumerate() {
                    th { key: "{column}", scope: "col", "{name}" }
                }
            } }
            tbody {
                for week in grid.weeks() {
                    tr { key: "{week[0].iso}", role: "row",
                        for day in week {
                            td { key: "{day.iso}", role: "gridcell",
                                if !day.is_outside {
                                    button { r#type: "button", aria_label: day.iso.clone(),
                                        tabindex: if day.day_number == 1 { 0 } else { -1 },
                                        onfocus: { let number = day.day_number; move |_| active_day.set(number) },
                                        onclick: { let iso = day.iso.clone(); move |_| selected.set(Some(iso.clone())) },
                                        "{day.day_number}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        p { "{summary}" }
    }
}
