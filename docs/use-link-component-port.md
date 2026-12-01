# useLinkComponent port

Reference: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Link/{useLinkComponent.ts,useLinkComponent.doc.mjs,useLinkComponent.test.tsx,Link.tsx,LinkProvider.tsx,types.ts}`, `packages/core/src/utils/safeUrl.ts`, and `packages/cli/assets/templates/blocks/components/Link/useLinkComponentHookUsage.tsx`.

## Verification-only findings

- **01:** The existing raw `use_link_component` resolver already selected the explicit renderer before the nearest provider; its `None` represented native fallback. The checked hook uses that resolver rather than adding provider state. `LinkComponent` compares by callback identity (or the native choice), independent of the destinations or children supplied to `render`.
- **04:** The existing **useLinkComponent — Article Cards** example already covered shared custom links using provider routing, opting out, and rendering outside a provider. It retains the same three cases and now uses the checked hook. The demo adapter lives at the provider boundary; `ArticleCard` knows nothing about the router.

## Implemented for string destinations

Use `use_safe_link_component(None)` in shared controls and call `.render(props)` on the result. Pass `Some(LinkComponent::Custom(callback))` to override the provider or `Some(LinkComponent::Native)` (upstream `as="a"`) for native downloads or links outside the app. This API adds no visual variants or router names.

- **02:** `LinkRenderProps::with_to` supplies an explicit string route without changing the public struct layout. Router adapters use `props.to()` to read it or `props.take_to()` before spreading attributes. When omitted, the route is `href`; an explicit empty string is not an omission. `href` remains available unchanged. A native anchor uses `href` only and never emits `to`.
- **03:** The checked renderer validates both inputs with Link's scheme rule before handoff. Rejection of either produces a destination-less native anchor, preserving non-destination props and handlers without calling the router. Styled `Link` shares the same checks and retains its existing disabled behavior for rejected destinations.

## Blocked / compatibility boundaries

The raw `use_link_component` API remains available to existing controls that own their rendering; it is not the checked rendering API. Replacing its return type or adding a required `LinkRenderProps` field would break downstream code and is not part of this change. Upstream also accepts structured router destinations and retains their identity. The existing Rust contract is string-based; a structured extension needs an approved destination API and a corresponding policy in `src/utils/safe_url.rs`, outside this assignment.

## Verification to run

- `cargo test --locked --test use_link_component --test link_provider --test link`: nested providers, explicit custom/native overrides, fallback, default/explicit/empty `to`, verbatim `href` handoff, native download attributes, and rejection of either destination before calling a router.
- `node tests/link.browser.mjs`: Article Cards navigation, native opt-out and download markup, rejected route DOM, and focus/node continuity across a route-prop update followed by keyboard activation.

Neither suite was run for this change. Real router integration, physical downloads, non-Chromium behavior, and visual comparison of the named example remain open. The checklist remains open.
