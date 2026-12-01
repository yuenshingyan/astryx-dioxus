# useScrollOverflow port

Reviewed the pinned [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useScrollOverflow.ts), its API doc and tests, `sharedResizeObserver.ts`, and the [Filter Strip Edge Fades template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useScrollOverflowHookUsage.tsx) and metadata. No reusable hook or saved port was found. Carousel and Tab List already have component-owned edge behavior and remain unchanged; the upstream internal `useShownScrollOverflow` paging override is outside this assignment.

## Implementation

- **01–02:** The no-argument hook supplies `scroll_ref` for `onmounted` and three reactive boolean results. It does not change markup, style or focus. Horizontal travel uses `scrollWidth - clientWidth`, with 1 CSS px of tolerance for total overflow and each edge. Negative RTL offsets are normalized to distance from the right edge; elastic overscroll is clamped.
- **03:** The mounted box is measured immediately, then on scroll, viewport or box resize, direct-child size or membership changes, and class/style/direction changes on the container or its ancestors. The browser binding follows current direct children and cleans up on ref replacement, DOM removal and hook unmount. As upstream, layout reads on observer notifications are skipped for an unrendered box when `checkVisibility` is available; scroll still measures.
- **04:** The named Filter Strip Edge Fades example uses removable tokens, an add button, and an RTL switch. It maps logical overflow to physical masks with the upstream spacing tokens, and demonstrates previous/next buttons that are shown only at the edges with hidden content. Vertical overflow does not contribute to any flag.

## Verification pending

- `cargo test --locked --test use_scroll_overflow` checks the unmounted SSR contract and initial example markup, named controls, and absence of fades or navigation when fitting.
- `node tests/use_scroll_overflow.browser.mjs` checks real LTR/RTL scroll geometry, the 1px boundaries, observer-driven resize/content/gap/padding updates, vertical-only scroll, hide/reveal, and teardown. It uses the existing CDP fixture helper and can also exercise the Rust-backed example with `USE_SCROLL_OVERFLOW_SHOWCASE_URL` after registration.
- Compare the example visually against upstream: fitting, one/both edge masks, both reading directions, and narrow/mobile widths. Manually verify keyboard focus and masked token affordances, touch scrolling and elastic overscroll on Safari. The checklist stays open.

## Blocked integration

`examples/showcase.rs` is outside the assignment. The coordinator needs to register `showcase/use_scroll_overflow.rs` and render `UseScrollOverflowExamples` there before showcase/browser integration and visual checks. The port, example source and standalone DOM/SSR regressions do not require that edit.
