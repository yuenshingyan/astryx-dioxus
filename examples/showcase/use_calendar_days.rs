use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, HStack, SegmentedControl, SegmentedControlItem, SpacingStep, StackCrossAlignment,
    Text, TextColor, TextType, TextWeight, UseCalendarDaysOptions, VStack, use_calendar_days,
};

#[component]
pub(super) fn UseCalendarDaysMonthGrid() -> Element {
    let mut week_starts_on = use_signal(|| 0);
    let Ok(grid) = use_calendar_days(UseCalendarDaysOptions {
        week_starts_on: week_starts_on(),
        has_variable_row_count: true,
        ..UseCalendarDaysOptions::new(2026, 12)
    }) else {
        return rsx! { p { "Unable to display December 2026." } };
    };

    rsx! {
        div { id: "use-calendar-days-month-grid",
            h3 { "useCalendarDays — Month Grid" }
            VStack { gap: SpacingStep::Three,
                HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                    Text { "Week starts on" }
                    SegmentedControl {
                        label: "Week starts on", size: ElementSize::Small,
                        value: week_starts_on().to_string(),
                        on_change: move |value: String| week_starts_on.set(u8::from(value == "1")),
                        SegmentedControlItem { value: "0", label: "Sunday" }
                        SegmentedControlItem { value: "1", label: "Monday" }
                    }
                }
                table { style: "table-layout:fixed;width:280px;max-width:100%",
                    caption { Text { weight: TextWeight::Bold, "December 2026" } }
                    thead { tr {
                        for (column, name) in grid.day_names.iter().enumerate() {
                            th { key: "{column}", scope: "col",
                                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{name}" }
                            }
                        }
                    } }
                    tbody {
                        for week in grid.weeks() {
                            tr { key: "{week[0].iso}",
                                for day in week {
                                    td { key: "{day.iso}", style: "text-align:center",
                                        "data-date": day.iso.clone(),
                                        "data-outside": day.is_outside.then_some("true"),
                                        Text { color: if day.is_outside { TextColor::SECONDARY } else { TextColor::PRIMARY },
                                            "{day.day_number}"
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
}
