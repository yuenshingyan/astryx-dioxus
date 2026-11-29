use dioxus::prelude::*;

use astryx_dioxus::{
    SpacingStep, Stack, StackAlignment, StackDirection, Text, TextColor, TextType, Timestamp,
    TimestampFormat, TimestampTooltipEntry, TimestampTooltipFormat, TimestampWithOptions,
};

const DATE: &str = "2026-02-19T17:00:00Z";
const HYDRATION_NOW: i64 = 1_767_225_600;

#[component]
pub(super) fn TimestampExamples() -> Element {
    let value = 1_774_440_000_i64;
    let mut now = use_signal(|| HYDRATION_NOW);
    use_effect(move || {
        spawn(async move {
            let eval = document::eval("return Math.floor(Date.now() / 1000);");
            if let Ok(seconds) = eval.join::<i64>().await {
                now.set(seconds);
            }
        });
    });
    rsx! {
        section { id: "timestamp-examples",
            h2 { "Timestamp — UTC compatibility" }
            p { "Date and time (UTC): " Timestamp { value, format: TimestampFormat::SystemDateTime } }
            p { "Date (UTC): " Timestamp { value, format: TimestampFormat::SystemDate } }
            p { "Time (UTC): " Timestamp { value, format: TimestampFormat::SystemTime } }
            p { "Unix seconds: " Timestamp { value, format: TimestampFormat::UnixSeconds } }
        }
        section { id: "timestamp-showcase",
            h2 { "Timestamp" }
            TimestampWithOptions { value: "2026-03-25T12:00:00Z", color: TextColor::PRIMARY }
        }
        section { id: "timestamp-auto",
            h2 { "Timestamp — Auto" }
            Stack { gap: SpacingStep::Four,
                TimestampExampleGroup { label: "Recent — renders as relative",
                    for age in [300, 7200, 86400] {
                        TimestampWithOptions { value: now() - age, color: TextColor::PRIMARY }
                    }
                }
                TimestampExampleGroup { label: "Older than 7 days — renders as date_time",
                    for old in ["2025-01-15T09:30:00Z", "2024-06-01T14:00:00Z"] {
                        TimestampWithOptions { value: old, color: TextColor::PRIMARY }
                    }
                }
            }
        }
        section { id: "timestamp-colors",
            h2 { "Timestamp — Colors" }
            Stack { gap: SpacingStep::Four,
                for (label, color) in [("Primary", TextColor::PRIMARY), ("Secondary", TextColor::SECONDARY), ("Disabled", TextColor::DISABLED), ("Accent", TextColor::ACCENT)] {
                    TimestampExampleGroup { label, TimestampWithOptions { value: DATE, format: TimestampFormat::DateTime, color } }
                }
            }
        }
        section { id: "timestamp-formats",
            h2 { "Timestamp — Formats" }
            Stack { gap: SpacingStep::Four,
                TimestampExampleGroup { label: "User-facing formats",
                    for format in [TimestampFormat::Date, TimestampFormat::DateLong, TimestampFormat::DateWeekday, TimestampFormat::DateTime, TimestampFormat::Time] {
                        TimestampWithOptions { value: DATE, format, color: TextColor::PRIMARY }
                    }
                }
                TimestampExampleGroup { label: "System formats (logs and dev tools)",
                    for format in [TimestampFormat::SystemDate, TimestampFormat::SystemDateTime, TimestampFormat::SystemTime] {
                        TimestampWithOptions { value: DATE, format, text_type: TextType::CODE, color: TextColor::PRIMARY }
                    }
                }
            }
        }
        section { id: "timestamp-relative",
            h2 { "Timestamp — Relative" }
            Stack { gap: SpacingStep::Three,
                Text { text_type: TextType::SUPPORTING, "Relative timestamps (hover for full date)" }
                Stack { gap: SpacingStep::Two,
                    for age in [5, 120, 3600, 86400, 259200, 90 * 86400] {
                        TimestampWithOptions { value: now() - age, format: TimestampFormat::Relative, color: TextColor::PRIMARY }
                    }
                }
            }
        }
        section { id: "timestamp-timezone",
            h2 { "Timestamp — Timezone" }
            Stack { gap: SpacingStep::Four,
                TimestampExampleGroup { label: "User-facing with timezone",
                    for format in [TimestampFormat::DateTime, TimestampFormat::Time] {
                        TimestampWithOptions { value: DATE, format, is_timezone_shown: true, color: TextColor::PRIMARY }
                    }
                }
                TimestampExampleGroup { label: "System formats stay machine-readable — never suffixed with a zone",
                    for format in [TimestampFormat::SystemDateTime, TimestampFormat::SystemTime] {
                        TimestampWithOptions { value: DATE, format, text_type: TextType::CODE, color: TextColor::PRIMARY }
                    }
                }
            }
        }
        section { id: "timestamp-tooltip-timezones",
            h2 { "Timestamp — Tooltip time zones" }
            Stack { gap: SpacingStep::Four,
                TimestampExampleGroup { label: "Local + UTC — hover to compare",
                    TimestampWithOptions { value: DATE, format: TimestampFormat::Relative, color: TextColor::PRIMARY,
                        tooltip_entries: vec![zone_row("Local", None), zone_row("UTC", Some("UTC"))],
                    }
                }
                TimestampExampleGroup { label: "Incident origin zone alongside the reader’s",
                    TimestampWithOptions { value: DATE, format: TimestampFormat::DateTime, color: TextColor::PRIMARY,
                        tooltip_entries: vec![zone_row("Local", None), zone_row("Origin", Some("America/Los_Angeles"))],
                    }
                }
                TimestampExampleGroup { label: "Friendly line plus a machine-precise line",
                    TimestampWithOptions { value: DATE, format: TimestampFormat::DateTime, color: TextColor::PRIMARY,
                        tooltip_entries: vec![TimestampTooltipEntry::default(), TimestampTooltipEntry {
                            label: Some("ISO".to_owned()), format: TimestampTooltipFormat::SystemDateTime,
                            ..TimestampTooltipEntry::default()
                        }],
                    }
                }
            }
        }
    }
}

#[component]
fn TimestampExampleGroup(#[props(into)] label: String, children: Element) -> Element {
    rsx! {
        Stack { gap: SpacingStep::One,
            Text { text_type: TextType::SUPPORTING, "{label}" }
            Stack { direction: StackDirection::Horizontal, gap: SpacingStep::Four, v_align: StackAlignment::Center, {children} }
        }
    }
}

fn zone_row(label: &str, zone: Option<&str>) -> TimestampTooltipEntry {
    TimestampTooltipEntry {
        label: Some(label.to_owned()),
        timezone_id: zone.map(str::to_owned),
        format: TimestampTooltipFormat::DateTime,
        ..TimestampTooltipEntry::default()
    }
}
