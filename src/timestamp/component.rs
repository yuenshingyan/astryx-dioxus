use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::i18n::{use_locale, use_message};
use crate::text::Text;
use crate::theme::{TextColor, TextSize, TextType, TextWeight};

use super::format_instant::Instant;
use super::timestamp_hover_card::{TimestampHoverCard, TooltipRow};

/// The displayed form of an instant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimestampFormat {
    /// Locale-relative wording, such as “2 hours ago”.
    Relative,
    /// Compact locale-relative wording, such as “2h ago”.
    RelativeShort,
    /// Relative when near the current time, absolute otherwise.
    #[default]
    Auto,
    /// Localized date with an abbreviated month.
    Date,
    /// Localized date with a long month name.
    DateLong,
    /// Localized date with an abbreviated weekday.
    DateWeekday,
    /// Localized date and time.
    DateTime,
    /// Localized time of day.
    Time,
    /// Gregorian date in a machine-readable form.
    SystemDate,
    /// Gregorian date and 24-hour time with seconds.
    SystemDateTime,
    /// 24-hour time with seconds.
    SystemTime,
    /// Whole Unix seconds, independent of time zone.
    UnixSeconds,
}

impl TimestampFormat {
    fn absolute(self) -> Option<TimestampTooltipFormat> {
        Some(match self {
            Self::Relative | Self::RelativeShort | Self::Auto => return None,
            Self::Date => TimestampTooltipFormat::Date,
            Self::DateLong => TimestampTooltipFormat::DateLong,
            Self::DateWeekday => TimestampTooltipFormat::DateWeekday,
            Self::DateTime => TimestampTooltipFormat::DateTime,
            Self::Time => TimestampTooltipFormat::Time,
            Self::SystemDate => TimestampTooltipFormat::SystemDate,
            Self::SystemDateTime => TimestampTooltipFormat::SystemDateTime,
            Self::SystemTime => TimestampTooltipFormat::SystemTime,
            Self::UnixSeconds => TimestampTooltipFormat::UnixSeconds,
        })
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Relative => "relative",
            Self::RelativeShort => "relative_short",
            Self::Auto => "auto",
            absolute => absolute
                .absolute()
                .map_or("", TimestampTooltipFormat::as_str),
        }
    }
}

/// Absolute formats available to a Timestamp detail row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimestampTooltipFormat {
    /// Long date and time with seconds and an abbreviated zone.
    #[default]
    Full,
    /// Date with an abbreviated month.
    Date,
    /// Date with a long month name.
    DateLong,
    /// Date with an abbreviated weekday.
    DateWeekday,
    /// Localized date and time.
    DateTime,
    /// Localized time of day.
    Time,
    /// Gregorian date in a machine-readable form.
    SystemDate,
    /// Gregorian date and 24-hour time with seconds.
    SystemDateTime,
    /// 24-hour time with seconds.
    SystemTime,
    /// Whole Unix seconds.
    UnixSeconds,
}

impl TimestampTooltipFormat {
    fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Date => "date",
            Self::DateLong => "date_long",
            Self::DateWeekday => "date_weekday",
            Self::DateTime => "date_time",
            Self::Time => "time",
            Self::SystemDate => "system_date",
            Self::SystemDateTime => "system_date_time",
            Self::SystemTime => "system_time",
            Self::UnixSeconds => "unix_seconds",
        }
    }
}

/// Optional settings for one row in a Timestamp hover card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimestampTooltipEntry {
    /// A caller-localized label next to the formatted value.
    pub label: Option<String>,
    /// IANA identifier, `local` for the viewer, or `None` to inherit.
    pub timezone_id: Option<String>,
    /// Format of the row's displayed and copied value. Defaults to `Full`.
    pub format: TimestampTooltipFormat,
    /// Enable the row's trailing copy button.
    pub is_copyable: bool,
}

/// Timestamp input as whole Unix seconds or an ISO date or date-time string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimestampValue {
    /// Whole seconds since the Unix epoch.
    UnixSeconds(i64),
    /// ISO date or date-time. A missing offset is interpreted as UTC.
    Iso(String),
}

impl From<i64> for TimestampValue {
    fn from(value: i64) -> Self {
        Self::UnixSeconds(value)
    }
}

impl From<i32> for TimestampValue {
    fn from(value: i32) -> Self {
        Self::UnixSeconds(i64::from(value))
    }
}

impl From<String> for TimestampValue {
    fn from(value: String) -> Self {
        Self::Iso(value)
    }
}

impl From<&str> for TimestampValue {
    fn from(value: &str) -> Self {
        Self::Iso(value.to_owned())
    }
}

/// A semantic timestamp taking whole Unix seconds. Preserves UTC output for
/// the original system formats; use [`TimestampWithOptions`] for viewer zones,
/// ISO input, typography overrides, and configured detail rows.
#[component]
pub fn Timestamp(value: i64, #[props(default)] format: TimestampFormat) -> Element {
    rsx! { TimestampWithOptions { value, format, timezone_id: "UTC" } }
}

