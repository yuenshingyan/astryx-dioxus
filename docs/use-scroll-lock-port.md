# useScrollLock port

Source: [Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Compared `packages/core/src/hooks/useScrollLock{.doc.mjs,.ts,.test.ts,.shared.test.ts}`, the root style, gutter and touch guard utilities in `hooks/`, `gestures/{pageHold,nativeScroll}.ts`, and the `useScrollLockHookUsage` CLI template under `packages/cli/assets/templates/blocks/components/Hooks/`. The hook has no UI, variants or design tokens.

## Implemented

- **01:** `use_scroll_lock(is_locked: bool)` returns `()`. Pass modal visibility, not the state of a nonmodal popover or tooltip. The **Full-screen Mobile Menu** example pairs it with the existing native `Dialog` for focus and dismissal. Disabling or unmounting a caller releases its hold; concurrent callers share one document lock.
- **02–03:** Hide overflow on the root (or on the body when its overflow propagates) and suppress vertical overscroll on both. The hook never pins, resizes or scrolls the page itself. Reserve a classic scrollbar gutter on the root and restore the original inline styles on final release. As upstream, the fallback for browsers without `scrollbar-gutter` compensates document content with padding, not fixed chrome. Chromium with a native overlay theme can draw a space-taking legacy `::-webkit-scrollbar` without reserving its width once hidden. The native classic gutter guarantee does not extend to that combination.
- **04:** Only a coarse primary pointer installs the blocking touch listener. The guard decides once a one-finger pan has a direction, allowing scroll-chain consumption, enabled native range controls, multitouch and already-zoomed viewport panning. Fixed and top-layer elements break the DOM scroll chain. The browser bridge is private to this hook: it does not introduce an independent gesture host or a shared root-style claim API.

## Verification only (open)

- `tests/use_scroll_lock.rs` covers identical SSR output for both lock states and the named example's initial closed state and link targets. `tests/use_scroll_lock.browser.mjs` exercises the production browser controller: scroll offset and style restoration for root and body ownership, concurrent release, desktop wheel/PageDown/scrollbar track input, fixed and normal content geometry, and coarse touch cancellation/exemptions against real DOM geometry. The desktop fixture uses native scrollbars for geometry and a legacy custom track only to exercise track clicks when the platform uses overlay scrollbars. Run with `REQUIRE_CLASSIC_SCROLLBAR=1` and a browser configured for native classic scrollbars to require the classic gutter case. The test dispatches synthetic TouchEvents for guard decisions; that is not proof of native Safari gestures.
- On physical iOS Safari, check toolbar and scroll offset on open/close with the toolbar expanded and collapsed; check page bounce, overlay scroller boundaries, native range dragging, pinch zoom, and panning after zoom. Check Android pull-to-refresh suppression separately. Compare the full-screen menu, short viewport scrolling, and focus return to the original after registration. Browser and Rust execution are left to the coordinator.

## Blocked integration

- `examples/showcase.rs` is outside the assignment. Register `showcase/use_scroll_lock.rs` and render `UseScrollLockExamples` there to expose the authored menu in the shared showcase. The SSR regression imports it directly in the meantime.
