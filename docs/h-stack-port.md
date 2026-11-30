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

## Blocked items and open verification

No implementation blockers or out-of-scope file changes identified. The Rust and live browser tests were not run in this worktree; the coordinator runs them. Visual comparison of both named examples against pinned upstream rendering, layout in other browser engines, and manual assistive-technology checks remain open. The checklist remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8116 node tests/h_stack.browser.mjs
```
