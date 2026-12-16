# useGridFocus verified contract

The nine canonical requirements (`useGridFocus:01–09`) are locally verified and
checked. The full-migration parent remains open. Integration advanced **211 → 212**
after both exact-head CI events and verified main integration in
[PR #496](https://github.com/yuenshingyan/astryx-dioxus/pull/496).

## Source and unchanged implementation

Inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/hooks/useGridFocus.{ts,doc.mjs,test.tsx}` and CLI-owned
`Hooks/useGridFocusHookUsage.{tsx,doc.mjs}`. Both cached templates were checked
against their pinned Git blobs. All three existing production Rust/JS files
remain unchanged. Calendar-specific `calendar_focus.js` remains separate.
No public API, dependency or owner boundary changed.

Saved selector/roving work from `536b3e58`/`4c4acb94663f32fe81b2a85149c8c89f929c0a51`
and helper work from `1d9b3bc3d4071a06a8e49e6c42f5af12e009f110` were recovered.
The failed closure-05 outcome and worker exit 143 remain historical. No applied
queue result was fabricated or hold released.

The missing Color Swatch Grid recipe now retains all sixteen source names/colors,
eight columns, resolved targets and separate focus/selection. Existing Card,
spacing and radius tokens supply its framing. Its first stop is promoted on
mount as in the template. The calendar demonstrates an explicit seed. Neither
example completes an independent Card or Calendar migration.

## Requirement evidence

- **01–03:** Required columns, default/custom selectors, preserved disabled/empty
  geometry, optional destination predicate and resolved/omitted focus targets.
  Compiled tests also cover live columns, invalid selectors and zero-column safety.
- **04:** Native Tab/Shift+Tab entry/exit, programmatic/native-pointer focus,
  predicate-only repair, caller-owned focus-only attributes, restoration of later
  caller values, observer cleanup and owner remount.
- **05–06:** Native arrows, RTL and live geometry, row/short-row Home/End and
  Ctrl+Home/End. Handled events stop parent propagation, while unrecognized or
  already-handled events retain their applicable ownership.
- **07–08:** Exact before/after column/offset payloads, current/removed/restored
  Rust callbacks, native page-key modifiers, and actual calendar month/year and
  cross-month focus transitions.
- **09:** Real Rust helper results and active elements at i32 extremes and skipped
  positions. Recovered direct-controller cases cover empty/all-ineligible grids,
  both ownership modes and no helper boundary callbacks. SSR/pre-mount is inert.

The regular showcase URL is mandatory. `examples/grid_focus.rs` supplies options
and markup to the existing hook, not a second implementation. Tests separate
synthetic direct-controller calls, native CDP input and explicitly simulated
queued observer deliveries. Focus emulation supplies a focused desktop document,
not physical keyboard/pointer hardware or speech evidence.

## Preserved corrections and extracted candidate

The original missing-mount failure and diagnostic corrections remain in
[`useGridFocus.json`](prerequisite-implementation/useGridFocus.json). CDP Enter
needed carriage-return text for activation. Editing an option correctly retained
focus in its input, so the test explicitly returns focus to the grid. An inactive
Chrome document changed activeElement without focusin, so both suites now require
an active/focus-emulated document. Assertions and budgets were not weakened.

That receipt describes the earlier local branch. This candidate starts directly
from published `212221ce`, excluding unrelated local Layer and private research
work. Its executed checks and fingerprint are recorded separately in
[`useGridFocus-publication.json`](prerequisite-implementation/useGridFocus-publication.json).

The existing Rust adaptation returns helper booleans, restores managed attributes
and invokes page callbacks with Dioxus handled-event metadata after prevention.
Full React event timing/identity or cleanup parity is not claimed. Independent
focus-indicator/recipe appearance and assistive-technology announcements remain
parent gates. AX/DOM names are not speech. Known unrelated ButtonGroup half-gap
and ProgressBar idle-layout failures are not repaired or relabelled passing.

Publication is verified: unchanged-head push/PR CI passed, checked/proposed/actual
trees matched, and MERGED state/fetched-main ancestry passed. Full Rust, all-target
Clippy and WASM passed in both CI events. [Publication proof](use-grid-focus-integration.json)
records the exact identities. No automatic retry, budget, comparator or diagnostic-
suppression change was introduced.
