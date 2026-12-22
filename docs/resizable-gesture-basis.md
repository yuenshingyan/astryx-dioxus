# Resizable gesture-basis stability

This fixes percentage bounds moving under an active pointer. It adds no public
API, dependency, Eval format or persisted-data format, and closes no requirement,
queue hold or component row.

## Source contract

Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/createResizable.ts`: `model.start` captures `readLiveBasis`, `compute`
resolves against `gestureBasis ?? liveBasis` and does not commit changed bounds
while a gesture holds them, and `endGesture` clears the basis, commits current
bounds and forces a final persistence write. Snapshot corrections do not emit
interaction callbacks.

The factory model now expresses that phase as `Idle` or `Held(basis)`. The live
extent remains separate for existing announcements. Both legacy and configured
regions pin percentage/default resolution until the pointer releases, cancels or
loses its handle/owner. The existing drag guard owns that termination path.

The adapter retains scope-owned current options and its existing measurement
signal, read without reactive subscriptions at gesture boundaries. Raw NaN
options do not enter resolved-state equality. Termination re-resolves current
bounds before persistence and emits no size/collapse callback for that correction.
A missing real basis still defers persistence; an unchanged/no-movement gesture
still forces the source's one final write. A duplicate termination is a no-op.

The source's first-real-measurement edge is preserved: if the gesture began while
its percentage default used1200px and a real measurement arrives while held,
`compute` finalizes that default against the held basis. It is not silently
changed into a fresh live-basis default. No canonical requirement wording or
source-behavior-correction allowlist was edited to describe this edge as closure.

## Verification

- 1967 Rust/rustdoc cases, no failures/ignored cases. Six new model tests cover
 shrink/grow, intermediate option projection, missing-basis cancellation,
 first-real held default, duplicate end and availability of the live extent.
- Seven compiled browser suites: gesture basis, configured single, selection,
 sizing, basis measurement, ResizeHandle and LayoutPanel. The new fixture uses
 five trusted pointer starts, actual pane/ARIA geometry, legacy/configured
 shrinking/growing bases, silent real-bound release clamping, no-movement final
 write and missing-basis handle cancellation with a deferred write after native
 measurement returns. Independent non-dragged peer regions sharing the native
 observer prove changed measurements reached the framework; no candidate state
 or measurement values are injected.
- Five original compute/readLiveBasis replay flows, 23 transitions, match executed
 assertions. Bodies are the pinned source after existing Node built-in type
 stripping, with manually supplied records. This is not original whole factory,
 React/DOM/observer/pane/motion/callback execution; those limits remain explicit in
 `tests/fixtures/resizable-gesture/source.json`.
- 50 runner/54 planning tests, bundles/format/index/queue checks, strict native
 all-target/WASM Clippy, no-default library and WASM examples. Independent static
 review found no bounded blocker, not independent execution. Full fresh exact-head
 push and PR CI remain required before merge.

An initial local Clippy run rejected a nested if; the code now uses the ordinary
Rust2024 let-chain. Its failed log is retained. No suppression, browser retry
policy, comparator/tolerance or capture/CI budget change was introduced.

## Remaining gates

This is not full gesture/motion/pane recovery. Physical-axis pointer semantics,
velocity/snap carry/rubber band, global cursor, complete caller-ref/multi-region/
configuration/observation, source warning/ARIA stand-in/inverted-range/snap-order,
full parent/visual/physical-device/speech/hydration gates remain open. Source
keyboard gesture-finalization details are not claimed by the pointer fixture.
Existing TopNav failures and historical results/holds are untouched. Inventory
remains221/261 with2221 open details and68 accepted bounded details.
