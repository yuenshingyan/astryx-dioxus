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

## HStack-closure-05 (HStack:05–08)

Reviewed `AGENTS.md`, this port note, `docs/queue-recovery.md`, and the full saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verifier routing;
no HStack recovery patch). Re-fetched and read pinned upstream `HStack/HStack.tsx`,
`Stack/Stack.tsx`, and both `HStackBasic.tsx` / `HStackShowcase.tsx` CLI templates
at `476a3153417dbf75c565f7df05b0784e94ddd59e`; also reviewed the previously saved
upstream HStack unit tests. The current implementation already delegates spacing,
sizing, polymorphism and children to Stack. No production Rust or CSS changed.

Focused assertions added:

- `h_stack_closure::each_padding_edge_overrides_only_its_axis_and_preserves_other_edges`
  independently selects each edge at every one of the eleven steps, against
  conflicting broad and axis padding. It asserts all four resolved edge tokens,
  including zero winning without changing the opposite edge or other axis.
- `h_stack.browser` checks 88 Rust-rendered spacing probes in each of LTR and RTL:
  all eleven steps independently supplied to gap and each of seven padding props.
  Computed gap and all four logical paddings must match the explicit pixel scale
  `[0,2,4,6,8,12,16,20,24,32,40]`; unrelated edges retain broad padding.
  Existing `all_spacing_steps_reach_gap_and_each_padding_tier` also verifies every
  edge over conflicting axis values. The Rust API uses the existing closed
  `SpacingStep` enum for upstream numeric steps, not string spacing inputs.
- `h_stack.browser` now measures each Basic child's vertical center relative to
  its parent, in addition to existing horizontal order and measured 8px gaps.
  Existing checks assert the exact named headings and Showcase's three rows,
  8/16/8px gaps, start/center/between alignment and 400px outer cap.
- Existing `h_stack` SSR tests assert default div, arbitrary native children,
  custom nav with forwarded attributes/children, and all four dimension declarations
  after conflicting inline style. Existing browser assertions require the actual
  nav, native children, and the fill fixture's computed boxes
  `[[200,40],[48,40],[144,40]]`, proving dimension precedence and spare-room fill.

Checks run: standalone `rustfmt --edition 2024` on changed Rust files,
`node --check` on both HStack browser suites, and `git diff --check` passed.
Cargo, browser runtime, Chrome and background services were not run or started,
per assignment. Declared suites require coordinator execution against rebuilt assets.
No manual device or spoken-output checks are claimed.

**BLOCKED for pinned appearance in HStack:07 and HStack:08:** no reproducible
HStackBasic / HStackShowcase reference captures are present in the available fixture
set. Existing Stack captures depict different recipes and cannot stand in for these
examples. The prerequisite is upstream captures of these exact two templates at the
pinned revision, with recorded viewport, DPR, theme, font assets and capture procedure,
plus coordinator execution of a real image comparison against the Rust output.
No baseline was fabricated from the port, and DOM/geometry assertions above are not
claimed as appearance comparisons. No placeholder image test was added. Parent
closure and the checklist remain coordinator-owned.

## HStack-closure-09 (HStack:09)

Read `AGENTS.md`, the recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` in full (Stack Toast routing only).
Re-read pinned `HStack/HStack.tsx` and `Stack/Stack.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`: the source doc example explicitly
supplies `gap={2}` with two sibling Items; neither component declares gap 2 as
a default. The current source-example showcase and optional-gap implementation
already preserve that contract. No production code or CSS changed.

Extended existing executable suites:

- `h_stack` Rust: `source_example_gap_two_is_explicit_not_a_universal_default`
  asserts horizontal output and adjacent Item 1 / Item 2 sibling markup in both
  cases, explicit `data-gap="2"` and `spacing-2` token in the example, and neither
  gap reflection nor token when the prop is omitted.
- `h_stack` browser: source example must contain exactly two SPAN siblings with
  the expected labels, explicit gap 2, same-row placement and measured 8px gaps
  in LTR and RTL. The existing real omitted-gap flow probe must have no gap
  attribute or inline gap token, computed `normal` gap and zero measured gap.

Checks: standalone rustfmt check, Node syntax check, JSON parsing and
`git diff --check` passed. Cargo and browser execution are deliberately unrun;
coordinator execution of declared suites remains required. No Chrome or background
service was started. This requirement verifies the source example contract, not
pinned appearance; no screenshot parity, manual device checks or spoken-output
claims are made. Parent closure remains coordinator-owned.

## Blocked items and open verification

No implementation blockers or out-of-scope file changes identified. The Rust and live browser tests were not run in this worktree; the coordinator runs them. Visual comparison of both named examples against pinned upstream rendering, layout in other browser engines, and manual assistive-technology checks remain open. The checklist remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8116 node tests/h_stack.browser.mjs
```
