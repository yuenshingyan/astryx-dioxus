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

## Closure assignment LinkProvider-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md`; its provider notes and implementation already contain
the string-only boundary and named example. The saved commit itself repairs the
Stack Toast suite mapping, not LinkProvider. Re-read the pinned upstream
LinkProvider implementation/docs/tests, `useLinkComponent.ts`, `safeUrl.ts`, and
`LinkProviderCustomLink.tsx` directly at the reference above.

No production change was needed for 01, 02, or the navigation interception in 04.
`provider_is_wrapperless_and_leaves_raw_anchors_untouched` adds an exact SSR output
comparison for children-only rendering; existing `link_provider` tests verify
nearest/explicit/native precedence for Link and Button.
`styled_links_reject_either_destination_without_router_or_fallback` adds both
rejection directions for styled Link, requiring absent href/to/target, retained
children, focusable disabled link semantics, and a provider that panics if called.
It also checks that disabling bypasses both provider and explicit renderer.
The existing browser suite now compares `performance.timeOrigin` before and after
Enter and pointer activation, in addition to unchanged location and visible route
output, to detect same-URL document reloads.

**BLOCKED (03, structured destinations):** `Link.href` and
`LinkRenderProps.href` accept `Option<String>`; `with_to` accepts only strings,
and non-text `to` attributes are rejected. Upstream accepts structured destinations,
checks protocol plus host/path assembly, and passes the same object to the router.
Rejecting all objects is not equivalent. Prerequisite: approval for a public
identity-preserving structured destination API for Link/LinkRenderProps and the
shared URL policy extension (owned by `src/utils/safe_url.rs`, outside this
assignment's allowed files). Do not claim this requirement closed with string tests.

Declared executable suites: Rust `link_provider` and `link_provider_closure`, and
browser `link_provider` (the verifier appends `.browser.mjs`). Cargo and browser execution are deferred to the coordinator
as requested; local checks here are syntax/static checks only. No visual parity,
manual-device, or spoken-output claim is made. No reproducible pinned appearance
capture/comparison was added; the browser DOM assertions are behavioral evidence,
not visual evidence.

### Integration assertion repair

The coordinator's integration run passed both `link_provider` tests and the
wrapperless closure test, but failed the destination-rejection test because its
assertion required quoted `tabindex="0"` while Dioxus SSR emitted numeric
`tabindex=0`. The assertion now extracts tabindex values and requires exactly
`["0"]`, accepting either serialization without weakening the focusability or
uniqueness check. No production code changed. A local Python probe verified this
extraction against the reported root, quoted output, and missing, duplicate, and
wrong-value negative cases. Rust and browser reruns remain coordinator-owned.
