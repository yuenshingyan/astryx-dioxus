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

## useLayer-closure-05: direction, lifecycle, and hosting audit

Assignment `useLayer-closure-05` (agent-06), requirements :05–:08. Re-read
`AGENTS.md`, the LayerProvider notes, and recovery notes; reviewed the complete
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier
routing only). Re-fetched and read the complete pinned `useLayer.tsx` and
`useLayer.doc.mjs`; their blob hashes match the reference above. Also read pinned
`Layer/layerHost.ts` for unsafe-host resolution.

Current inspection of `src/layer/use_layer.rs`, `src/layer/mod.rs`,
`src/layer/layer_scoped_context.rs`, `src/lib.rs` and tracked hook/example/test
paths confirms that the public hook is still absent. Only `LayerPlacement` is
exported from the use_layer module. `LayerContentBoundary` resets provider
contexts, not DOM hosting. There is no context renderer, controller, inert
marker, mount resolver, or useLayer browser fixture. No production code changed.
No additional test can exercise these missing public behaviors; enum assertions
or a standalone JS simulation would not verify them.

- **useLayer:05 — BLOCKED:** upstream `getPositionArea` uses `self-*` logical
  keywords against inherited/preserved layer direction; `getPositionTryFallbacks`
  tries flips then alignment-axis spans/slides. Prerequisite: port the shared
  context renderer/anchor wiring and fallback runtime, then exercise actual
  inherited LTR/RTL placement, forced opposite-side overflow, and centered slide
  with bounding-box assertions. Existing `layer_provider` browser assertions
  `bottom reserve flips the panel above` and `inline-end reserve follows RTL`
  exercise Popover reservation behavior only, not this hook or centered slides.
- **useLayer:06 — BLOCKED:** no hook options or `show`/`hide`/`isOpen` controller
  exist. Prerequisite: shared native manual/auto popover lifecycle with toggle
  reconciliation and callback ownership, then assert default manual persistence,
  native auto outside dismissal, state transitions, and exact callback counts
  through the public hook. No current assertion covers this contract.
- **useLayer:07 — BLOCKED:** no lazy mount option or context mount slot exists.
  Prerequisite: shared marker-backed slot and mount resolution lifecycle, then
  assert default post-hydration closed DOM retention versus lazy first-show
  mounting and hide unmounting, with the same marker retained. No current
  assertion covers these mount transitions.
- **useLayer:08 — BLOCKED:** no template marker or corrective portal resolver
  exists. Prerequisite: public context renderer with SSR/client marker parity
  and a renderer-owned portal to the nearest safe ancestor outside the unsafe
  chain, preserving dialog boundaries and writing context. Then compare actual
  server/hydrating markup and test safe inline hosts plus paragraphs, links,
  buttons, inline and restricted structures (including a safe div inside an
  unsafe ancestor). No current assertion establishes hosting or hydration parity.

Declared existing executable suite for coordinator execution: Rust
`use_layer_closure`, whose
`shared_placement_defaults_to_source_above_not_popover_below` asserts enum
`Above` and spelling `above` only. It is baseline evidence, not completion of
:05–:08. No useLayer browser suite is declared because there is no runnable
fixture. No placeholder suite or implementation was added.

Pinned appearance remains **BLOCKED**: supply reproducible reference images
from the pinned implementation with viewport/direction/theme/font/animation
metadata (or authorize their generation), plus the hook runtime/fixture needed
for an executable rendered-image comparison. Neither DOM checks nor geometry
assertions prove visual parity. No manual device or spoken-output checks are
claimed. Parent closure remains coordinator-owned.

Local checks for this audit: evidence JSON parsing, declared Rust suite path and
assertion-name validation, and `git diff --check`. Cargo, Chrome, browser/Rust
suite execution, background services, and the full shared checks were not run,
as requested; the coordinator owns execution.

## useLayer-closure-09: content, inheritance, and composition audit