type BrowserEntry = (Option<String>, Option<String>, &'static str, bool);
type BrowserConfig = (
    i64,
    &'static str,
    Option<String>,
    i64,
    bool,
    bool,
    bool,
    String,
    Vec<BrowserEntry>,
);
type BrowserDisplay = (String, String, Option<String>, Vec<TooltipRow>);

/// A semantic timestamp with localized formatting and optional copyable details.
#[component]
pub fn TimestampWithOptions(
    /// Whole Unix seconds or an ISO date or date-time.
    #[props(into)]
    value: TimestampValue,
    /// Display format; defaults to auto.
    #[props(default)]
    format: TimestampFormat,
    /// IANA time zone, or `local`/omitted for the viewer zone.
    #[props(default)]
    timezone_id: Option<String>,
    /// Seconds on either side of the present for which auto remains relative.
    #[props(default = 604_800)]
    auto_threshold: i64,
    /// Enables relative and explicitly configured absolute detail cards.
    #[props(default = true)]
    has_tooltip: bool,
    /// Detail rows in display order; an empty list uses the relative default.
    #[props(default)]
    tooltip_entries: Vec<TimestampTooltipEntry>,
    /// Append a zone abbreviation to `DateTime` or `Time` only.
    #[props(default)]
    is_timezone_shown: bool,
    /// Refresh relative readings while mounted.
    #[props(default)]
    is_live: bool,
    /// Semantic typography on the wrapping Text.
    #[props(default = TextType::SUPPORTING)]
    text_type: TextType,
    /// Explicit font size.
    #[props(default)]
    size: Option<TextSize>,
    /// Text color on the wrapping Text.
    #[props(default = TextColor::SECONDARY)]
    color: TextColor,
    /// Explicit font weight.
    #[props(default)]
    weight: Option<TextWeight>,
) -> Element {
    let instant = match value {
        TimestampValue::UnixSeconds(seconds) => Instant::from_seconds(seconds),
        TimestampValue::Iso(value) => Instant::from_iso(&value),
    };
    let locale = use_locale();
    let details_label = use_message("@astryx.timestamp.detailsLabel", "Time details");
    let config = instant
        .filter(|_| {
            // Machine UTC and unadorned Unix seconds need neither Intl nor a clock.
            !((!has_tooltip || tooltip_entries.is_empty())
                && (format == TimestampFormat::UnixSeconds
                    || (matches!(
                        format,
                        TimestampFormat::SystemDate
                            | TimestampFormat::SystemDateTime
                            | TimestampFormat::SystemTime
                    ) && timezone_id
                        .as_ref()
                        .is_some_and(|zone| zone.eq_ignore_ascii_case("utc")))))
        })
        .map(|instant| {
            (
                instant.milliseconds(),
                format.as_str(),
                timezone_id,
                auto_threshold,
                is_timezone_shown,
                is_live,
                has_tooltip,
                locale,
                tooltip_entries
                    .iter()
                    .map(|entry| {
                        (
                            entry.label.clone(),
                            entry.timezone_id.clone(),
                            entry.format.as_str(),
                            entry.is_copyable,
                        )
                    })
                    .collect(),
            )
        });
    let browser = use_browser_display(&config);
    let trigger_id = use_hook(|| format!("astryx-timestamp-{}", current_scope_id().0));
    let open_card_id = use_signal(|| None::<String>);
    let Some(instant) = instant else {
        return VNode::empty();
    };
    let current = browser.read();
    let absolute = format.absolute();
    let initial_format = absolute.unwrap_or(TimestampTooltipFormat::DateTime);
    let (name, text, accessible, rows) = match current.as_ref() {
        Some((request, display)) if config.as_ref() == Some(request) => display.clone(),
        _ => (
            initial_format.as_str().to_owned(),
            instant.format_utc(initial_format, absolute.is_none() || is_timezone_shown),
            None,
            if has_tooltip {
                tooltip_entries
                    .iter()
                    .map(|entry| {
                        (
                            entry
                                .label
                                .as_ref()
                                .filter(|label| !label.is_empty())
                                .cloned(),
                            "Coordinated Universal Time".to_owned(),
                            instant.format_utc(entry.format, false),
                            entry.is_copyable,
                        )
                    })
                    .collect()
            } else {
                Vec::new()
            },
        ),
    };
    let has_card = !rows.is_empty();
    let datetime = instant.datetime();
    let controls = if has_card { open_card_id() } else { None };
    rsx! {
        Text { text_type, color, size, weight, has_truncate_tooltip: false,
            time {
                id: has_card.then(|| trigger_id.clone()),
                class: "astryx-timestamp", "data-format": name, datetime,
                "aria-label": accessible, "aria-controls": controls,
                tabindex: has_card.then_some("0"),
                "{text}"
            }
        }
        if has_card {
            TimestampHoverCard { trigger_id, label: details_label, rows, open_card_id }
        }
    }
}

fn use_browser_display(
    config: &Option<BrowserConfig>,
) -> Signal<Option<(BrowserConfig, BrowserDisplay)>> {
    let mut display = use_signal(|| None);
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut request = use_signal(|| (0_u32, None::<BrowserConfig>));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    use_effect(use_reactive(config, move |config| {
        let revision = request.peek().0.wrapping_add(1);
        request.set((revision, config.clone()));
        let mut eval = *controller.peek();
        if eval.is_none() && config.is_some() {
            let mut next = document::eval(include_str!("timestamp.js"));
            controller.set(Some(next));
            eval = Some(next);
            spawn(async move {
                while let Ok((revision, next_display)) = next.recv::<(u32, BrowserDisplay)>().await
                {
                    let current = request.peek();
                    if current.0 == revision
                        && let Some(config) = &current.1
                    {
                        display.set(Some((config.clone(), next_display)));
                    }
                }
            });
        }
        if let Some(eval) = eval {
            let _ = eval.send((revision, config));
        }
    }));
    display
}
