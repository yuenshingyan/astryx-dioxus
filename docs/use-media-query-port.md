# useMediaQuery port

Compared the Astryx [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useMediaQuery.ts), [English API doc](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useMediaQuery.doc.mjs), hook tests, and `utils/coarsePointer.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The port already exists in the saved tree at `f8e2af30`; the closure leaves the hook and component-specific subscriptions unchanged. The pinned hook has no standalone showcase template or visual output to compare.

## Implemented

- **01:** `use_media_query(query: &str) -> bool` requires a CSS media-query string and passes it unchanged to the browser's parser. The first render uses `false`; a client effect reads the browser result and subscribes to changes. Identical queries share a listener. Changing the query or unmounting releases the old subscription; the last reader removes the listener.
- **02:** Without `window.matchMedia`, the result stays `false` without throwing. Matching and nonmatching are behavior states; the hook renders no markup and adds no visual variants. The port follows the checklist's fixed default and post-render client read, rather than exposing the upstream React implementation's optional server hint or using its immediate client-only snapshot.
- **03:** `examples/showcase/use_media_query.rs` demonstrates viewport-width layout switching, color-scheme preference, and reduced-motion preference. Prefer Astryx responsive tokens and props for layout and styling, and CSS where the initial paint has to match. An initial `false` does not establish that the user has no motion preference.

## Verification only (not run here)

- `cargo test --locked --test use_media_query`: checks the required `&str` input and `bool` output, SSR `false` for a compound query, and all three showcase categories with their nonmatching defaults and responsive-token and first-paint guidance.
- `node tests/use_media_query.browser.mjs` (requires the coordinator's Chromium CDP endpoint): checks exact query forwarding, native viewport and emulated preference changes in both directions, one listener for multiple readers, per-reader and final cleanup, and simulated missing and legacy `matchMedia` APIs. The missing-API case checks that `all` goes from a native match to a `false` fallback without an exception.
- With `USE_MEDIA_QUERY_SHOWCASE_URL` set to a preview that mounts the example, the same suite checks the compiled hook: vertical layout before the first browser read, forwarding the replacement breakpoint, and live layout and preference updates. Without that URL the suite only tests the browser bridge.

## Blocked / separately owned

- To run the compiled browser case, the coordinator must register `examples/showcase/use_media_query.rs` in `examples/showcase.rs` (outside the assigned paths), mount `UseMediaQueryExamples`, and set `USE_MEDIA_QUERY_SHOWCASE_URL` to that preview. The checklist remains open.
