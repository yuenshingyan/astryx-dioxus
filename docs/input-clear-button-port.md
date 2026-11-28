# InputClearButton checkpoint

InputClearButton stays Field-owned and crate-private. The native `type="button"` delegates to the shared small ghost Button; the caller owns the contextual name, value and focus. The generic tooltip is independently localized with `@astryx.inputClearButton.tooltip` (“Clear”). Non-touch `pointerdown` and all `mousedown` defaults are cancelled; touch `pointerdown` stays uncancelled so WebKit can emit a click.

The 20px height now belongs to the clear button across hosts rather than to TextInput. Button still owns its icon-only aspect and nonshrinking sizing. TextInput still owns the trailing margin. The decorative small close glyph uses the pinned default path and resolves the secondary icon token instead of inheriting Button's text color. As an adaptation to Icon's inline color, the glyph reads `--input-clear-icon-color` with the secondary-token fallback; full upstream registry and styling overrides are not implemented.

TextInput shows Clear only for a nonempty, editable value with `has_clear`. Its contextual name uses `@astryx.textInput.clearLabel` with `{label}` substitution; catalogs should include the localized action word in both strings. Clear requests one empty string through the existing `on_change` and restores focus. On web it focuses the mounted input synchronously with `preventScroll`, including for Button's programmatic touch-band click (which can have `detail == 0`). Other renderers keep the mounted focus fallback. This preserves the Rust callback API: there is no synthetic DOM `input` event or upstream `changeAction` pipeline. The opt-in native search field still hides the browser's duplicate clear affordance where supported.

## Pinned source and showcase

Git-blob hashes checked against `/tmp/astryx-next/tree.json` at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| Source | Blob |
| --- | --- |
| `Field/InputClearButton.tsx` | `750b7a288f6ba6e0aa494bf17888ba30dc3fd703` |
| `Field/InputClearButton.test.tsx` | `ddd8da673cb1fc9fa1317ecbf25dab8551495046` |
| `Icon/defaultIcons.tsx` | `8bd4b70b6a505e3ace376cce5db8adc17477364b` |
| `TextInput/TextInput.tsx` | `1238f45e2d9550e7fee049812637dba586f33665` |
| `TextInput.spec.md` (FR5) | `81265924d60251b6add6c4a2befbb5b3fa63d4ed` |
| `Field.spec.md` (theme targets and touch audit) | `6a80f424509a533b4ed8dcd05f6b4809df1d14a5` |
| `docs/families/input-fields.md` (FR11) | `4413cdaa1c1c4a58acad5b2f5befb0f67aa5d8f6` |
| `AST-094-touch-presentations/spec.md` (FR42) | `a64ae86f50a86afaaeb8eec48eaea5adb0094b9b` |
| `TextInputSearch.tsx` | `47eeb2647803915f6df5c82fd55c6d8fdaccfed6` |
| `TextInputSearch.doc.mjs` | `af1c4c1ed026076ab2e6f7e989552bc8bcb7d627` |

There is no standalone InputClearButton spec or template in the pin. The Search showcase follows `TextInputSearch.tsx`: 300px column (capped at available width), vertical Stack with gap 3, decorative magnifiers, empty query and lowercase `design systems` filter. The TSX uses visible labels and default text inputs; the metadata's “hidden label” description does not match the rendered source. The native search/loading regression is separate from this arrangement.

## Verification and integrator handoff

Earlier Chrome runs covered DOM/AX naming, empty/disabled/read-only omission, keyboard and mouse activation, and focus for the old arrangement. For this change, formatting, bundle verification, both browser scripts’ syntax checks, and `cargo-slot test --locked --test input_clear_button --test text_input` passed (four tests). SSR exercises native button markup, decorative artwork, separate contextual/tooltip localization and TextInput visibility. The native showcase compile was stopped while waiting for the shared cargo slot and did not run. No browser or WASM checks ran for this change; neither SSR nor synthetic pointer events establish native touch activation or iOS keyboard retention.

- Run `tests/input_clear_button.browser.mjs` and `tests/text_input.browser.mjs` against the integrated showcase with `SHOWCASE_URL`. Recheck host layout and focus in the existing Number/Date/Time/Typeahead/Tokenizer regressions where they share Clear.
- Compare Search with the pinned original at matched viewport, theme, and typography. Check a 20px nonshrinking button and the small secondary glyph across several hosts, light/dark, narrow LTR/RTL and while spinner/status siblings appear. Compare default, hover, focus-visible, pressed, reduced-motion and forced-color states. Observe that the tooltip becomes visible and stays separate from the contextual name; confirm tooltip/name and focus announcements with assistive technology, including a locale override.
- Use a real iOS WebKit device: clear a focused field without dismissing the keyboard; tap Clear from outside focus and confirm one change, input focus, a visible software keyboard and no page scroll jump. Check keyboard activation separately. Desktop Chrome mouse/AX checks do not establish these outcomes.

## Remaining shared and approval gates

- Button/press must supply owner-specific touch growth in both real hit testing and the CSS hit surface. The generic 44px band does not stop at half the gap to noninteractive siblings or at 2px toward a beside-part; a component-only CSS patch would not constrain JS retargeting. Verify adjacent spinner/status/chevron taps are not stolen and edge-band taps clear exactly once after the shared change.
- The popup-aware variant needs Layer-trigger owners to supply keep-open pointer-down and click-capture handling. Once integrated, verify activating Clear leaves an already-open popup open and preserves the caller's focus policy.
- Icon's named close registry override is shared work. Public export and upstream `xstyle`, `iconClassName` and data-attribute seams need API approval. Other input owners still own their contextual names; a localized primitive tooltip alone does not ensure label-in-name across those hosts. TextInput's upstream optimistic `changeAction` and cancellation pipeline also remains outside the current API.

The InputClearButton subentry and TextInput Search template remain open; this is not a visual, device, assistive-technology or public API parity claim.
