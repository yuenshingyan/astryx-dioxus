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

## Closure evidence

The historical `agent-07` result at `f8e2af30` points to `490a7c89`, already in this worktree's history. The follow-up does not change the hook or example implementation.

- **01:** `reads_the_nearest_provider_instead_of_dom_direction` calls the public hook with no arguments and asserts LTR fallback in an RTL DOM subtree, locale-derived English LTR and Arabic RTL, opposite-direction nested overrides, unchanged outer RTL, and no provider-emitted `dir`. `existing_consumer_observes_provider_direction_changes` asserts that an existing consumer updates from LTR to RTL.
- **02:** The hook's Rustdoc matches the pinned API's usage order. `tests/use_direction_closure.browser.mjs` checks that changing only computed CSS direction preserves the whole LTR canvas bitmap. Switching the provider direction while computed CSS direction stays LTR moves ink at both ends of the time axis; switching back restores the original bitmap on the same canvas. This compares the local canvas output, not pinned appearance. The pinned template draws to the full canvas width and adds a border and radius; the local showcase insets the drawing and does not reproduce that border. Provider example appearance is not part of this hook usage check.
- **03:** Comparing the pinned hook doc and provider template doc confirms no named inline example in the hook doc, but does not support the metadata absence claim. Closure requires the coordinator to correct the requirement to acknowledge the provider-owned template's `exampleFor: 'useDirection'` association. No standalone example was added.

Rust and browser execution are deferred to the coordinator.
