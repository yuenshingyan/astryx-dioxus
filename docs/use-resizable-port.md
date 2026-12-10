# useResizable: assigned sizing closure

Reference: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/Resizable/{useResizable.ts,utils.ts,resizableModel.ts}`.
The cached pinned source was read and its Git blob hashes verified against the saved
`476a3153417dbf75c565f7df05b0784e94ddd59e` tree: `useResizable.ts`
`53fd89de9e1dfb28f64b7b7d75057e967bc1937e`, `utils.ts`
`44ffd81df66ab6e92379f70343d1bfcde624ebed`, and `resizableModel.ts`
`a096ec11e1a41ae4ec420e7621dd7ab07f853985`. Its structured percentage helper
requires one pixel floor **or** ceiling; the atomic `N%` form has neither.

## Recovery review

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, `docs/queue-recovery.md`,
and saved tip `629b42e3` (including `05bc2a0f` and `07b42d0e`). The first commit
changes queue verification, not useResizable. The saved tip records a missing showcase
registration. Its full implementation also needs `src/lib.rs` exports outside this
assignment's allowlist, and includes persistence/collapse work outside requirements 01–04.
It was not blindly restored. Also reviewed and recovered the narrowly scoped saved
implementation at `25b2832e9ff67dde7afcd57cba028be2eb1537fa`, including its existing
closure suites and showcase registration. No additional production rewrite was needed.
The geometry assertions were retained unchanged.

## Changes and existing behavior

- Existing horizontal default, direction mismatch disabling, one-time percentage default,
  and live percentage bounds are retained and tested. Measurement now uses the logical
  content box, excluding padding, including vertical writing modes.
- Recovered server-safe size parsing and numeric conversions under the original
  Resizable utils owner. Exact `Npx` and `N%` syntax rejects whitespace, scientific
  notation, compound units, and percentages outside 0–100. Percentage resolution rounds
  to pixels like the pinned model. An explicit infinite maximum is unbounded rather
  than becoming zero. Invalid structured values use the default size/bounds.
- `examples/showcase.rs` now registers and mounts `UseResizableExamples`. The focused
  fixture adapts the saved Layout, percentage bounds, vertical logical basis, and
  viewport examples to the current public region API and `basis_id`. The assigned
  geometry assertions are preserved: 480px fallback, 333px floor/default, 400px live
  floor after widening, 50/75/100/400px ceilings, 125px vertical size and 135px after
  ArrowDown, and a viewport default that remains 120px after viewport resizing.
  Hidden/detached bases retain the last real measurement in this implementation;
  the saved branch's persistence-specific fallback behavior is not imported.

## Focused suites

- `use_resizable_closure`: exact size forms, default values, infinite maximum,
  matching orientations, disabled mismatched direction, resolved floor/ceiling, SSR fixture.
- Library unit assertions:
  `percentage_default_resolves_once_and_live_bounds_clamp_selection`,
  `pixel_default_stays_selected_when_percentage_bounds_first_measure`,
  `percentage_pixel_limits_remain_live_without_reselecting_default`,
  `required_single_percentage_limit_resolves_floor_or_ceiling`, and
  `structured_sizes_validate_external_values`.
- `use_resizable_closure.browser`: content-box geometry and live bound comparisons,
  replacement/detachment, logical block basis, keyboard resize, and fixed viewport default.
  Existing `resize_handle.browser` remains an executable regression suite.

## Verification / blocker

Passed locally: direct rustfmt checks of changed Rust files, `node --check` for the new
browser suite, and `git diff --check`. Cargo and Chrome were **not run**, as instructed;
all executable Rust/browser assertions await the coordinator's combined checks.
No raster comparison, visual parity, manual device check, or spoken-output claim is made.

Integration repair: the coordinator reported E0277 in
`defaults_and_unbounded_maximum_render_with_matching_directions` because `assert_eq!`
requires `ResizeDirection: Debug`. Replaced only that assertion with `matches!`,
preserving the Horizontal-default check without changing the public enum or production
code. Showcase registration and all browser geometry comparisons remain unchanged.
Direct rustfmt, browser syntax, evidence JSON validation, and `git diff --check` passed
for the repair. Cargo and Chrome remain unrun locally; coordinator re-execution is required.

**BLOCKED — requirement 03 public helper access:** `src/lib.rs` declares `mod resizable`
privately. Approval to edit that file is needed to expose the saved strict
`astryx_dioxus::resizable::utils::percent(value, ResizePercentLimit)` entry point.
The strict helper internally requires exactly one enum variant (Floor XOR Ceiling),
but downstream callers currently only have the legacy root `percent(value, Option<...>)`,
which still accepts `None`. Preserving that published API avoids an unapproved break.
Alternatively, replacing its signature requires explicit breaking-API approval.
Parent closure remains with the coordinator.
