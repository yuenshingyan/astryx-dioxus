# Resizable temporary paint and committed selection

A bounded production correction following #534/#535. This does not complete
useResizable, ResizeHandle or the original factory's full configuration/lifecycle.
No inventory row, requirement box or queue hold is closed.

## Pinned source

Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/createResizable.ts::observation/compute` keeps three distinct records:
a pending/final initial default, an optional chosen pixel size, and the last
committed real bounds. Missing/zero container measurement paints with1200px;
that temporary paint must not replace a chosen size. Only measured bounds commit
a clamp, and the first real basis finalizes a percentage default once.

`tests/fixtures/resizable-selection/source.json` retains source Git-blob/SHA256
provenance and the seven comparison flows. Original `observation`/`compute` bodies
were replayed verbatim after existing Node built-in type stripping, using the
original model/window-extent functions. Twenty-four manual transitions agree
with the executed Rust assertions. This is a **manual source compute-body replay**,
not execution of the original whole factory, its observers/React/gestures/storage/
callbacks/panes/motion. The scaffold supplies options, measured bases and explicit
selection/collapse records. No JS/TS packages or other dependencies were installed.

## Production changes

- Pending and committed selections are separate from displayed pixels. A hidden
  or missing basis uses the released1200px paint rather than the last real basis.
- A temporary minimum/maximum may change the paint without changing the chosen
  pixels or last real bounds. Restoring a basis restores that selection. A new
  real bound clamps it permanently, once per bound change.
- The initial default can change while it is pending and becomes final at the
  first real basis. A caller selection before measurement survives that event.
  Invalid percentages do not falsely create a dependency on a basis.
- Programmatic collapse/expand does not commit the temporary default. Measurement
  may finalize an expanded selection while collapsed; expansion uses that value.
  Gesture collapse continues to retain its start-size selection separately.
- Snap-only option changes reproject pixels without overwriting the recorded
  selection. Existing snap ordering/filtering and gesture behavior are not
  presented as complete source parity.

Private `RegionState` and its computation now live with the original
`createResizable` factory owner in `src/resizable/create_resizable.rs`, rather than
adding more factory state under the hook. Shared source constants live with
`resizable_model.rs`. Existing public enum identity, root helpers/options literals,
region API and Eval wire remain unchanged. No new callback/storage/motion engine,
public field or serialized format is introduced.

## Executed checks

- 1951 Rust/rustdoc cases, including 8 new observable model-transition tests;
 zero failures/ignored cases.
- Five compiled browser suites: selection, sizing, basis measurement, ResizeHandle
 and LayoutPanel. The new fixture verifies actual pane/ARIA projection, a trusted
 ArrowRight selection, zero/lost/replaced native bases, real-bound clamping,
 pending default updates, collapse before measurement, one-time finalization and
 a93px caller selection before the first measurement. A real native
 ResizeObserver wrapper records delivery without synthesizing entries; no private
 region state is injected/read by the browser test.
- 48 runner/54 planning tests; native all-target and WASM strict Clippy, no-default
 library and WASM example checks; styles/runtime bundles, format/index/queue checks.
 Full fresh exact-head push and PR CI remain required before merge.

The first two new-fixture attempts failed at harness boundaries: an initial DOM
read lacked a readiness-safe optional lookup, then a quoted selector generated
invalid evaluation syntax. Both failures remain recorded. The corrected fixture
passed without budgets, comparators, assertions or diagnostics being relaxed.

## Remaining gates

The asynchronous Dioxus viewport adapter retains deterministic SSR paint and waits
for its first actual measurement. This is not a claim of synchronous factory
initialization/hydration equivalence. Gesture-held basis, observation optimization,
caller refs, all dynamic config, storage, controlled collapse, callbacks, pane
lending/motion, original warning/ARIA stand-in/inverted-range/snap-order parity,
full visual/device/speech/hydration and complete-parent acceptance remain open.
TopNav's unrelated paint failure and historical outcomes/holds are untouched.
Public inventory remains221/261 with2221 open details and68 bounded accepted ones.
