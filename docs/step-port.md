# Step queue follow-up (agent-01)

Compared `packages/core/src/Stepper/Step.tsx` (blob `109b6550b9c20480d863029a3ca8bd488414a510`) and the four Step template implementations and metadata at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed the existing Step/Stepper code, tests, and integrated Stepper follow-up before editing. The checklist remains open.

## Implemented

- **Step:02–03:** Auto shows an upcoming number, a current ring/dot, or a completed check-circle. Themed status icons can replace non-current auto marks. Number, none, and caller-supplied decorative nodes retain the existing Rust props. All visible indicator variants share a 16px default box. Explicit semantic status tints the indicator without affecting progress or the connector. Unlike the pin, an explicit status can also tint a current ring or an upcoming number; disabled paint still wins.
- **Step:04:** Step accepts an optional `StepperDensity` override. Otherwise it inherits its parent. Mixed densities keep the on-track rail aligned; compact summaries respect the active Step's override.
- **Step:07–10:** The existing single repository step now lives in the dedicated Step showcase. Added the billing workflow, indicator comparison with a running inherit-shade Spinner, and state comparison including completed warning. The example uses Rust's small Spinner to fit the 16px box; the pinned React example requests medium. The billing workflow gates its fields/buttons on the active index and keeps its drafts caller-owned. A separate responsive example demonstrates a child-owned draft surviving collapse.

## Verification only

- **Step:01, Step:04 defaults, Step:05–06:** Controlled progress, disabled/optional defaults, the full content-derived accessible label, description and trailing slots, and the mounted-but-hidden compact content were already implemented. Vertical expansion stays caller-controlled as in the template; Step does not automatically discard inactive children.
- `tests/step.rs` covers indicator/phase combinations, connector independence, semantic text, density overrides and existing optional-cue behavior. `tests/step.browser.mjs` covers the named examples, 16px geometry and glyph changes, Spinner tint and animation, ellipsis with full accessible name, slot alignment and gating, mixed-density geometry, and DOM/input-state retention through responsive collapse. The slot alignment check compares the rendered label and description text edges, not the description's padded outer box. The existing Stepper browser assertions now accept the ring/check artwork and relocated Step showcase.

## Step-closure-01 (requirements 01–04)

Re-read the pinned `Step.tsx`, `Step.doc.mjs`, and Step spec at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, the current implementation, and
`docs/queue-recovery.md`. The requested saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
is a Stack Toast verification-script change, not an unapplied Step patch.
No production changes were needed for these four requirements.

Added the executable Rust integration suite `step_closure`:

- `every_status_preserves_parent_derived_progress_and_connector_fill` crosses all
  three phases with every status (including unset), asserting derived progress,
  current-only `aria-current`, status attributes, and connector independence.
- `indicator_modes_cover_all_three_progress_phases` checks auto's check/ring/number,
  persistent one-based numbers, omitted indicators, custom artwork, and decorative
  marker semantics at each phase.
- `omitted_step_props_keep_auto_enabled_nonoptional_and_inherit_each_parent_density`
  checks omitted child density, disabled/optional defaults, and default auto for
  each parent density. Existing `step` tests cover explicit density overrides.

Validation here: direct `rustfmt --edition 2024 tests/step_closure.rs`,
`node --check tests/step.browser.mjs`, and `git diff --check` passed. No Cargo,
Chrome, service, manual device check, or spoken-output check was run. The
coordinator must run `step`, `step_closure`, and the existing `step` browser suite.
The latter checks computed color and geometry, not pinned visual parity.

**BLOCKED for pinned appearance:** supply reproducible upstream reference captures
at the pin (with viewport, theme, fonts and capture recipe), then implement and run
an actual raster comparison against the port. No such captures/comparison are
included in this assignment; DOM/SVG assertions are not a substitute. Parent
closure remains with the coordinator.

## Step-closure-05 (requirements 05–08)

Reviewed `AGENTS.md`, recovery notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (verification-script changes, not a
missing Step patch), and pinned `Step.tsx`, `StepShowcase.tsx` / `.doc.mjs`, and
`StepContent.tsx` / `.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production code already
provides these behaviors and was left unchanged. The pinned Content Slot recipe
is a single always-active Step; the Rust showcase extends it to caller-gated
billing/review steps, consistent with the template documentation's full-flow advice.

Focused evidence added (runtime execution deferred):

- `step_closure::optional_slots_preserve_full_label_and_keep_child_controls_outside_summary`
  checks both present/absent description, optional cue and trailing content, intact
  label text, content-derived navigation name, description association, slot order,
  and child inputs/buttons outside the summary button.
- `step_closure::vertical_workflow_renders_only_caller_gated_active_fields_and_actions`
  checks Street/City/Save versus Edit content for both active indices, while both
  step labels remain rendered.
- Browser suite `step` now asserts exactly one Step in the vertical Setup progress
  owner with current indicator, label, optional cue, trailing `2 min`, and description
  below the row. Its ellipsis check also asserts hidden overflow and intact label.
  Billing checks include pinned placeholders, exclusive Save/Edit controls, empty
  inactive slots, and the typed street draft restored after Save/Edit. Existing
  assertions compare label/description/content text edges, check child controls are
  outside the navigation button, inspect the full AX button name when clipped, and
  compare exact input identity plus local draft before/after responsive collapse.

Passed here: direct `rustfmt --edition 2024 tests/step_closure.rs`,
`node --check tests/step.browser.mjs`, and `git diff --check`. Cargo, Chrome, services,
manual device checks and spoken-output checks were not run. Coordinator suites:
Rust `step` and `step_closure`; browser `step`. No CSS or showcase changes were
needed. Parent closure is not claimed.

**BLOCKED for pinned appearance:** no reproducible upstream reference captures are
available for these recipes. Prerequisite: captures from the pinned React recipes
with recorded viewport/device scale, theme, fonts, browser version and capture
recipe, followed by a real raster comparison test against the Rust output. Current
DOM, geometry and AX assertions do not establish visual parity.

### Integration repair

The coordinator's integration run reported three passing tests and two runtime
panics in `step_closure`: both new clickable fixtures constructed `on_step_click`
outside a Dioxus runtime. Those fixtures now use `VirtualDom::new_with_props`,
`rebuild_in_place`, and SSR `render`, matching the existing clickable Step test.
Both slot-presence cases and both active indices retain their original assertions.
No production or browser changes were needed. Direct rustfmt, browser syntax and
whitespace checks passed; Cargo and Chrome were not run, per assignment. The
coordinator must rerun the declared suites; runtime success is not claimed.

## Blocked pending coordinator verification

The Rust and browser tests were not run. The coordinator must regenerate `assets/astryx.css` before running the browser suites. Manual comparisons to the pinned examples remain open in light/dark and forced colors, including mixed-density rails and narrow/RTL layouts. Screen-reader announcement checks remain open; the browser test checks the accessibility tree, not spoken output.
