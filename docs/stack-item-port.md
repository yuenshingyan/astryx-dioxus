# StackItem port

## Pinned authority

Source: [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). The supplied `StackItem.tsx` matches the pinned blob `adf09881d759ee485b76a2b90c5d0e3184b97a0e`. There is no standalone spec; `docs/specs/components/Stack/Stack.spec.md` (blob `de29630eed62a6ad447300993c284dc225e79b81`) covers StackItem in FR6/FR7, PR1 and AR1/AR2. The family English doc, StyleX utility, scroll region and overflow hooks, upstream tests, template bodies and metadata, and the Stack/HStack/VStack, Card and Text sources were checked against the pinned Git tree.

| Template | Pinned TSX blob | Composition |
| --- | --- | --- |
| `StackItemFill` | `4cca4cf1853b2cdbe0f6d7f9a8ba4cab73ca3894` | Center-aligned HStack, gap 3, width 100%, cap 400px, static and fill Cards. The static neighbor is intrinsic, not an explicit pixel width. |
| `StackItemShowcase` | `027a116639cb76ade8320969212752730dfe103b` | Same frame, cap 500px, static/fill/static Cards. Both templates use padding 3 and supporting secondary Text. |

The shared showcase now uses HStack for both templates and includes the source's gap-2 Logo/Content/Actions example. A separate VStack probe covers an unwrapped child and all four cross-axis overrides against a centered parent. This exercises existing dependencies without asserting their standalone migrations are complete.

## Contract and verification

- The base class resets both minimum dimensions; omitted size and `Static` neither grow nor shrink. `Fill` sets growth to 1 without forcing a basis. Alignment classes map to `flex-start`, `center`, `flex-end`, and `stretch`. None of these rules need a separate StackItem token.
- `is_scrollable` selects `overflow: auto`. Only potentially scrolling built-in `div`/`span` roots without a caller role invoke browser measurement. The shared hook checks both scroll-capable axes for overflow beyond 1px, follows content and size changes, and removes subscriptions on cleanup. No synthetic tab stop is added. The Rust implementation registers its shared hook even on static items, but does not install observers there; this is not the literal hook-free React PR1 implementation.
- The default `div`, `Span`, and `Custom` keep one caller-facing root and optional children. `Custom` must forward the supplied attributes and children. Native CSS class/style and mounted-event attributes are the adapters for StyleX/className/style and React `ref`. SSR checks root and attribute passthrough; it cannot show that mounted data points to the live root.
- Explicit `aria-label` wins. An explicit `scroll_label` is an override, even when it is `"Content"`; an omitted `scroll_label` reads `@astryx.scrollRegion.label` from the active catalog, with English “Content” as the fallback. The public prop stays a `String`; the builder uses a private NUL marker (not valid HTML attribute text) for omission. Catalog lookup only occurs for an unnamed measured group.

## Verified evidence

- The offline fixture hashes match the pinned source, family spec, and both template bodies. Source comparison confirms the HStack frame, gap, alignment, width caps, Card padding, and supporting secondary Text choices. This compares composition, not rendered appearance.
- All five focused SSR tests passed in the assigned offline Cargo slot (`test --locked --offline --test stack_item`), including the corrected showcase test. They cover static/fill sequences, width caps, alignment classes, root and attribute passthrough, and caller role/label without fabricated overflow semantics.
- The integrator ran `tests/stack_item.browser.mjs` successfully in Chrome on merged [PR #241](https://github.com/yuenshingyan/astryx-dioxus/pull/241), which also passed full CI. The suite verifies cross-axis geometry for all four alignment choices against a centered VStack, the Logo/Content/Actions example, and remaining-space geometry in both named rows. With the current shared observer, it verifies programmatic horizontal span and vertical div scrolling, the div losing and regaining overflow semantics, the span's caller-provided AX name and the div's caller-supplied fallback AX name, and a scrolling custom article without injected role or label. Chrome AX output is not screen-reader speech, and programmatic scrolling is not keyboard access.

## Verification-only follow-up (pending coordinator run)

- **StackItem:03 — scroll lifecycle:** The browser probe constrains fill items along the parent stack's main axis and checks both computed minimum resets and programmatic scrolling. A matching VStack probe omits `is_scrollable`; it asserts visible overflow, zero scroll offset despite oversized content, and no measurement subscriptions. The enabled probe checks that disabling and unmounting release the root and child resize registrations, disconnect the mutation observer, and abort the measurement listener signal. Re-enable and remount must acquire one of each without losing the sibling span's registrations. The shared hook is unchanged.
- **StackItem:04 — naming and live root:** The coordinator's integration run passed all seven `stack_item` SSR tests, including mounted-listener routing. The browser test (`SHOWCASE_URL=… node tests/stack_item.browser.mjs`) checks a French catalog, a live locale change to the English fallback, explicit `scroll_label: "Content"` and explicit `aria-label` precedence, and the absence of generated semantics when content fits. Mounted callbacks mark the actual `div`, `span`, and forwarding `article`; the test compares those roots to the caller IDs across locale and overflow changes. The integration run stopped in `tests/stack.browser.mjs` before reaching this test: Chrome serialized the explicit alignments as `flow-end`/`flow-start`. The repaired assertion compares both explicit-axis probes to pinned declarations computed in the same engine, keeping the alias-precedence check without hard-coded serialization. Browser rerun pending.
- **Manual keyboard and screen-reader checks (AR1/AR2):** Record whether Tab reaches an overflowing root, whether keys scroll it, and what a screen reader announces for the named group, including in a non-Chromium engine. Where the browser does not make the root a tab stop, the pinned spec calls for a focusable child or `ScrollableArea`, not an injected `tabindex`.
- **StackItem:06/07 — appearance:** Both named examples already match the pinned compositions and retain their existing geometry and SSR checks. Compare matched upstream and Rust renders using their actual HStack/Card/Text dependencies. The available [Stack comparison](stack-port.md) captures a different template (`StackFillItem`); neither those rasters nor PR #241's Chrome geometry compare these two examples' appearance.

## Blocked implementation

- **StackItem:03 — static path (PR1):** The absence of browser subscriptions does not make the static render hook-free: Rust still calls `use_scroll_region`. Allow edits to `src/hooks/stack_item_scroll_region.rs` and `src/hooks/mod.rs` to place the client-rendering component under the pinned `hooks/` owner. Moving it under `src/stack/` instead requires explicit approval for the ownership change.

The checklist remains open. No preview, browser, or Rust build was run in this worktree.
