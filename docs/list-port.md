# List port

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/List/List.tsx`, `ListContext.tsx`, `ListItem.tsx`, `listLayoutUpdates.ts`, `listReorderContext.ts`, and the five recipes in `packages/cli/assets/templates/blocks/components/List/`.

## Implemented in this assignment

- **List:04–06**: List edge rules consume the nearest supported container's logical insets, without counting additional padding in intervening elements. A bleed row fills the list inline without cancelling the host's block padding. At a direct Card or rounded Dialog boundary the first and last rows take the remaining corner radius, except at the start when the List has a header. A nested Drawer, Popover, or automatically padded Layout region blocks the outer inset. Without a padding-sharing host, outset and bleed use padded geometry.
- **List:07 (theme)**: `--astryx-item-padding-inline` replaces the normal density or flush item inset. Outset uses that inset for its reach; bleed still respects the container's minimum content inset.
- **List:14–18**: `examples/showcase/list.rs` exposes **List — Basic**, **List — Bulleted Features**, **List — Message List**, **List — Ordered Steps**, and **List**. The Message List uses real 40px Avatar and Badge components. Its rows are static pending Item's action surface; it does not simulate activation with a no-op click handler.

## Existing behavior and verification still needed

- **List:01–03**: Existing density settings, divider spacing, header naming, native `ul`/`ol` with explicit `role="list"`, decorative markers, and custom ordered start were retained. Added coverage for defaults, a negative start, and an ordered list spanning a change in digit count. Bare caller-owned `li` rows still span both tracks of a decimal list; List does not draw custom markers in them or own their Tab order.
- **List:08 (static), List:13 (static)**: Updates without an animation handle remain immediate. ListItem still delegates static label, description, and start/end slots to Item. List still clips inline overflow without introducing a scroll container.
- **Verification only**: Run the coordinator's stylesheet bundle, Rust/WASM checks, and `tests/list.browser.mjs` / `tests/list_item.browser.mjs`. Still needed: rendered comparisons with the pinned examples, manual assistive technology, and cross-engine geometry (especially RTL, asymmetric padding, nested hosts, and the supported Dialog, BottomSheet, Section, and ScrollableArea hosts). No browser or Rust build was run for this assignment.

## Closure assignment List-closure-01

Reviewed the saved baseline `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the recovered `e0454060` / saved `6175572b`
ListItem showcase contributions before adding tests. Current `src/list/`,
`src/item/component.rs`, List showcase, and existing List suites match that
baseline. No production, stylesheet, or example changes were needed.

Re-fetched the pinned List source/spec, ListItem source and Item source at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Git blob IDs:
List `8fba297c4b35125380a641ec851b1419de72d546`, spec
`6da3048131f681eebd74b590df4090496de7ff8d`, ListItem
`e21993d1e4c317d28a66700cf8b786db10e154c7`, Item
`33a18f0c2710315510d38ea5edbbb9460bfbc4bc`.

