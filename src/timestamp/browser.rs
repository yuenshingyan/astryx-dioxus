use dioxus::prelude::{dioxus_core::Task, *};
use web_sys::window;

use super::browser_timeout::BrowserTimeout;
use super::component::{TimestampFormat, TimestampTooltipEntry};
use super::format_instant::Instant;
use super::timestamp_hover_card::TooltipRow;

mod intl;

use self::intl::Formatter;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct BrowserConfig {
    pub(super) instant: Instant,
    pub(super) format: TimestampFormat,
    pub(super) timezone_id: Option<String>,
    pub(super) auto_threshold: i64,
    pub(super) is_timezone_shown: bool,
    pub(super) is_live: bool,
    pub(super) has_tooltip: bool,
    pub(super) locale: String,
    pub(super) entries: Vec<TimestampTooltipEntry>,
}

impl BrowserConfig {
    pub(super) fn needs_browser(&self) -> bool {
        if self.has_tooltip && !self.entries.is_empty() {
            return true;
        }
        match self.format {
            TimestampFormat::UnixSeconds => false,
            TimestampFormat::SystemDate
            | TimestampFormat::SystemDateTime
            | TimestampFormat::SystemTime => !self
                .timezone_id
                .as_deref()
                .is_some_and(|zone| zone.eq_ignore_ascii_case("utc")),
            _ => true,
        }
    }
}

type Display = (&'static str, String, Option<String>, Vec<TooltipRow>);
type DisplayState = Option<(BrowserConfig, Display)>;

pub(super) fn use_browser_display(config: &Option<BrowserConfig>) -> Signal<DisplayState> {
    let mut display = use_signal(|| None);
    let mut task = use_signal(|| None::<Task>);
    use_drop(move || {
        if let Some(task) = *task.peek() {
            task.cancel();
        }
    });
    use_effect(use_reactive(config, move |config| {
        let previous = task.take();
        if let Some(previous) = previous {
            previous.cancel();
        }
        let (Some(config), Some(window)) = (config, window()) else {
            return;
        };
        task.set(Some(spawn(async move {
            let formatter = Formatter::new(&config);
            while let Some((next_display, delay_ms)) = formatter.update(&config) {
                display.set(Some((config.clone(), next_display)));
                let Some(timer) = delay_ms.and_then(|delay| BrowserTimeout::new(&window, delay))
                else {
                    break;
                };
                timer.wait().await;
            }
        })));
    }));
    display
}
