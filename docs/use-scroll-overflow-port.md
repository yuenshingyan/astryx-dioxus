# useScrollOverflow port

Reviewed the pinned [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useScrollOverflow.ts), its API doc and tests, `sharedResizeObserver.ts`, and the [Filter Strip Edge Fades template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useScrollOverflowHookUsage.tsx) and metadata. No reusable hook or saved port was found. Carousel and Tab List already have component-owned edge behavior and remain unchanged; the upstream internal `useShownScrollOverflow` paging override is outside this assignment.

## Implementation

- **01–02:** The no-argument hook supplies `scroll_ref` for `onmounted` and three reactive boolean results. It does not change markup, style or focus. Horizontal travel uses `scrollWidth - clientWidth`, with 1 CSS px of tolerance for total overflow and each edge. Negative RTL offsets are normalized to distance from the right edge; elastic overscroll is clamped.
- **03:** The mounted box is measured immediately, then on scroll, viewport or box resize, direct-child size or membership changes, and class/style/direction changes on the container or its ancestors. The browser binding follows current direct children and cleans up on ref replacement, DOM removal and hook unmount. As upstream, layout reads on observer notifications are skipped for an unrendered box when `checkVisibility` is available; scroll still measures.
- **04:** The named Filter Strip Edge Fades example uses removable tokens, an add button, and an RTL switch. It maps logical overflow to physical masks with the upstream spacing tokens, and demonstrates previous/next buttons that are shown only at the edges with hidden content. Vertical overflow does not contribute to any flag.

## Closure review: useScrollOverflow-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`; the hook, browser suite, Rust suite, and example
are unchanged from that saved tree before this assignment. Recovery notes have
no additional useScrollOverflow recovery. Re-read the pinned hook and Filter
Strip Edge Fades template at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production behavior covers 01–04; no production edits were needed.

Extended `use_scroll_overflow` browser assertions cover both `auto` and `scroll`
in LTR and RTL, exact caller `outerHTML` preservation after attachment, the 1px
total/edge boundaries in both directions, and resizing a newly added child after
its insertion notification. Existing assertions cover scroll endpoints, middle
positions, container/viewport resize, child removal, gap/padding changes,
vertical-only overflow, and teardown. These are behavior checks, not visual
parity evidence. The Rust suite asserts the no-argument boolean/SSR contract and
initial named example controls without navigation or fades.

Local validation: `node --check tests/use_scroll_overflow.browser.mjs` and
`git diff --check`. Cargo and Chrome were not run, as instructed; both suites
below are declared for the coordinator, not claimed as passing here.

## Verification pending

- `cargo test --locked --test use_scroll_overflow` checks the unmounted SSR contract and initial example markup, named controls, and absence of fades or navigation when fitting.
- `node tests/use_scroll_overflow.browser.mjs` checks real LTR/RTL scroll geometry, the 1px boundaries, observer-driven resize/content/gap/padding updates, vertical-only scroll, hide/reveal, and teardown. It uses the existing CDP fixture helper and can also exercise the Rust-backed example with `USE_SCROLL_OVERFLOW_SHOWCASE_URL` after registration.
- Compare the example visually against upstream: fitting, one/both edge masks, both reading directions, and narrow/mobile widths. Manually verify keyboard focus and masked token affordances, touch scrolling and elastic overscroll on Safari. The checklist stays open.

## Blocked integration

`examples/showcase.rs` is outside the assignment and still does not register this example. The coordinator needs to register `showcase/use_scroll_overflow.rs` and render `UseScrollOverflowExamples`, then supply `USE_SCROLL_OVERFLOW_SHOWCASE_URL` to run the existing Rust/WASM navigation/fade assertions (otherwise that branch is skipped). The port, example source and standalone DOM/SSR regressions do not require that edit.

BLOCKED: Pinned appearance verification needs reproducible upstream reference captures for fitting/start/middle/end in LTR and RTL at fixed desktop/narrow viewports, matching Rust-backed captures, and an executable image comparison. No such reference captures/comparison are present; DOM mask checks do not prove paint parity. No manual device, Safari, or spoken-output verification is claimed. Parent checklist closure remains coordinator-owned.
