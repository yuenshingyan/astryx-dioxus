# Token checkpoint

## Token-closure-01: remaining prop and semantic contracts

Reviewed AGENTS.md, recovery notes, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast routing only).
Re-read pinned `Token.tsx` (verified blob
`174c7fa8759f0021bf1806df365fae950e029817`), `TokenLink.tsx`, and
`Token.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`, then inspected
current Token rendering, surface delegation, CSS, examples and focused tests.
The assigned behavior already exists; no production code or styles changed.

- Added SSR coverage for all 132 size/color/disabled/hidden combinations and
  a plain default metadata token without an implicit action or tab stop.
- Extended `token` browser coverage to focus both disabled controls, send native
  Enter/Space, click each, and assert the callback readout stays unchanged.
  Added an assertion that the clickable span contains a real button with
  transparent background, no border and inherited text color.
- Retained existing AX name/description, shared provider/safe URL, slot order,
  computed palette/size, ellipsis and RTL range-geometry assertions.
- Reused the existing executable `token_closure` suite and its reproducible
  pinned React fixture for twelve light/dark pixel comparisons (RGB delta 3,
  1% painted-pixel budget). DOM checks alone are not appearance evidence.
  The catalog fixture covers medium tokens; small/large dimensions are checked
  separately, not claimed as screenshot parity.

Local checks: direct rustfmt, JavaScript syntax, evidence JSON parsing, fixture
pin/recipe integrity, and diff whitespace. Cargo and Chrome were not run, as
instructed. The coordinator must execute `token` and `token_closure` Rust/browser
suites; this pass does not claim runtime success, manual device checks, spoken
output, or modified/provider-routed browser navigation. Parent closure remains
with the coordinator.

`src/token/` adds static, clickable, link, and link-with-remove tokens. The primary control and Remove are siblings. Disabled controls retain their tab stops, and disabled links have no destination. The component uses shared link rendering, URL validation, text direction, and press feedback. Custom color identifiers are reflected without built-in paint.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Token.tsx` (Git blob `174c7fa8759f0021bf1806df365fae950e029817`), `TokenLink.tsx`, the Token spec, and six catalog templates. Showcase icons are local illustrations. Tokenizer naming-context integration is not ported.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified all eleven tone identifiers, primary and nested action separation, disabled focus and activation suppression, and ordinary link delegation. MetadataList and showcase navigation regressions passed. Modified clicks, router adapters, touch, published screenshot parity, and manual assistive technology were not independently verified. The migration checklist remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8136 node tests/token.browser.mjs
```

## Follow-up: disabled destination in a button trigger context

The supplied `Token.tsx` and `Token.spec.md` were verified byte-for-byte against the pinned revision above (`Token.spec.md` Git blob `66dda03dd84f56365aa4f72c1438381adbdf25e1`). Under ORD1, a disabled destination yields to an inherited button role even without an explicit click callback. Token now renders its inner button with `aria-disabled="true"`, without removing its tab stop; an enabled destination still wins, and a disabled destination with no button role still renders as a focusable link without `href`.

`tests/token.rs` covers the rendered enabled and disabled structures. This follow-up does not verify browser focus, activation, or assistive technology; the checklist stays open.

## Follow-up: hidden labels, action descriptions, and interactive examples

Compared `Token.tsx`, `TokenLink.tsx`, the English Token and Link API docs,
`utils/textDirection.ts`, and the six Token templates and their metadata at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **Token:01–04:** Source comparison confirms the existing three sizes, eleven
  tones, disabled opacity and action guards, root/inner control structures, safe
  navigation rule, slot order, and isolated ellipsis label. A hidden label now
  explicitly names the action, so trailing content does not become part of an
  icon-only link's name. Wrapped actions receive caller naming and popup
  attributes and the `description` prop on the focus target; the documented
  root `aria-description` remains. Still to verify: runtime size/tone and
  disabled rendering, keyboard and touch activation, accessible names and
  descriptions with assistive technology, modified and provider-routed link
  clicks, and ellipsis/character order in constrained RTL layouts.
- **Token:05, 07–09:** Existing examples cover Default/Removable/Design,
  eleven colors in both states, count/status badges, and category icons.
  The combined showcase uses local glyphs and its own row spacing instead of
  the original catalog layout. Rendered comparison with the catalog remains open.
- **Token:06, 10:** The clickable example now shows category details; the
  removable example dismisses active filters or selected recipients and lets
  the user undo removals in reverse order. The pinned templates use no-op
  callbacks for these actions; detail display and undo are local showcase
  behavior. Browser checks for pointer/keyboard activation, details, removal,
  undo, and rendered layout remain open.

New SSR assertions cover hidden-link naming and wrapped action descriptions.
Rust formatting, whitespace, and the CSS bundle check were run for that follow-up;
Cargo builds, SSR tests, and browser checks were left to the coordinator.

## agent-09 checklist pass

Re-read pinned `Token.tsx`, `TokenLink.tsx`, the Token contract and API doc, and
all six catalog templates with their titles.

**Implemented**

- **Token:01:** Removed the higher-specificity fallback that was overriding all
  ten non-default built-in palettes. Each built-in now selects its own shared
  paint tokens; custom identifiers still receive no default paint.
- **Token:05–10:** Exposed all six named examples with the catalog titles and
  Stack layouts. Kept the existing content, local glyphs, category details,
  and reverse-order undo. Added separate size, hidden-label, overflow, and RTL
  probes without changing the catalog examples.

**Verification only**

- **Token:01–04:** Kept the existing size/default mapping, disabled and hidden
  behavior, navigation and action structures, slot order, descriptions, and
  label direction logic. Added SSR assertions for the default structure and
  slot order, and safe/enabled-only LinkProvider delegation. Added browser
  assertions for computed tone paint in both states, heights, the hidden
  action's accessible name/description, RTL character order, and overflow.
