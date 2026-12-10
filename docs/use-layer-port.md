# useLayer: closure prerequisite audit

Assignment: `useLayer-closure-01` (agent-06). **Not a completed hook port.**

Read `AGENTS.md`, `README.md`, `docs/layer-provider-port.md`, and
`docs/queue-recovery.md`. There was no existing useLayer port note. Reviewed the
full saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only
Stack Toast verifier routing and its test, not Layer. Recovery notes contain no
useLayer implementation to recover.

## Pinned reference

Read the complete `packages/core/src/Layer/useLayer.tsx` and its
`useLayer.doc.mjs` from `https://github.com/meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Their Git blob IDs are
`46a979075030e09b37bb6cf853d7194bef210470` and
`3f7210fa5ef2ed607234e7140232bd598f0a2f66`, respectively.

- Required options discriminate `context` and `fixed`. Context returns the
  trigger callback ref and anchor ID; fixed returns an undefined ref and its
  render props require both `x` and `y`.
- `renderContext` defaults to above/center/anchor/div. `getPositionArea` maps
  four placements and three alignments to the `self-*` logical keyword family.
- Custom positioning keeps `position-anchor` wiring but omits derived area,
  fallback, viewport-fit and placement-margin styles. Caller styles merge last;
  the caller owns direction handling.
- `toCssLength` converts numbers to px. The base zeroes UA margins, so omitted
  offset is flush. Anchor-mode offset and the far-edge gutter occupy opposite
  logical margins on the placement axis; flip tactics swap these with the area.
  Context supports div/span; fixed renders div.

## Current implementation and focused evidence

Inspected `src/layer/use_layer.rs`, `src/layer/mod.rs`, `src/lib.rs`, the
LayerProvider tests, and existing placement consumers. The use_layer module
contains **only** the public `LayerPlacement` enum and `as_str`. There is no
public `use_layer` hook, context/fixed return type, context render props, or
shared renderer to exercise. There is no `src/utils/use_layer.rs` or JS runtime.
The existing Popover/component and private tooltip presenters are not the public
hook and are not substitutes for its contract. Production code was not changed.

Executable Rust suites for the coordinator:

- `use_layer_closure`:
  `shared_placement_defaults_to_source_above_not_popover_below` explicitly
  asserts default equals `Above` and default spelling equals `above`.
- Existing `text_complete`:
  `placements_are_additive_and_keep_existing_boolean_callers` asserts the four
  enum spellings and corresponding Text truncation-placement attributes, while
  preserving disabled-tooltip behavior. This is evidence for the shared enum,
  **not** context layer positioning or geometry.

## Remaining requirements / exact prerequisites

- **useLayer:01 — BLOCKED:** the shared public hook/controller and its renderer
  are absent. Prerequisite: supply/port the upstream-owned context/fixed hook
  runtime and public render/trigger API under `src/layer/`, with exports through
  `src/lib.rs`. No context trigger or fixed-coordinate/ref assertion can run
  through the current public API.
- **useLayer:02 — partial, BLOCKED:** placement enum/default are covered above.
  Prerequisite: the context renderer and alignment API, then executable
  above/below/start/end × start/center/end assertions through that hook. No
  alignment or positioning behavior is established by enum tests.
- **useLayer:03 — BLOCKED:** prerequisite is the shared context renderer with
  anchor/custom selection, anchor wiring, and caller-style merging. No current
  hook assertion checks ignored placement/alignment, caller insets/anchor-size,
  or caller-owned RTL.
- **useLayer:04 — BLOCKED:** prerequisite is that renderer with numeric/CSS
  offsets, UA-margin reset, flip-safe placement margins/fallbacks and div/span
  selection. No current hook assertion measures flush/offset gaps or a flipped
  offset, or checks the rendered tag.

This is a missing foundational runtime dependency, not a request to replace it
with a second partial Popover. No placeholder hook, source-text test, or test
that purports to prove absent behavior was added. Parent closure remains with
the coordinator.

Pinned appearance is independently **BLOCKED**: reproducible pinned useLayer
reference captures (viewport, direction, theme, fonts and animation state) and
an executable comparison of actual rendered images against those captures are
missing. Prerequisite: provide those captures or authorize their generation,
then add an actual output comparison. DOM/SSR/geometry checks do not establish
visual parity. No device or spoken-output checks are claimed.

Local checks: standalone rustfmt on `tests/use_layer_closure.rs`, JSON parsing,
and `git diff --check`. Cargo, Chrome, services, Rust test execution and browser
execution were not run; shared verification is coordinator-owned. No useLayer
browser suite is declared because no executable useLayer fixture exists.
