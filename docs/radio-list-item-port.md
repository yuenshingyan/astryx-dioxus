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

## RadioListItem-closure-01 verification follow-up

Reviewed the saved Git tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the commit itself changes only the StackToast verifier) and `docs/queue-recovery.md`.
Re-read the pinned RadioListItem implementation and spec blobs listed above. The
assigned 01–04 behavior already exists, so production code is unchanged. The
known upstream start-content implementation/prose discrepancy remains resolved
in favor of the assigned before-circle contract.

- `radio_list_item_closure` adds
  `every_alignment_inherits_both_sizes_and_individual_disabled_state`: all three
  alignments, both sizes and both individual disabled states; native checked,
  disabled and value attributes; rich and plain label references.
- Existing `radio_list_item` SSR tests retain default-prop, slots, textless-label,
  name precedence and blank-name fallback assertions.
- Extended `radio_list_item` browser assertions check an individually disabled
  row remains unchecked, a rich label without an override names a radio in AX,
  and an override retains the fixture's visible label words. Existing real click
  assertions cover independent description links/buttons and row delegation.
- Ran `node tests/radio_list_sync.mjs` successfully, browser syntax validation,
  standalone rustfmt for the new Rust test, and `git diff --check`. Cargo and
  Chrome were not run, as requested; the coordinator must execute the declared
  SSR and browser suites. No manual device, spoken-output or visual parity claim
  is made. Slot rectangles and DOM attributes are not raster comparisons; pinned
  appearance would require reproducible upstream reference captures and an
  executable image comparison, neither supplied for this assignment.

Evidence: `docs/closure-evidence/RadioListItem-closure-01.json`. Parent checklist
closure remains coordinator-owned.

## Integration repair

The coordinator's integration run at `e72f6c777024626cdef270030973c1a9017ff1cf`
passed both focused SSR suites but failed the new rich-label AX description
assertion: a global name lookup selected a different radio named `Large` from
another showcase group. The browser test now resolves the Size fixture's native
input through CDP DOM commands and matches its backend DOM node ID in the AX
tree, then asserts its role, name `Large`, and description `Extra room` separately.
No production code or expected accessibility contract changed. Local Node syntax,
radio sync tests, JSON parsing and diff whitespace checks passed; Cargo and Chrome
remain unrun locally per assignment and browser execution remains coordinator-owned.

## RadioListItem-closure-05 verification follow-up

Reviewed `AGENTS.md`, both radio port notes, `docs/queue-recovery.md`, and
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the saved commit itself changes
only the StackToast verifier). Fetched and read the pinned implementation,
spec, Basic and Showcase templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e` using the source paths and blob IDs
above. The existing controlled shipping fixture matches both templates; no
production or showcase changes were needed for **06–07**.

Extended executable browser suite `radio_list_item` asserts exact group label,
choice values, visible label/description references and disabled state against
the pinned template content. It selects all three enabled choices through their
descriptions and requires both native checkedness and controlled `data-selected`
to agree. Direct input selection and ArrowDown must select Overnight and retain
focus. The Showcase's disabled Same day input and description must not change
selection. Each example must have its own shared native name, and selection in
one must leave the other's checkedness unchanged. These are behavior/content
assertions, not visual comparisons.

**05 remains BLOCKED:** inspection confirms there is still no row-owned band.
The exact prerequisite is coordinator authorization/change to the shared
candidate scan in `src/utils/hit_area.js` (outside this assignment's allowlist),
so neighboring presentational radio rows contribute their full rectangles, not
only their inset native inputs. Then the row can register with the shared watch,
use its `::after` for the band, and leave decoration to a child without adding a
second geometry registry. The existing 24px input assertion is not evidence of
44px row expansion or half-gap clamping.

Pinned appearance is also **BLOCKED**: reproducible reference captures of both
pinned examples (with capture viewport, font, theme and state metadata) and an
executable raster comparison are required; neither is available here. The new
content assertions do not close visual parity. No manual device or spoken-output
check is claimed. Cargo and Chrome were not run per assignment; focused SSR
`radio_list_item`, `radio_list_item_closure` and browser `radio_list_item` remain
coordinator-run suites. Passed locally: `node --check tests/radio_list_item.browser.mjs`,
`node tests/radio_list_sync.mjs`, evidence JSON parsing and `git diff --check`.
Evidence: `docs/closure-evidence/RadioListItem-closure-05.json`. Parent closure is
coordinator-owned.

## Blocked

- **05:** The existing coarse input minimum remains 24px. The row-owned `::after` band needs the shared candidate scan in `src/utils/hit_area.js` (outside the assigned paths) to recognize presentational radio rows by their full rectangles instead of their 24px inputs. Without that change, an enlarged band can claim more than half the real row gap. No partial band or second geometry registry was added. With the shared change, use the row's `::after` for the band and decorate a child instead. Browser verification should cover actual taps into the gap in both orientations, short and tall rows, and disabled and fine-pointer cases.