Assignment `useLayer-closure-09` (agent-06), requirements :09–:12. Read
`AGENTS.md`, the README workflow, both Layer port notes and recovery notes.
Reviewed the full saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
only Stack Toast verifier routing changed; there is no hook work to recover.
Fetched and read the complete pinned `Layer/useLayer.tsx`, `useLayer.doc.mjs`,
`layerScopedContext.tsx` and `layerTextReset.stylex.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Hook/doc blob hashes match those
recorded above.

Inspected current `src/layer/use_layer.rs`, `src/layer/mod.rs`,
`src/layer/layer_scoped_context.rs`, public exports and tracked hook test/example
paths. The public module still exports only `LayerPlacement`; neither a
context/fixed hook/controller nor its render props or renderer exists. There
is no useLayer showcase or executable browser fixture. The separate
`LayerContentBoundary` resets contexts without a DOM wrapper, but is not a
hook renderer or body-text reset. Production code was not changed.

- **useLayer:09 — BLOCKED:** pinned `readPortalWritingContext` preserves only
  lost direction/writing-mode values, explicitly avoids custom-property
  snapshots, and uses the nearest safe host for live theme inheritance.
  `showPopoverElement` supplies an HTML trigger as the native invoker `source`
  for sequential focus order; native top-layer promotion escapes clipping and
  stacking independently of the host. Prerequisite: port the shared hook,
  safe-host mount resolver and native show runtime, then add a runnable fixture
  asserting live custom-property updates, JSX-position writing context, actual
  Tab order and hit-tested escape from clipping/stacking at inline and
  corrective-portal hosts. No existing enum or provider test verifies these.
- **useLayer:10 — BLOCKED:** pinned `renderContext` accepts arbitrary children,
  merges StyleX/class/inline styles (caller inline styles last), and forwards
  `role`, `aria-label`, `onMouseEnter` and `onMouseLeave` on the container.
  Prerequisite: shared public context/fixed render API with approved Rust
  styling adaptation and executable fixture, then assert rich child rendering,
  style precedence, accessible role/name and exact enter/leave callback behavior.
  Do not substitute standalone Popover behavior or a JS simulation.
- **useLayer:11 — partial supporting evidence, BLOCKED:** pinned context return
  publishes `anchorId`; both returns publish unique `id`. Both renderers apply
  `layerTextReset.reset` before consumer styles and wrap only their children in
  `LayerContentBoundary`. Existing Rust suite `button_group_complete` contains
  `layer_boundary_ends_surface_defaults_but_allows_new_inner_providers`: it
  asserts exactly two disabled/grouped members (outer and inner), one explicit
  high elevation, and an inner large size. Its
  `layer_boundary_resets_icon_defaults_without_discarding_application_routing`
  asserts retained application router markup, medium icon size `1.25rem` and
  absence of inherited large `1.5rem`. These assertions exercise the separate
  boundary only, not either absent hook mode. Prerequisite: shared renderer,
  unique IDs/anchor wiring and theme-body text reset, then assert unique sibling
  ARIA targets, anchor composition and body typography/group-owned state reset
  in **both** modes, retaining unrelated contexts and explicit props. The
  existing tests already cover the available boundary subset; no redundant
  boundary test was added or represented as hook completion.
- **useLayer:12 — BLOCKED:** pinned usage describes custom popovers, hover cards,
  tooltips and fixed-coordinate overlays, prefers higher-level APIs for standard
  cases, and assigns complete accessibility behavior to the caller. Prerequisite:
  the public context/fixed hook API and its runtime before adding four real,
  executable caller-owned pattern examples. There is no hook example to extend;
  documentation-only recipes or existing higher-level components would not
  demonstrate this hook. No placeholder examples were added.

Declared existing executable Rust suites for coordinator execution:
`button_group_complete` (the two boundary assertions above) and
`use_layer_closure` (`shared_placement_defaults_to_source_above_not_popover_below`
asserts `Above` and `above` only). Neither establishes the missing hook contract.
No useLayer browser suite is declared because no executable fixture exists.

Pinned appearance is independently **BLOCKED**: supply reproducible pinned
reference captures with viewport, direction/writing mode, theme, font and
animation metadata (or authorize their generation), and the hook fixture for an
actual rendered-image comparison. No DOM assertion, geometry check or source
inspection proves visual parity. No manual device or spoken-output check is
claimed. Parent closure remains coordinator-owned.

Local checks: JSON parsing, declared suite paths and assertion-name validation,
and `git diff --check`. Cargo, Chrome, Rust/browser suite execution, background
services and full shared checks were intentionally not run; execution belongs
to the coordinator.
