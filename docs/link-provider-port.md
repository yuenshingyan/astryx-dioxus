# Link Provider implementation and verification

Reference: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Link/{LinkProvider.tsx,LinkProvider.doc.mjs,LinkProvider.test.tsx,useLinkComponent.ts,useLinkComponent.test.tsx}`, `packages/core/src/utils/safeUrl.ts`, and the `LinkProviderCustomLink` template and metadata.

## Existing behavior and named example

- **01–02 (verification only):** `LinkProvider` requires `component` and children and adds no host element or UI variant. Links that use the shared resolver prefer their explicit `render_link` (upstream `as`), then the nearest provider, then their native fallback. A disabled Link skips the renderer. The provider does not rewrite raw HTML anchors.
- **04 (example):** The existing dashboard example is labeled **Link Provider — Custom Link Component**. Its adapter preserves the anchor and intercepts ordinary activation instead of loading `/dashboard`. It uses inline output rather than the upstream toast and does not install a real router.

## Blocked behavior

**03:** `Link` already rejects an unsafe string `href` using the shared Link URL policy, before invoking either renderer. The existing `tests/link.rs` regression covers rejection and verbatim forwarding of accepted URLs. `LinkRenderProps` has a public `Option<String>` `href` and no `to`. The pinned shared renderer checks both inputs, derives a router `to` from `href` when omitted, and passes safe structured objects unchanged. Those parts are not implemented or verified. Completing them needs approval for the destination API and coordination beyond this worktree's file scope. In particular, a shared `LinkRenderProps` field/type migration would affect its public export in `src/lib.rs`, its struct literals in `src/avatar/component.rs`, `src/button/button.rs`, `src/clickable_card/clickable_card.rs`, `src/dropdown_menu/dropdown_menu_item.rs`, `src/token/component.rs`, and `src/top_nav/top_nav_item.rs`, and the shared policy owner `src/utils/safe_url.rs`. None of those files were changed.

## Verification to run

- `cargo test --locked --test link_provider --test link`: SSR coverage for Button and Link renderer resolution, nested providers, explicit overrides, native and disabled fallback, and existing string `href` checks.
- `node tests/link_provider.browser.mjs`: the named example renders a direct anchor with its accessible role and name; Enter and ordinary pointer clicks announce the route without changing the URL, Enter retains focus, and Ctrl/Meta clicks neither run the demo route nor cancel the browser default. The modified-click probe does not open a real tab.

These checks were not run for this change. Real router integration, physical modified-click/new-tab behavior, screen-reader speech, and visual comparison to the published example remain open. The checklist remains open.
