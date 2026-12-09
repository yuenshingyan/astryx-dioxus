# useScrollLock port

Source: [Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Compared `packages/core/src/hooks/useScrollLock{.doc.mjs,.ts,.test.ts,.shared.test.ts}`, the root style, gutter and touch guard utilities in `hooks/`, `gestures/{pageHold,nativeScroll}.ts`, and the `useScrollLockHookUsage` CLI template under `packages/cli/assets/templates/blocks/components/Hooks/`. The hook has no UI, variants or design tokens.

## Implemented

- **01:** `use_scroll_lock(is_locked: bool)` returns `()`. Pass modal visibility, not the state of a nonmodal popover or tooltip. The **Full-screen Mobile Menu** example pairs it with the existing native `Dialog` for focus and dismissal. Disabling or unmounting a caller releases its hold; concurrent callers share one document lock.
- **02–03:** Hide overflow on the root (or on the body when its overflow propagates) and suppress vertical overscroll on both. The hook never pins, resizes or scrolls the page itself. Reserve a classic scrollbar gutter on the root and restore the original inline styles on final release. As upstream, the fallback for browsers without `scrollbar-gutter` compensates document content with padding, not fixed chrome. Chromium with a native overlay theme can draw a space-taking legacy `::-webkit-scrollbar` without reserving its width once hidden. The native classic gutter guarantee does not extend to that combination.
- **04:** Only a coarse primary pointer installs the blocking touch listener. The guard decides once a one-finger pan has a direction, allowing scroll-chain consumption, enabled native range controls, multitouch and already-zoomed viewport panning. Fixed and top-layer elements break the DOM scroll chain. The browser bridge is private to this hook: it does not introduce an independent gesture host or a shared root-style claim API.

## Closure assignment `useScrollLock-closure-01`

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before changing tests. The saved tip changes the
queue verifier, not this hook; its hook implementation, example and existing
suites are already present. Re-read the pinned upstream hook, docs, single/copy
lock tests, root-style ownership, gutter and touch-guard sources. No production
change is needed for these requirements.

The existing Rust suite `use_scroll_lock` asserts exactly identical SSR markup
for true, false and no-hook callers (`lock_state_adds_no_server_rendered_markup`)
and the closed modal menu's named navigation
(`mobile_menu_example_starts_closed_with_named_navigation`). The browser suite
`use_scroll_lock` already asserts root/body overflow ownership, both overscroll
styles, offset restoration, concurrent holds, desktop input blocking, and normal
and fixed content width equality. Extended that executable suite with bottom-edge
cancellation, one-decision-per-gesture behavior, blocked-touch cancellation cleanup,
fitting-content rejection, horizontal scrolling after initial wobble, and live
fine/coarse pointer transitions including no resurrection after release. These
are guard/geometry assertions, not native gesture or raster parity evidence.

Coordinator commands (not executed by this worker):

```sh
cargo test --locked --test use_scroll_lock
node tests/use_scroll_lock.browser.mjs
REQUIRE_CLASSIC_SCROLLBAR=1 node tests/use_scroll_lock.browser.mjs
```

The browser commands require a coordinator-owned CDP browser at `CDP_URL`
(default `http://127.0.0.1:9222`); the third command must use native classic
scrollbars. This assignment concerns a hook with no returned UI or visual
variants, so no pinned appearance comparison is claimed or required for the hook.
The illustrative Dialog's appearance is not evidence for the hook's behavior.
Worker verification is limited to JavaScript syntax and diff checks; Cargo and
Chrome were intentionally not started.

**BLOCKED native-device evidence:** requirement 02's iOS toolbar/bounce guarantee
and requirement 04's real Safari touch/zoom behavior need physical iOS Safari
with recorded OS/browser versions and expanded/collapsed-toolbar runs. Synthetic
Chromium events cannot establish those results. Requirement 03's classic gutter
assertions also need the coordinator's native-classic-scrollbar browser run.

## Verification only (open)

- `tests/use_scroll_lock.rs` covers identical SSR output for both lock states and the named example's initial closed state and link targets. `tests/use_scroll_lock.browser.mjs` exercises the production browser controller: scroll offset and style restoration for root and body ownership, concurrent release, desktop wheel/PageDown/scrollbar track input, fixed and normal content geometry, and coarse touch cancellation/exemptions against real DOM geometry. The desktop fixture uses native scrollbars for geometry and a legacy custom track only to exercise track clicks when the platform uses overlay scrollbars. Run with `REQUIRE_CLASSIC_SCROLLBAR=1` and a browser configured for native classic scrollbars to require the classic gutter case. The test dispatches synthetic TouchEvents for guard decisions; that is not proof of native Safari gestures.
- On physical iOS Safari, check toolbar and scroll offset on open/close with the toolbar expanded and collapsed; check page bounce, overlay scroller boundaries, native range dragging, pinch zoom, and panning after zoom. Check Android pull-to-refresh suppression separately. Compare the full-screen menu, short viewport scrolling, and focus return to the original after registration. Browser and Rust execution are left to the coordinator.

## Blocked integration

- `examples/showcase.rs` is outside the assignment. Register `showcase/use_scroll_lock.rs` and render `UseScrollLockExamples` there to expose the authored menu in the shared showcase. The SSR regression imports it directly in the meantime.
