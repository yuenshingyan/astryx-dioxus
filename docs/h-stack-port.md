# HStack port

`HStack` delegates to `Stack` with horizontal direction and adds no wrapper, CSS, or semantics. `h_align` and `v_align` override `justify` and `align`, respectively. The main and cross axes use the existing closed Stack alignment types. Sizing, logical padding, wrapping, overflow, native attributes, callbacks, and caller-rendered roots are forwarded unchanged.

The port follows [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). `HStack.tsx` (Git blob `b62fc29a8e45cd64c4a2098ff704a8e1996e6fd4`), its unit tests, both templates, and the [Stack family spec](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/docs/specs/components/Stack/Stack.spec.md) were checked against the pinned tree. There is no standalone HStack spec at that pin. Padding and flow are logical; FR5 and the source use physical CSS `width`, `height`, `max-width`, and `min-height` for the sizing props.

## Example changes (HStack:07–09)

- `HStackBasic` (**HStack — Basic**) keeps the three Badge siblings with gap 2 and centered vertical alignment.
- `HStackShowcase` (**HStack**) keeps the three labeled rows with start, center, and between alignment and gaps of 2, 4, and 2. The outer `VStack` keeps gap 6, width `100%`, and the inline `max-width: 400px` cap.
- The `HStack.tsx` source snippet is shown separately with two sibling items and an explicit gap of 2. With no `gap` prop, HStack sets no gap.

## Verification only (HStack:01–06)

Source inspection found the existing horizontal wrapper already forwards the closed Rust spacing and alignment types, wrap and scrolling, logical padding, dimensions, and caller-rendered roots to Stack. StackItem already supports fill. No runtime component or shared CSS changes were needed. The native-root and layout probes are separate from the catalog examples.

- `tests/h_stack.rs`: horizontal Stack equivalence; both spellings of every axis value and explicit precedence; all eleven numeric spacing steps through `SpacingStep` for gap and every padding prop, including zero overrides; default div with no implicit gap or semantics; polymorphic nav and sizing declaration order.
- `tests/h_stack.browser.mjs`: showcased headings and rows, measured Basic spacing and LTR/RTL child order, Showcase frame, source example, logical padding precedence and RTL mirroring, default and explicit wrapping geometry, real overflow scrolling, dimension precedence and StackItem fill, and retained native mount/Tab/Enter checks.

## HStack-closure-01 (HStack:01–04)

Reviewed `docs/queue-recovery.md` and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending coverage. That result
only fixes Stack Toast's standalone browser target and adds its routing regression;
it contains no HStack implementation to recover. Re-read pinned upstream
`packages/core/src/HStack/HStack.tsx`, `HStack.test.tsx`, `Stack/Stack.tsx`, and
`Stack/stack.stylex.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The current wrapper already fixes direction to horizontal and resolves explicit
alignments before aliases; no production Rust or CSS changed.

Added focused verification:

- `h_stack_closure`: `every_explicit_main_alignment_wins_every_alias` compares all
  36 explicit/alias pairs to explicit-only SSR; the corresponding cross-axis test
  compares all 16 pairs. `wrap_and_scroll_are_independent_and_direction_stays_horizontal`
  asserts horizontal-only output, wrap reflection/classes, both directions, all
  four omitted/explicit wrap choices crossed with both scrolling choices, and
  omitted versus explicit-false scrolling equality.
- `h_stack_closure.browser`: new showcase layout probes exercise all six main-axis
  and four cross-axis values through explicit, alias, and conflicting-alias props.
  In LTR and RTL, assertions compare measured inline offsets, cross-axis positions,
  and heights in fixed 240-by-60 frames with three 20px children. Omitted cross
  alignment must actually stretch children to 60px. Existing flow probes verify
  nowrap/wrap/wrap-reverse line order and real positive LTR/negative RTL scrolling.
- Existing executable suites `h_stack` (Rust and browser) remain declared in
  `docs/closure-evidence/HStack-closure-01.json`; they already cover every alignment
  spelling, default props, Basic LTR/RTL order, wrapping and scrolling.

Local checks: `node --check tests/h_stack_closure.browser.mjs`, standalone
`rustfmt --edition 2024 --check tests/h_stack_closure.rs examples/showcase/h_stack.rs`,
and `git diff --check` passed. Cargo and live browser execution were deliberately
not run (assignment constraint); the coordinator must run the declared suites on
its rebuilt showcase. No Chrome or background service was started.

Repair validation: the evidence browser suite IDs are `h_stack` and
`h_stack_closure`, without the `.browser.mjs` suffix expected to be appended by
the queue verifier. `python3 scripts/verify_queue_contribution.py --require-closure-evidence --list`
passed with the repaired report staged; this lists suites without executing Cargo
or starting Chrome.

Integration repair (`0464eed614239392dd5db8efe1b79b5479906ca6`): the coordinator
reported `flow-start` versus `flex-start` in the closure browser suite. The suite
now compares `justifyContent` and `alignItems` with an independently created flex
reference using the pinned upstream declarations in the same engine and direction,
rather than requiring one computed-style serialization. All fixed child-offset,
height, LTR/RTL, wrapping, and scrolling assertions remain unchanged. Production
code is unchanged. Repair checks: `node --check tests/h_stack_closure.browser.mjs`
and `git diff --check` passed; Cargo and browser execution remain coordinator-owned.

These are behavioral geometry tests, not pinned visual comparisons. No screenshot
parity, manual device checks, or spoken-output checks are claimed. Appearance
closure is outside this assignment; parent closure remains with the coordinator.

## Blocked items and open verification

No implementation blockers or out-of-scope file changes identified. The Rust and live browser tests were not run in this worktree; the coordinator runs them. Visual comparison of both named examples against pinned upstream rendering, layout in other browser engines, and manual assistive-technology checks remain open. The checklist remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8116 node tests/h_stack.browser.mjs
```