- **Token:06, 10:** Added browser assertions for category details and undo
  across both removal groups. Catalog screenshot comparison, modified and
  provider-routed clicks in a browser, touch, and manual assistive-technology
  checks remain open.

**Blocked / deferred**

- No implementation blocker in the assigned paths. The coordinator owns
  `assets/astryx.css` regeneration and all Rust builds, SSR and browser
  execution. This pass ran only targeted Rust formatting, JavaScript syntax,
  and diff whitespace checks. The checklist remains open.

## Token-closure-05: catalog recipes

The four recipes already present in the showcase retain their existing behavior.
`TokenShowcase` now uses the pinned template’s Heroicons tag artwork rather than
an approximation. `tests/token_closure.browser.mjs` checks the catalog headings,
recipe content and states, keyboard and pointer details activation, and trailing
badge placement. It also compares separate light/dark recipe screenshots to
an offline fixture rendered from the exact pinned React templates, StyleX CSS,
and Neutral theme. See [fixture regeneration](../tests/fixtures/token-closure/README.md).
The details readout is a local addition, tested separately from the idle raster.
The browser run is pending coordinator verification; parent closure stays open.

### Integration repair: native pointer readiness

The coordinator's check at `7525caf22b81fd2e8d379d8c6df27000aeea501d`
passed all seven `token` Rust tests and the `token` browser suite, but
`token_closure` timed out waiting for the first Bug details readout. It did not
reach the raster comparisons. The closure suite previously dispatched pointer
input immediately after scrolling, without activating the target, waiting for
fonts/layout, or checking which element occupied the coordinates.

The test now brings its own page to the foreground, checks document focus,
waits for font readiness and two animation frames after scrolling, and asserts
that `elementFromPoint` hits the intended button (or its label) before sending
native mouse movement/press/release. An obstructed target fails with its hit
markup and coordinates rather than a misleading details timeout. The exact
four details assertions and eight raster comparisons remain unchanged; there
are no activation retries or synthetic-click fallbacks. Production behavior
and the pinned fixture are unchanged.

Reviewed the supplied saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
it changes Stack Toast suite routing, not Token. Also re-read recovery notes and
the four pinned Token template sources and metadata. Local verification for
this repair is JavaScript syntax and diff whitespace only. Cargo and Chrome
were not run, per assignment; coordinator rerun is required to establish that
the native-input failure is resolved and to evaluate the raster comparisons.

## Token-closure-09: entity glyphs and undoable selections

Reviewed AGENTS.md, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast routing only).
Read pinned Token implementation/contract and the TokenIcon/TokenRemovable
sources and metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **Token:09:** Replaced the Icon recipe's approximate illustrations with its
  original Heroicons 2.2.0 User, Star, Tag, and ShieldCheck artwork. Preserved
  labels, tones, ordering and Stack layout. Added a stable recipe ID.
- **Token:10:** Removal and LIFO undo already exist; no reusable Token code or
  removal behavior changed. Extended browser coverage from two synthetic
  removals to all six selections via native Enter/Space, exact remaining lists
  and last-removed readouts, complete reverse-order restoration, disabled Undo
  at empty history, and a second native-pointer removal/keyboard-undo cycle.
- Added `token_closure` SSR tests for decorative leading glyphs and the initial
  six named removals/empty history. Extended the existing browser suite's
  offline pixel comparison to both recipes in light and dark (twelve total
  comparisons). Only the local Undo group is omitted from the pinned removable
  idle capture; its behavior is tested separately.

Regenerated the fixture from a clean pinned source archive with Node 22.23.2,
pnpm 11.10.0 and the frozen upstream dependencies. The generator verifies all
six template blob hashes. A local integrity check confirmed unchanged CSS,
pin, and first-four recipe markup, plus six recipes in each theme mode.
No project dependency was added, and no generated stylesheet was edited.

Local checks: direct rustfmt on changed Rust files, JavaScript syntax checks,
fixture generation/integrity, JSON parsing, and diff whitespace. Cargo, SSR
execution, and Chrome were deliberately not run per assignment. The coordinator
must run `token` and `token_closure` Rust/browser suites before asserting visual
parity or behavioral verification. No manual device or spoken-output checks
are claimed; parent closure remains with the coordinator.

### Token-closure-09 integration repair

At integration checkpoint `69150e9b9fefb432413bbe92319b8d67de6e3437`,
all nine focused Rust tests and the `token` browser suite passed. The closure
suite reported only the removable idle rasters outside the unchanged 1% budget:
254/14822 light and 238/14813 dark pixels exceeded RGB delta 3.

Re-read the pinned Token implementation, Icon/Removable templates and metadata,
fixture markup, recovery notes, and saved result. The port's Remove artwork was
a bare fixed-pixel SVG with two diagonals in one path; upstream renders a
shared extra-small decorative Icon containing two separate Lucide paths.
Matched that structure, inherited color, 1em SVG dimensions, and round joins.
Removal and undo logic, fixtures, capture frames and pixel thresholds are
unchanged. The existing removable SSR test now checks all six extra-small
icons and exact separate paths; the browser suite checks all six decorative
12px SVGs, stroke width/joins and paths before the existing raster comparisons.

Ran direct rustfmt, JavaScript syntax and diff whitespace checks. Cargo and
Chrome were not run as instructed. This fixes an identified source mismatch;
confirmation that it resolves the raster failure requires the coordinator's
`token` and `token_closure` Rust/browser rerun. No manual device or spoken-output
verification is claimed.
