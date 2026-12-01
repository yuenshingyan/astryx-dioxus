# useSnapPaging port

Compared `SnapPaging/SnapPaging.ts`, `snapPagingValue.ts`, `useSnapPaging.doc.mjs`, `Carousel/Carousel.tsx`, `hooks/usePager.ts`, `gestures/GestureHost.ts`, and the `CarouselSnapPaging` template at pinned Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Pass `use_snap_paging(SnapPagingOptions::default())` as `CarouselWithSnapPaging::has_snap`. The default `SnapPages::View` moves roughly one viewport to the nearest item start in that direction (at least one stop where possible). `SnapPages::Item` moves to the adjacent stop, useful when several cards are visible. The hook value stays stable for its owner’s lifetime. The carousel retains its first value, and a change to that value’s options applies at the next gesture rather than restarting the current one. The **useSnapPaging — Onboarding Pages** showcase switches between the two modes on the same carousel.

Use paging for onboarding views or photo strips, where a fast flick should not skip ahead. Use ordinary `Carousel { has_snap: true, … }` for quickly scanned rows: it keeps the browser’s multi-item momentum. The pager is a separate JavaScript asset imported only when a mounted carousel opts in. Until it attaches, the row still has native snap. Mouse-wheel inputs that the pager does not recognize as continuous horizontal input take the existing Carousel path, including Shift+wheel. The browser does not expose the wheel device; the port uses Astryx’s conservative legacy-delta heuristic, so ambiguous input (including engines without those deltas) is intentionally left native.

The port drives the real scroll offset during a recognized drag or wheel burst, then restores CSS snapping and settles on the chosen stop. It does not reuse upstream’s child-translation animator, exact UIKit spring, or wheel momentum segmenter. Reduced motion uses an instant settle; vertical pans and pinch zoom remain native.

## Verification only — open

- `tests/use_snap_paging.rs` covers default/native markup, stable capability identity, retention of the first capability, and application of its updated mode.
- `tests/use_snap_paging.browser.mjs` covers the named example, conditional asset loading, wheel gesture arbitration and live mode updates, touch capture transfer from a slide and cancellation, native snap hand-back, and padded RTL alignment. The coordinator's SSR and Carousel checks passed before the touch-settle failure. The repaired browser regression still needs a coordinator run. The existing `node tests/carousel_wheel.mjs` controller regression passed.
- Compare the Onboarding Pages layout against the upstream template. Check real touch, trackpad (including back-to-back flicks and inertia tails), vertical page scroll and pinch zoom, a physical mouse wheel, normal-motion settling, and native multi-item momentum on plain snap. Check device/engine variation, particularly Safari/iOS and Firefox’s native fallback on ambiguous wheel events.

## Blocked API spelling

The literal `Carousel { has_snap: paging }` form requires changing the public `CarouselProps.has_snap: bool` field, which would break existing Rust struct literals. Pending approval for such a breaking change, the compatible `CarouselWithSnapPaging { carousel: props, has_snap: paging }` companion provides a hook-valued `has_snap` without invalidating ordinary Carousel or `CarouselWithControls` callers. The checklist remains open.
