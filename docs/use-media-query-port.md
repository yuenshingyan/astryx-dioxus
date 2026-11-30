# useMediaQuery port

Compared the Astryx [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useMediaQuery.ts), English API doc, hook tests, and `utils/coarsePointer.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. No reusable media-query hook or saved port was found. Component-specific subscriptions are unchanged. The pinned tree has no standalone showcase template for this hook.

## Implemented

- **01:** `use_media_query(query: &str) -> bool` requires a CSS media-query string and passes it unchanged to the browser's parser. The first render uses `false`; a client effect reads the browser result and subscribes to changes. Identical queries share a listener. Changing the query or unmounting releases the old subscription; the last reader removes the listener.
- **02:** Without `window.matchMedia`, the result stays `false` without throwing. Matching and nonmatching are behavior states; the hook renders no markup and adds no visual variants. The port follows the checklist's fixed default and post-render client read, rather than exposing the upstream React implementation's optional server hint or using its immediate client-only snapshot.
- **03:** `examples/showcase/use_media_query.rs` demonstrates viewport-width layout switching, color-scheme preference, and reduced-motion preference. Prefer Astryx responsive tokens and props for layout and styling, and CSS where the initial paint has to match. An initial `false` does not establish that the user has no motion preference.

## Verification only (not run here)

- `cargo test --locked --test use_media_query`: first-render SSR fallback for a compound query, plus all three showcase categories and their nonmatching defaults.
- `node tests/use_media_query.browser.mjs` (requires the coordinator's Chromium CDP endpoint): native viewport and emulated preference changes in both directions, exact query forwarding, one listener for multiple readers, per-reader and final cleanup, and simulated missing and legacy `matchMedia` APIs.
- With `USE_MEDIA_QUERY_SHOWCASE_URL` set after integrating the example, the same test exercises the compiled hook: nonmatching layout before the first browser read, replacing the viewport query, and live viewport and preference updates. Manual checks remain open: inspect the demo at narrow and wide widths and verify preference changes and initial fallback in other browser engines. There is no standalone visual parity baseline.

## Blocked / separately owned

- `examples/showcase.rs` is outside the assigned paths. Register `examples/showcase/use_media_query.rs` there and render `UseMediaQueryExamples` to expose the demo and enable the compiled browser case. The checklist remains open.
