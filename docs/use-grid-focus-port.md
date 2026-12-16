# useGridFocus local acceptance

The nine canonical requirements have current local evidence. The full migration
parent remains open. An isolated candidate subsequently passed exact-head push/PR
CI and verified main integration in [PR #496](https://github.com/yuenshingyan/astryx-dioxus/pull/496):
**211 → 212/261 integrated**. [Publication proof](use-grid-focus-integration.json)
records the identities. Unrelated local Layer work was excluded.

## Source and recovery

Inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/hooks/useGridFocus.{ts,doc.mjs,test.tsx}` and CLI-owned
`Hooks/useGridFocusHookUsage.{tsx,doc.mjs}`. The three existing Rust/JS production
files remain unchanged. No dependency, public API or owner boundary changed.
Calendar-specific `calendar_focus.js` remains separate and unchanged.

Saved `536b3e58`/`4c4acb94663f32fe81b2a85149c8c89f929c0a51` supplied additional
selector, predicate and roving cases. Saved
`1d9b3bc3d4071a06a8e49e6c42f5af12e009f110` supplied clamping and eligible-edge cases.
Those assertions were recovered without discarding existing tests. The failed
`useGridFocus-closure-05` outcome and original worker exit 143 remain historical;
current coordinator execution does not invent an applied queue result.

The previous browser test silently omitted its compiled calendar case without an
extra URL. Requiring the regular showcase URL exposed the missing mount.
Registration now includes focus-only, calendar and the missing pinned **Color
Swatch Grid** recipe. The recipe retains all sixteen original names/colors, eight
columns, resolved button targets and separate focus/selection behavior. It uses
existing spacing/radius/Card tokens. Its first stop is promoted on mount, as in
the source template; the calendar separately demonstrates an explicit seed.

## Canonical evidence

| ID | Observable evidence |
| --- | --- |
| `useGridFocus:01` | Required column constructor and exact default selector in SSR; direct default/custom selector cases; compiled live column changes, invalid selector and zero-column safe behavior. |
| `:02` | Disabled/empty positions retain geometry; native compiled vertical movement skips an empty position in the same column; predicate replacement, predicate-only repair and omitted predicate all exercised. |
| `:03` | Compiled resolved inner buttons own focus/tab stops, not wrappers; a separate compiled grid with no resolver focuses matched cells, including empty positions. |
| `:04` | Focus-only attributes remain caller-owned; seeded single-stop entry/exit with native Tab/Shift+Tab; actual programmatic and native-pointer focus update the stop; DOM/option repair, caller-value restoration and observer cleanup/remount. |
| `:05` | Both examples bind the real Rust handlers; native CDP arrows move focus and honor live column count and RTL. Recognized navigation stops parent propagation; unrecognized and already-handled events remain appropriately owned. |
| `:06` | Native Home/End cover row and short-final-row edges; Ctrl+Home/End cover grid edges. Source-derived JS tests retain their independent assertions. |
| `:07` | Exact before/after column/positive-offset payloads reach Rust, including callbacks replaced/removed/restored after render and cross-month navigation in the calendar. |
| `:08` | Native PageUp/PageDown carry Shift/Ctrl metadata to current Rust callbacks; actual calendar month/year and before/after-month focus transitions. |
| `:09` | Native Rust helper results and actual focus at both i32 extremes and skipped positions; first/last, all-ineligible, invalid and pre-mount/SSR cases. Recovered JS cases exercise both ownership modes and empty grids. |

`examples/grid_focus.rs` supplies caller-owned options and markup. It does not
implement another hook. Tests observe actual compiled callbacks, active elements,
tab indices and observer ownership. Removed observer callbacks are invoked
explicitly as queued-delivery simulations, not described as native deliveries.

## Preserved diagnostic corrections

- Missing showcase mount: the new mandatory case failed before registration.
- Enter activation: an incomplete CDP packet delivered a trusted, unprevented
  keydown but no click. The packet now includes the carriage-return text needed
  for native activation. Selection assertions remain unchanged.
- Option editing: focus correctly remained in the caller's input. The test now
  asserts that state and explicitly returns focus to the grid before navigation.
- Focus events: an inactive Chrome target changed `activeElement` without a
  `focusin` event. Diagnostics recorded `document.hasFocus() == false`. The suite
  now activates the target, enables CDP focus emulation and requires a focused
  document. Its original programmatic-focus assertion remains unchanged.

These are recorded harness corrections, not production workarounds or retries.
No assertion, comparator or 75-second suite budget was weakened.

## Verification and limits

Current receipt: [`prerequisite-implementation/useGridFocus.json`](prerequisite-implementation/useGridFocus.json).
Selected checks passed: 9 focused SSR/data tests, 86 library units, 22 doctests,
2 browser suites, strict native/WASM focused Clippy/builds, styles/format/syntax
and runner regressions. Tests use desktop Chromium, not physical input hardware.

The existing Rust adaptation returns helper success booleans, restores managed
attributes and uses an observer for DOM changes. Page callbacks receive Dioxus
handled-event metadata after prevention. Full React event-identity/timing and
cleanup parity are not claimed. The parent still needs applicable independent
focus-indicator/recipe appearance and assistive-technology announcement review.
AX/DOM names are not actual speech. Full-suite remote CI passed for the isolated
published candidate, including full Rust, all-target Clippy and WASM on both
exact-head events. Those results do not cover the unrelated unpublished local work. Known unrelated ButtonGroup half-gap and ProgressBar idle-layout
failures are not repaired or relabeled passing here.
