# Link Provider implementation and verification

Reference: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Link/{LinkProvider.tsx,LinkProvider.doc.mjs,LinkProvider.test.tsx,useLinkComponent.ts,useLinkComponent.test.tsx}`, `packages/core/src/utils/safeUrl.ts`, and the `LinkProviderCustomLink` template and metadata.

## Existing behavior and named example

- **01–02 (verification only):** `LinkProvider` requires `component` and children and adds no host element or UI variant. Links that use the shared resolver prefer their explicit `render_link` (upstream `as`), then the nearest provider, then their native fallback. A disabled Link skips the renderer. The provider does not rewrite raw HTML anchors.
- **04 (example):** The existing dashboard example is labeled **Link Provider — Custom Link Component**. Its adapter preserves the anchor and intercepts ordinary activation instead of loading `/dashboard`. It uses inline output rather than the upstream toast and does not install a real router.

## Destination handoff

The [checked hook](use-link-component-port.md) and styled `Link` now check both string destinations before invoking a provider renderer. Adapters can read the explicit `to` or its `href` fallback with `LinkRenderProps::to()`; `take_to()` also removes the route before spreading native attributes. Existing raw-resolver consumers keep their own rendering behavior. Structured destinations remain blocked on a destination API and shared policy, as documented in the hook notes.

## Verification to run

- `cargo test --locked --test link_provider --test link`: SSR coverage for Button and Link renderer resolution, nested providers, explicit overrides, native and disabled fallback, and existing string `href` checks.
- `node tests/link_provider.browser.mjs`: the named example renders a direct anchor with its accessible role and name; Enter and ordinary pointer clicks announce the route without changing the URL, Enter retains focus, and Ctrl/Meta clicks neither run the demo route nor cancel the browser default. The modified-click probe does not open a real tab.

These checks were not run for this change. Real router integration, physical modified-click/new-tab behavior, screen-reader speech, and visual comparison to the published example remain open. The checklist remains open.
