// Preserve both saved enclosing suites instead of replacing one filename's coverage.
// The first uses an offline production-controller fixture. The second mounts the app.
// Neither suite establishes independent upstream paint or actual speech delivery.
await import('./use_tooltip_controller.browser.mjs');
await import('./use_tooltip_binding.browser.mjs');
await import('./use_tooltip_hold.browser.mjs');
