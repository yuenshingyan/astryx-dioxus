# useTypeahead port

Compared against Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useTypeahead.ts), [contract](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useTypeahead.doc.mjs), [shared matcher](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/utils/typeaheadMatch.ts), and [country template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useTypeaheadHookUsage.tsx).

## Implementation

- `useTypeahead:01–04`: The public `use_typeahead` hook takes required live DOM-order labels (`None` stands in for null/undefined) and `on_match`. Disabled and unmatchable slots are skipped without changing the index mapping. The optional current item advances single-character searches but remains eligible for longer prefixes. The default is no current item; the default reset boundary is 750 ms. A monotonic deadline replaces the upstream timer, so unmount leaves nothing scheduled. `reset()` still clears the prefix immediately when a mounted collection closes.
- `useTypeahead:05–06`: Call `on_key_down` with the Dioxus event, or `on_native_key_down` with the browser's `KeyboardEvent`. The JS controller also reads `nativeEvent.isComposing` on React-shaped events. Call typeahead before arrow navigation, prevent default on `true` if appropriate, and delegate only on `false`. Bare Space, shortcuts, navigation and IME keys are left to the caller. Typeahead does not read or move focus, modify markup, or own selection. It is for collections, not text inputs. It has no tokens or style variants.
- **useTypeahead — Type to Focus a Country** is in `examples/showcase/use_typeahead.rs`: arrows and typed prefixes delegate to `useListFocus`, repeated `b` cycles, `e` finds Éire, and only button activation changes the selection. Leaving the group resets the query. The inner `VStack` uses its custom native root so Dioxus can attach bubbling focus listeners to the same element that carries the group semantics and layout.

## Verification-only / preserved work

- The existing `src/utils/typeahead_match.js` supplies case, accent, stroked-letter and Turkish-I folding and exact-match preference. The hook passes one-based positions internally so the shared matcher's exact pass does not mistake DOM index zero for no result. Callbacks still use zero-based DOM indices. The shared matcher, TreeList, and the editable Typeahead component are unchanged.
- Passed: `node tests/use_typeahead.browser.mjs --logic-only` (live ordering, preserved slots, default origin and wraparound, disabled skipping, renewed and expired deadlines, reset before reopening, and exact/folded Unicode matching). The `á` regression expected index 0 (`Álpha`) after wrap but got index 1 (`Almond`) before the fix.
- The assigned hook requirements (`useTypeahead:01–04`) have no visual output to compare; the showcase appearance is outside their scope.
- Not rerun: `cargo test --locked --test use_typeahead` (public defaults and SSR semantics, including vertical layout on the native group root). The integration run failed before the repair because `VStack` does not expose `onfocusin` as a prop.
- Not run: Wasm compilation and `node tests/use_typeahead.browser.mjs` (native keyboard events, actual focus delegation, cycling/wrapping, arrow fallback and Space). With `USE_TYPEAHEAD_SHOWCASE_URL` set after registration, the browser suite also checks roving tabindex after focus enters an item, country prefix search, blur reset and activation.
- Manual checks still open: native dead-key/Option and IME behavior across Firefox/Safari, screen-reader focus versus pressed-state announcements, and the example’s focus ring and layout compared with the pinned template.

## useTypeahead-closure-05 evidence

- This headless hook is for menu, listbox, select, and tree patterns: call it first and let its `on_match` callback delegate to the collection's existing list or grid focus manager. Leave text inputs unwired so the field owns typing. No hook-rendered UI or style variants are in scope; the menu markup check is not a visual comparison.
- `node tests/use_typeahead.browser.mjs --logic-only` checks a printable React-shaped keydown and rejection of nested native composition. The browser branch traces the native return value before navigation: a matched or unmatched printable key skips navigation, while ArrowDown reaches it and changes focus. A reporting-only callback leaves focus and markup unchanged; only delegation to `focusItem` moves focus. The unwired input's keydown reaches neither handler.
- No production changes were needed. Cargo and the Chrome-dependent assertions were left for the coordinator. No device or spoken-output checks were performed.

## Blocked integration

- `examples/showcase.rs` is outside the assignment. Register `examples/showcase/use_typeahead.rs` there and render `UseTypeaheadExamples {}` to expose the example and enable the live bridge check.
- The assigned files place the standalone hook in `src/utils/use_typeahead.rs`, explicitly registered by `src/lib.rs`. To keep the Rust source under the upstream hook directory instead, `src/hooks/use_typeahead.rs` and `src/hooks/mod.rs` must be in scope.
- The controller compiles the bundled, static matcher source once because the existing matcher is a classic script, not an importable module. This inherits the dynamic-script CSP restriction of the current TreeList implementation; no event or label data is evaluated. Removing that restriction without duplicating the matcher requires coordinating edits to `src/utils/typeahead_match.js` and its existing embedding site, `src/tree_list/component.rs`, both outside this assignment.
