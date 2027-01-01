fn css_seconds(value: &str) -> f64 {
    if let Some(ms) = value.strip_suffix("ms") {
        ms.parse::<f64>().unwrap_or(0.0) / 1000.0
    } else {
        value
            .strip_suffix('s')
            .and_then(|seconds| seconds.parse::<f64>().ok())
            .unwrap_or(0.0)
    }
}

/// Determines whether the closed style can keep display alive through a native
/// discrete transition. CSS repeats shorter comma-separated lists by index.
pub(super) fn close_transition_keeps_shown(
    properties: &str,
    behaviors: &str,
    durations: &str,
    delays: &str,
) -> bool {
    let behaviors = behaviors.split(',').map(str::trim).cycle();
    let durations = durations.split(',').map(str::trim).map(css_seconds).cycle();
    let delays = delays.split(',').map(str::trim).map(css_seconds).cycle();
    properties
        .split(',')
        .map(str::trim)
        .zip(behaviors)
        .zip(durations.zip(delays))
        .any(|((property, behavior), (duration, delay))| {
            matches!(property, "display" | "all")
                && behavior == "allow-discrete"
                && duration + delay > 0.0
        })
}
