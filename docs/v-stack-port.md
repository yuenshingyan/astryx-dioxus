# VStack port

`VStack` delegates to `Stack` with vertical direction and adds no wrapper, styles, or semantics. `v_align` takes precedence over `justify` on the main axis; `h_align` takes precedence over `align` on the cross axis. Sizing, logical padding, wrapping, overflow, native attributes and events, and caller-rendered roots pass through to Stack.

The port follows [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Seven VStack source, test, and template blobs were verified against the pinned tree, including `VStack/VStack.tsx` (Git blob `026c3912cf2706dab6feecd84fc996e3557fcb40`). The named showcase patterns are **VStack — Basic** (`VStackBasic`) and **V Stack** (`VStackShowcase`). Basic uses native paragraphs with zero margins for the source body text (which defaults to `span` upstream) so the gap alone sets spacing. V Stack keeps the pinned Layout/Badge/Text composition and its three example gaps: 2, 4, and 6.

The pinned tree has no standalone VStack spec; the owning [Stack spec](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/docs/specs/components/Stack/Stack.spec.md) supplies FR1–FR5, FR7 and AR1. FR5 keeps the four sizing declarations physical (`width`, `height`, `max-width`, `min-height`); FR3 makes padding logical. VStack should not translate those sizes to `inline-size` or `block-size`. AR2's overflow naming is for StackItem, not for VStack.

## Existing behavior and verification

- **02–05:** The existing alignment types and alias precedence are unchanged. Omitting both cross-axis props leaves flex stretch in effect; omitting `wrap` leaves `nowrap` in effect without reflection.
- **06–13:** The existing `SpacingStep` enum represents the eleven numeric upstream steps; omission does not use the playground gap. Padding resolves edge over axis over all edges, including explicit zero.
- **14–17:** Stack owns physical dimensions, overflow, root rendering and event forwarding. Use a parent fill, scrollable `StackItem` when the VStack must shrink in a constrained stack. Native caller CSS (`class` and `style`) provides layout customization instead of consuming React StyleX values. `onmounted` is the native ref bridge; the family theme target is `astryx-stack` with `data-direction` and optional `data-gap` and `data-wrap`.
- **18:** The existing playground has three Cards with padding 3 at gap 2; the usage example has two Items at gap 2 and supplies labels required by the Rust Item API.

The coordinator's integration run passed all seven SSR tests, including every explicit and alias alignment value and all eleven spacing steps for each gap/padding prop. The browser run passed the named-template, Card inset, and Item gap checks before stopping at a computed-style comparison: it serialized `flex-end` as `flow-end`. The repaired browser test measures the links against the logical content end in LTR and RTL and the static StackItem against its parent's cross-axis end. It still covers default stretch, wrapped column placement, logical padding, alias precedence, sizing, nested flex scrolling, theme/caller CSS, mounted-root identity, and native keyboard link activation. The repaired browser suite awaits the coordinator's rerun. Published screenshot comparisons, other browsers, and manual assistive-technology checks remain open.

## Blocked shared edge case

A matching inline dimension declared with `!important` still wins over a sizing prop. Shared [`src/stack/stack.rs`](../src/stack/stack.rs) appends size declarations after caller CSS; that covers ordinary declarations, but priority defeats source order. Replacing the caller's matching declaration regardless of priority would need a change in that shared owner, outside this assignment.

```sh
SHOWCASE_URL=http://127.0.0.1:8117 node tests/v_stack.browser.mjs
```
