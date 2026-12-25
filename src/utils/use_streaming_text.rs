// Adapted from Astryx hooks/useStreamingText.ts. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
#[path = "use_streaming_text/browser.rs"]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
#[path = "use_streaming_text/reveal.rs"]
mod reveal;

/// How quickly an accumulated text stream is revealed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreamingTextSpeed {
    /// Steady reveal, budgeting about two characters per eligible frame.
    #[default]
    Natural,
    /// Starts at four characters per eligible frame and speeds up with backlog.
    Fast,
    /// Display the latest target without animation.
    Instant,
}

/// Optional settings for [`use_streaming_text`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UseStreamingTextOptions {
    /// Reveal speed. Defaults to [`StreamingTextSpeed::Natural`].
    pub speed: StreamingTextSpeed,
}

/// Smooth bursty AI/chat text before rendering it as prose or Markdown.
///
/// Pass the entire accumulated `target_text`, not the latest chunk. A browser
/// frame clock budgets progress independently of chunk arrivals. It can hold
/// the trailing word or an incomplete Markdown construct until more text
/// arrives. Set `is_streaming` to `false` to show the exact final text at once.
/// Clear the target when starting a different response.
///
/// Pass `None` for natural speed. Use [`StreamingTextSpeed::Instant`] for
/// nonanimated contexts; the browser also follows the user's reduced-motion
/// preference. Outside browser Wasm, animated streams return an empty prefix
/// (there is no frame clock). Render static text directly instead of using this hook.
pub fn use_streaming_text(
    target_text: &str,
    is_streaming: bool,
    options: Option<UseStreamingTextOptions>,
) -> String {
    let speed = options.unwrap_or_default().speed;
    #[cfg(target_arch = "wasm32")]
    {
        browser::use_browser_stream(target_text, is_streaming, speed)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !is_streaming || speed == StreamingTextSpeed::Instant {
            target_text.to_owned()
        } else {
            String::new()
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn tick_ms(speed: StreamingTextSpeed, duration: Option<&str>) -> Option<f64> {
    let (divisor, fallback) = match speed {
        StreamingTextSpeed::Natural => (10.0, 50.0),
        StreamingTextSpeed::Fast => (20.0, 8.0),
        StreamingTextSpeed::Instant => return None,
    };
    Some(
        duration
            .and_then(duration_ms)
            .map_or(fallback, |ms| (ms / divisor).round().max(4.0)),
    )
}

#[cfg(any(target_arch = "wasm32", test))]
fn duration_ms(value: &str) -> Option<f64> {
    let value = value.trim();
    let (number, scale) = if let Some(number) = value.strip_suffix("ms") {
        (number, 1.0)
    } else {
        (value.strip_suffix('s')?, 1000.0)
    };
    let ms = number.parse::<f64>().ok()? * scale;
    (ms.is_finite() && ms >= 0.0).then_some(ms)
}

#[cfg(test)]
mod tests {
    use super::{StreamingTextSpeed, tick_ms};

    #[test]
    fn motion_duration_scales_both_speeds_with_a_minimum_and_fallbacks() {
        assert_eq!(
            tick_ms(StreamingTextSpeed::Natural, Some("130ms")),
            Some(13.0)
        );
        assert_eq!(tick_ms(StreamingTextSpeed::Fast, Some("0.13s")), Some(7.0));
        assert_eq!(tick_ms(StreamingTextSpeed::Fast, Some("20ms")), Some(4.0));
        assert_eq!(tick_ms(StreamingTextSpeed::Natural, None), Some(50.0));
        for invalid in ["var(--duration-fast)", "-4ms", "NaNs", "1e3000s", "130"] {
            assert_eq!(tick_ms(StreamingTextSpeed::Fast, Some(invalid)), Some(8.0));
        }
        assert_eq!(tick_ms(StreamingTextSpeed::Instant, Some("130ms")), None);
    }
}
