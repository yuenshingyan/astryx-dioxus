# useDirection port

Audited against Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/i18n/useDirection.ts), [API docs](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/i18n/useDirection.doc.mjs), context, provider, exports, tests, and provider-owned example.

## Implemented

- **01:** Exposed the existing no-argument hook as `astryx_dioxus::use_direction` and re-exported its `TextDirection` return type. Kept `InternationalizationProviderProps::use_direction()` intact.
- **02:** Documented the usage order: CSS logical properties for spacing and alignment, shared CSS mirroring for directional icons, then lazy reads of computed DOM direction for keyboard and gestures. Reserve the hook for render-time computations such as a canvas time axis, not conditional margin or padding.

## Verification only

- **01:** The existing implementation reads the nearest provider reactively and falls back to LTR without one. It does not read or set DOM `dir`.
- **02–03:** The existing provider showcase (`examples/showcase/internationalization_provider.rs`) already demonstrates the named canvas example and redraws on direction changes. No duplicate example was added. The hook's own API doc has no named inline example.

## Blocked verification

- **03:** The broader claim that there is no associated template metadata does not match the pinned source: [`packages/cli/assets/templates/blocks/components/InternationalizationProvider/useDirectionHookUsage.doc.mjs`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/InternationalizationProvider/useDirectionHookUsage.doc.mjs) lives under the provider but explicitly sets `exampleFor: 'useDirection'`. This is a checklist discrepancy, not a missing showcase implementation.

## Tests and open checks

- `tests/use_direction.rs` exercises the public hook in SSR: LTR fallback, RTL locale, nested override and outer scope, independence from DOM `dir`, and an update to an existing consumer.
- The existing `tests/internationalization_provider.browser.mjs` exercises computed direction and canvas pixels through LTR → RTL → LTR without replacing the canvas. No new DOM behavior was introduced. Neither the Rust tests nor the browser test was run in this worktree.
- Manual visual comparison of the provider's sparkline with the pinned example remains open.
