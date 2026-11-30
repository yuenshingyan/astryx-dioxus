# RadioListItem checkpoint

RadioListItem composes Item with a native radio and decorative RadioIndicator. RadioList supplies the controlled value, shared form name, control size, and disabled and required settings. Caller-owned native radios remain supported. The input references the row's visible label and description and owns keyboard focus.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `RadioList/RadioListItem.tsx` (`5a012a65cc6e39e8106a2086488058c84c9226cc`) and its spec (`7ae4ab8b2ebda5bcc3eb0a4fe0b495ff3fa4d9ad`). The two shipping examples follow the pinned `RadioListItemBasic` (`13fcaaccf`) and `RadioListItemShowcase` (`4fe80160`) templates.

The row publishes size, selection, and disabled state on the painted Item. Only an enabled row supplies the indicator hover scope. Disabled label, description, and end content use the same opacity as the pinned Item (`33a18f0c`); this does not disable caller-owned controls. A non-interactive row click focuses and activates the same radio as a direct click. No extra tab stop is added. The existing single focus cue follows `input:focus-visible` at the circle, not focus on a nested link or button.

## Checklist changes

- **03:** `start_content` now precedes the circle, as required by the checklist and upstream prop prose. The pinned implementation and its spec FR2 instead put it after the circle. The existing row delegation and trailing slot are unchanged; description links and buttons keep their own action.
- **04:** The `aria-label` attribute names the native input, not the painted row. The typed `accessible_label` takes precedence. Blank overrides fall back to visible label text when no nonblank override is supplied. Callers must include the visible words in a nonblank override, or supply a name if the label has no text.
- **06–07:** `RadioListItemBasic` and `RadioListItemShowcase` reuse the saved controlled shipping fixture, matching the pinned choices, descriptions, initial value and disabled option.

## Verification-only

- **01–02:** `Item` already supplies center (default), start and first-line alignment. The props already require a label and string value. Existing SSR coverage checks the alignment modes, controlled checked and unchecked options, inherited sm/md state, and native disabling of individual items. No new selection or alignment logic was needed.
- The earlier Chrome run verified controlled arrow-key selection, retained focus, native disabled activation blocking, and a visible rich label and description in AX. The extended SSR fixture checks slot order, name attribute precedence and a textless label. `SHOWCASE_URL=… node tests/radio_list_item.browser.mjs` adds slot geometry, independent description actions, accessory-surface activation, AX for a textless label, and selection in both named examples to the existing native focus, hover, opacity, forced-colors and coarse-input checks. SSR and browser suites were not run in this task.
- Open manual checks: compare wrapped-label alignment and slot placement in LTR/RTL and both sizes, check spoken names/descriptions and speech-input targeting, and verify the touch band on real devices after the shared change below. No new visual or raster comparison was performed.

- **Disabled focusability (FR6):** [RadioList's group disabled reason](radio-list-port.md#checklist-implementation) keeps otherwise enabled items focusable and associates the reason with each radio. A disabled group without a reason and individually disabled items still use native `disabled`. This does not add a per-item disabled reason.
- **Focus and callback decisions (OQ1/OQ2):** The circle-local cue follows native `:focus-visible`, including for focusable disabled items. The radio owns the callback, which remains blocked while disabled.
- **Out of assignment:** Press overlay/long-hold and theme indicator replacement remain open.

## Blocked

- **05:** The existing coarse input minimum remains 24px. The row-owned `::after` band needs the shared candidate scan in `src/utils/hit_area.js` (outside the assigned paths) to recognize presentational radio rows by their full rectangles instead of their 24px inputs. Without that change, an enlarged band can claim more than half the real row gap. No partial band or second geometry registry was added. With the shared change, use the row's `::after` for the band and decorate a child instead. Browser verification should cover actual taps into the gap in both orientations, short and tall rows, and disabled and fine-pointer cases.