- **List:01**: `list_settings_reach_every_row_in_all_density_divider_marker_edge_combinations`
  asserts density on the list and both rows across all 96 combinations.
  `list_closure.browser` compares block padding against 4/8/12px for
  compact/balanced/spacious, independently of edge, dividers and direction.
  **44px interactive target remains BLOCKED**: upstream ListItem attaches
  `useTouchHitArea` only for enabled onClick/href/interactiveRef rows; shared
  Item and Rust ListItem have no equivalent action surface. Prerequisite is
  Item-owned action/delegation support in `src/item/component.rs` (outside
  this assignment's allowed paths), then ListItem forwarding and attachment
  to the existing `src/utils/touch_hit_area.rs` owner. Only then can tests
  assert coarse-pointer reach toward 44px, neighbor clamping, actual hit
  routing and unchanged visible geometry against a fine-pointer baseline.
- **List:02**: The same Rust matrix asserts divider omission/presence on
  the list and both row classes. `list_closure.browser` compares 2px versus
  zero gap and 1px divider borders only between rows, never after the last.
  `list_headers_have_distinct_ids_and_override_only_their_own_list_name`
  checks separate header IDs, association with header text, consumer-name
  override only with a header, preserved caller name without a header and
  no naming attribute for an unnamed list. Existing `list.browser` checks
  the accessible list name `Setup resources` in the AX tree.
- **List:03**: The matrix asserts native ul/ol, explicit list role, all four
  marker settings, decorative marker hiding and native default start 1.
  `ordered_starts_accept_signed_boundaries_without_limiting_row_count`
  checks 137 rows at six starts including zero, negative, 98, and both i32
  boundaries, exact counter reset without subtraction overflow, and native
  start omission only for 1. Existing `list` covers mixed caller-owned li
  rows and 105 rows across digit counts. This is not shared counter-column
  alignment evidence (that remains the separate Item-owner blocker below).
- **List:04**: The matrix checks all four edges, including padded default
  in existing `list_defaults_are_unordered_balanced_padded_and_undivided`.
  `list_closure.browser` compares row start/end and first-content starts
  against explicit expected offsets for 192 probes: label, circle marker,
  real showcase SVG icon, and Avatar; all densities/edges/divider states in
  LTR and RTL with asymmetric 24px/32px host insets. It asserts leading
  anatomy, not the label, sits on the host content line for flush/outset/bleed.
  The probes clone actual rendered rows and change their CSS settings;
  Rust independently verifies the prop-to-markup inheritance. Existing
  `list.browser` covers themed and unsupported-host geometry.

These are SSR, accessibility-tree and CSS geometry assertions, **not pinned
visual comparisons**. No reproducible List reference captures or runnable
port/reference image comparison were found in the saved contribution or
`tests/fixtures/`. Pinned appearance closure is **BLOCKED** on original
captures at the pinned revision with viewport, DPR, theme, fonts, state and
capture recipe metadata, plus an executable comparison of actual port output
against those references. No visual parity is claimed.

Ran standalone `rustfmt --edition 2024 tests/list_closure.rs`, syntax checks
for `tests/list.browser.mjs` and `tests/list_closure.browser.mjs`, evidence
JSON parsing and `git diff --check`. Cargo, Chrome, services, full shared
checks and raster comparisons were not run, as requested. Coordinator suites:
`list`, `list_closure` (Rust), `list.browser`, `list_closure.browser` (browser).
No manual device or spoken-output checks are claimed. Parent closure remains
with the coordinator.

## Closure assignment List-closure-05

Reviewed saved baseline `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, recovery `e0454060` and saved `6175572b`.
Current List production and showcase files match the saved baseline. Re-fetched
List.tsx, List.spec.md and listLayoutUpdates.ts at the pinned revision; List
and spec blob IDs match those recorded above. No production or CSS changes
were needed for existing static behavior.

Extended executable suites `list_closure` and `list_closure.browser`:

- **List:05:** `only_bleed_publishes_corner_handoff_on_the_container_child`
  checks all four edges with/without a header, including the wrapper versus
  native-list corner attribute. Browser `themesAndCorners.corners` assertions
  compare both logical start/end radii against 16px/14px (20px host radius
  less retained 4px/6px block padding), zero for interior rows, and zero when
  preceding/following siblings remove the relevant boundary. Existing
  `list.browser` checks the header suppresses only the start corner, flush
  offsets, outset reach and bleed reaching both container edges. Existing
  `list_closure.browser` checks divider borders and logical geometry in RTL.
- **List:06:** Browser `bridges` compares 82 computed margin pairs: nearest
  Card/Section/Dialog/BottomSheet/explicit Layout/ScrollableArea CSS hosts,
  nested inside a differently padded outer Card; LTR/RTL; outset/bleed;
  with/without 7px intervening wrapper padding. Supported hosts must read
  -12px/-20px (Dialog -10px/-10px), not the outer -40px/-48px or wrapper
  padding. Drawer, automatic LayoutContent/LayoutPanel and Popover reset to
  zero; standalone also reads zero. These deliberately configured CSS bridge
  probes do **not** establish full host-component applied-padding publication,
  overlay lifecycle or scroll interaction correctness.
- **List:07:** Browser `themesAndCorners.themes` compares actual inline row
  padding in all four modes, both directions, at 5px and 40px theme overrides;
  flush takes the theme value, and bleed keeps the maximum of theme and each
  host inset. Deprecated alias/explicit-edge precedence remains **BLOCKED**:
  approval is required to change public `ListProps.edge` from `ListEdge` to
  an omission-preserving type such as `Option<ListEdge>`, then implement and
  test the alias and explicit-Padded precedence. No inert alias was added.
- **List:08:**
  `reconciliation_keys_without_a_layout_handle_do_not_hold_insert_remove_or_reorder`
  updates a live VirtualDom, asserting exact row order/count on the next render
  and no held/inert/animated row markup. Dioxus reconciliation keys are not
  upstream `itemKey`. Existing `list_item_closure` tests the unkeyed path with
  `unkeyed_list_items_insert_reorder_and_remove_on_the_next_render_without_handles`.
  These are SSR updates, not browser timing assertions. Keyed shared motion
  and reduced-motion travel removal remain **BLOCKED** on the shared
  animated-layout owner and hook/export paths listed below (outside allowed
  paths), followed by List snapshot/identity integration and browser timing
  comparisons with normal and reduced motion.

Full appearance closure for :05–07 remains **BLOCKED**: no reproducible pinned
List reference captures or runnable port/reference raster comparison were
found. Prerequisites: original captures at the pin with viewport, DPR, theme,
fonts, state and capture recipe metadata, plus a test comparing actual port
output with those captures. Geometry/DOM checks do not prove visual parity.
Highlight paint also requires shared Item's action/selected state support in
`src/item/component.rs`; static row-box geometry alone cannot verify it.

Ran standalone rustfmt on `tests/list_closure.rs`, Node syntax checks on
`tests/list.browser.mjs` and `tests/list_closure.browser.mjs`, evidence JSON
parsing and `git diff --check`. Cargo, Chrome, services, full shared suites,
manual device checks and spoken-output checks were not run. Coordinator suites:
`list`, `list_closure`, `list_item_closure` (Rust), `list.browser`,
`list_closure.browser` (browser). Parent closure remains with the coordinator.

## Closure assignment List-closure-09

Reviewed `AGENTS.md`, both List port notes, saved baseline
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, `docs/queue-recovery.md`,
and recovery `e0454060` / saved `6175572b`. Current `src/list/`, List showcase,
`tests/list.rs` and `tests/list.browser.mjs` have no diff from that baseline.
No production code was changed: List remains static, with no `reorderable`
prop, and ListItem has neither `itemKey` nor disabled-state forwarding.

Re-fetched the pinned List source/spec and reorder sources from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. List/spec/ListItem hashes match
those above. Additional Git blob IDs: `reorderable/createReorderable.ts`
`5622dcea0541f638b752e56c93033a74245e7f29`, `List/listReorderContext.ts`
`3b18fd378668f7bcceb34e8374242e466d04087b`, `List/listReorderEngine.tsx`
`0e0c6c8017808ed478e113ffc3335e8bee3f4486`, `List/ListReorderHandle.tsx`
`d13bff27873b55be77f51a07e63da55b70838345`, `List/ListReorderTouch.ts`
`d50ca84e5823a56f6166cb8960fe3dfe08979065`.

- **List:09 — BLOCKED.** There is no shared Reorderable module or root export.
  Upstream's factory owns the callback, eligibility and programmatic entry API;
  the engine stays List-owned. Prerequisite: permission to implement
  `src/reorderable/create_reorderable.rs`, `src/reorderable/mod.rs`, and register
  and re-export them in `src/lib.rs`, all outside this assignment's allowlist.
  Then integrate List sessions, explicit row identity and fixed-row bounds in
  `src/list/`, with caller-applied `{key,to}` assertions. A List-local public
  factory would violate ownership; no inert props were added.
- **List:10 — BLOCKED.** The missing adapter/session prevents meaningful
  hold-versus-flick, immediate mouse pickup, pointer-copy, insertion-line,
  edge-scroll, exactly-one-drop, cancellation and pointer-specific settlement
  tests. Prerequisite: the above shared adapter and List-owned engine/handle/
  touch integration, using upstream shared motion/gesture owners rather than
  inventing a static CSS substitute. No gesture or animation is claimed.
- **List:11 — BLOCKED.** There is no handle or reorder mode. Prerequisite:
  the shared adapter and List session/handle integration, followed by executable
  click/Space/Enter `aria-pressed`, per-arrow caller-commit, and Escape/second
  activation tests that assert committed order is retained.
- **List:12 — BLOCKED.** Catalog announcement strings exist but no reorder
  session consumes them. Prerequisite: the adapter's `start(key)`, List-owned
  handle/hint/session, and Item-owned disabled-state forwarding in
  `src/item/component.rs` (also outside allowed paths), then assertions of
  committed position/neighbors, fixed-row refusal, tap Move/Done, caller-start
  focus and disabled focusable/inert behavior. Strings alone are not evidence
  of announcements; no spoken output is claimed.

Extended existing executable Rust suite `list_closure`, test
`reconciliation_keys_without_a_layout_handle_do_not_hold_insert_remove_or_reorder`,
to assert no `<button`, `aria-pressed` or `data-astryx-reordering` across its
three caller-driven keyed orders. Existing assertions compare row count/order
and absence of item identity, transforms and held rows. This verifies only the
non-opted-in static path, not any positive :09–12 behavior. Existing executable
browser suite `list.browser` asserts native row stacking, caller Tab order and
list AX naming; it does not test reordering. Positive reorder tests cannot
execute against the absent APIs and were not replaced with source-text tests.

Pinned appearance remains BLOCKED on reproducible original captures at the pin
(viewport, DPR, theme, fonts, state and capture recipe metadata), and an
executable comparison of actual port output against those references. No such
List reorder captures/comparison were found. DOM assertions are not visual parity.

Ran standalone rustfmt on `tests/list_closure.rs`, Node syntax checks on
`tests/list.browser.mjs` and `tests/list_closure.browser.mjs`, evidence JSON
parsing and `git diff --check`. Cargo, Chrome, services, shared suites, raster
comparisons and manual device checks were not run. Coordinator suites:
`list`, `list_closure` (Rust), `list.browser`, `list_closure.browser` (browser).
Parent closure remains with the coordinator.

## Closure assignment List-closure-13

Reviewed `AGENTS.md`, both component port notes, saved baseline
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes and the
`e0454060` / `6175572b` saved ListItem contributions. Current List, shared Item
and List recipes have no diff from that baseline. No production, stylesheet
or showcase changes were needed for the existing static content.

Re-fetched List.tsx, ListItem.tsx, List.spec.md and the three assigned recipes
from Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Source/spec
hashes match those above; recipe Git blob IDs: Basic
`ea2845f5d02b17b8f124c1e286c0d8ec88e28093`, Bulleted Features
`54124a1aeda962401821cc08cfa55cc5722070df`, Message List
`bc14bc8d697937058372a4fca8814a32fb1133f4`.

- **List:13 — partial, BLOCKED.** Added Rust test
  `list_item_children_keep_start_label_description_end_order_without_a_row_action`
  in executable suite `list`: exact ordered slot/label/description content,
  one native li, one caller-owned button, no row anchor or tabindex. Existing
  `list_item` verifies inherited settings and rich versus string content.
  Existing `list.browser` asserts computed overflowX is clip. Neither that CSS
  check nor static slot markup verifies swipe clipping or distinguishes real
  interactive row paint/activation. Prerequisite: shared Item action surface in
  `src/item/component.rs`, plus Swipe-owned runtime and registration/export
  (`src/swipe/`, `src/lib.rs`), outside allowed paths, then ListItem forwarding
  and actual interaction/translated-row clipping tests. No local substitute added.
- **List:14 — partial.** Extended `list.browser`'s recipe `assert.deepEqual`
  to compare all three ordered settings labels/descriptions, native li roots,
  and absence of focus targets in Basic.
- **List:15 — partial.** The same assertion compares all three feature labels,
  disc kind, decorative aria-hidden markers and computed 6px circular filled
  pseudo-elements using the marker's text color.
- **List:16 — partial, BLOCKED.** The assertion now compares all ordered sender
  names and exact preview strings, Avatar accessible names and 40x40 geometry,
  unread badges 2/absent/5, exact start/content/end anatomy and divider widths
  1/1/0px. Upstream gives all three rows onClick; Item action/press support in
  `src/item/component.rs` is required before forwarding genuine row actions.

Full pinned appearance closure for :14–16 remains **BLOCKED**. No reproducible
List reference captures or executable port/reference image comparison were
found in the saved result or fixtures. Exact prerequisite: original captures
at the pin with viewport, DPR, theme, fonts, state and capture recipe metadata,
plus an executable raster comparison of actual port output. The new DOM and
computed-style assertions do not prove visual parity. No manual device or
spoken-output checks are claimed; parent closure remains with the coordinator.

Ran standalone rustfmt on `tests/list.rs`, Node syntax check on
`tests/list.browser.mjs`, evidence JSON parsing and `git diff --check`.
Cargo, Chrome, services, full shared checks and raster comparisons were not run,
as instructed. Coordinator executable suites: `list`, `list_item` (Rust),
`list.browser` (browser). New assertions await the coordinator's execution.

## Closure assignment List-closure-17

Reviewed `AGENTS.md`, both port notes, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, `docs/queue-recovery.md`,
and the recovered `e0454060` / saved `6175572b` ListItem contributions.
Current `src/list/` and `examples/showcase/list.rs` match the saved baseline.
Both assigned static recipes already exist; no production, example or CSS
changes were needed.

Re-fetched List.tsx, ListItem.tsx, List.spec.md and both assigned CLI recipes
from Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Source/spec blob IDs match those above. Recipe Git blob IDs:
`ListOrderedSteps.tsx` `fef732e960573b8cba29ad56e14abe43c54f58f4`,
`ListShowcase.tsx` `f0c608ce638796c9ff0a60421db64f19bbef6e8c`.
Neither upstream recipe has row actions or selected/disabled states.

Extended existing executable browser suite `list.browser`:

- **List:17:** `assert.deepEqual(assignedRecipes.steps)` compares all three
  ordered instruction labels and exact descriptions, OL/LI semantics and list
  role, balanced/padded/no-divider defaults, absent explicit start, no controls,
  decorative decimal markers, generated counter content and per-row increment.
  The counters-begin-at-one assertion checks reset to zero and positive stacked
  row geometry in source order. This verifies counter generation rules, not a
  rasterized reading of the digits. Existing Rust `list` tests native starts,
  mixed native/ListItem rows without row focus, and signed/long counters.
- **List:18:** `assert.deepEqual(assignedRecipes.showcase)` compares all three
  ordered source labels/descriptions, UL/LI and list role, default density/edge,
  absent markers/dividers/start, no controls and no counter increments.
  Existing Rust `list_defaults_are_unordered_balanced_padded_and_undivided`
  verifies the underlying default contract.

**Both remain BLOCKED for pinned appearance closure.** No reproducible original
captures or runnable port/reference raster comparison were found for these
recipes. Exact prerequisite: original captures at the pin with viewport, DPR,
theme, fonts, state and capture recipe metadata, plus an executable comparison
of actual port output with those references. DOM, counter-style and geometry
checks do not prove visual parity. No manual device or spoken-output checks
are claimed. Parent closure remains with the coordinator.

Ran Node syntax check on `tests/list.browser.mjs`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, services, shared suites and raster comparisons
were not run, as instructed. Coordinator executable suites: `list` (Rust) and
`list.browser` (browser); the new assertions await their execution.

## Blocked implementation

- **List:01 (44px interactive target), List:13 (interactive and swipe rows), List:16 (message row activation)**: `src/item/component.rs` must supply the native action surface, associated state and accessible name, and the swipe integration. The shared touch geometry controller already exists at `src/utils/touch_hit_area.rs`; it needs an actual row action to extend. See [ListItem](list-item-port.md).
- **List:03 (shared counter column)**: Current counters can grow but do not share one intrinsic track across rows. The missing Item-owned content track must group label and optional start/end slots without altering their layout or ownership. That requires changes to `src/item/component.rs`.
- **List:07 (deprecated `edgeCompensation: 'inline'`)**: The existing public `ListProps.edge` is a `ListEdge`; an omitted edge and an explicit `Padded` are indistinguishable. Upstream precedence needs a public prop change (e.g. `Option<ListEdge>` in `src/list/component.rs`) and approval before changing the direct `ListProps` API.
- **List:08 (animated updates)**: The shared, opt-in layout handle must live outside List, in `src/motion/animated_layout.rs` and `src/hooks/use_animated_layout.rs`, with registration/export in `src/hooks/mod.rs` and `src/lib.rs`. The List-side snapshot adapter and keyed rows depend on that handle; a List-only motion switch would not coordinate movement through the caller's container.
- **List:09–12**: The public reorder adapter belongs in `src/reorderable/create_reorderable.rs` and `src/reorderable/mod.rs`, re-exported by `src/lib.rs`. List owns the session/handle integration, but cannot ship the requested API inside the allowed paths. That leaves caller-owned commits, fixed rows, pointer drag and cancellation, keyboard/tap mode, announcements, and programmatic `start(key)` open.
