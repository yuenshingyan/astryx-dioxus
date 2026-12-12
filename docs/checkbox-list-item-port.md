# CheckboxListItem

Pinned source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `CheckboxList/CheckboxListItem.tsx`, `CheckboxListContext.tsx`, `CheckboxList.tsx`, the item spec and English documentation, and the `CheckboxListItemBasic` and `CheckboxListItemShowcase` templates.

## Implemented

- A parent `CheckboxList` with `value` owns selection, even when the vector is empty. A missing item `value` raises a Dioxus render error. The item proposes an updated vector to the parent instead of calling `on_check`. In a plain `List` or a value-less `CheckboxList`, the existing `is_checked`/`on_check` contract stays in place.
- Explicit item loading and a pending parent `change_action` reuse CheckboxInput's spinner and activation guard. The parent shows its optimistic selection during the action, then restores the caller's value. Only an item whose own request is pending is automatically busy.
- The editable row surface delegates to the native checkbox without adding a tab stop. Links and buttons in rich slots keep their own actions. On a coarse primary pointer the row and its checkbox share press feedback; on a fine primary pointer the checkbox paints its own press. This follows the assigned checklist and pinned English documentation; the pinned implementation and spec instead give a delegating row press ownership for mouse and pen as well.
- The upstream Basic and Showcase examples now use controlled email preferences with their original descriptions, initial selections, dividers and disabled Beta program row. The existing inline Pro plan/Recommended example now uses the `aria-label` override spelling. As upstream does, the override is passed to the composed checkbox's visually hidden native label rather than adding an ARIA label to the row. Callers must retain all visible label words in an override.

Within a CheckboxList, rows now also inherit compact checkbox sizing, group disabled/read-only state, and invalid state. A disabled group's shared tooltip ID follows the row description in the checkbox's accessible description. See the [CheckboxList port notes](checkbox-list-port.md) for group validation and coverage.

## Verification only / open

- Existing checked, unchecked, and mixed states, disabled default and behavior, rich label/description association, end slot, and Item's center/start/first-line layout are reused. `tests/checkbox_list_item.rs` adds cases for missing identity, collection precedence, busy markup, and the name override. `tests/checkbox_list_item.browser.mjs` adds native activation checks in both modes, interactive-slot isolation, explicit and pending busy guards, accepted and declined changes, AX names and descriptions, wrapped alignment geometry, and coarse/fine computed press paint. The existing `tests/checkbox_list.browser.mjs` still covers keyboard focus and disabled activation. Neither Rust nor browser tests were run for this assignment.
- Manual screen-reader speech (including Pro plan/Recommended), physical touch-device behavior, and matched upstream raster and pressed/release motion remain open. The checklist stays open.

## Closure follow-up: CheckboxListItem-closure-01

- Reviewed `AGENTS.md`, both port notes, recovery notes, and saved Git result
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. The existing item implementation,
  Rust tests and browser suite are unchanged from that saved result. Re-fetched
  and read pinned `CheckboxListItem.tsx`, `.doc.mjs`, and the item spec at the
  revision above. No production changes were needed for requirements 01–04.
- Added `tests/checkbox_list_item_closure.rs`: a six-case standalone state matrix
  across List and value-less CheckboxList checks checked/mixed state, idle and
  enabled defaults, absent spinner and default center alignment. A separate
  assertion checks omitted checked state defaults to unchecked.
- Added `CheckboxListItemClosureExample` in the existing showcase and executable
  `tests/checkbox_list_item_closure.browser.mjs`: scoped AX name/description/mixed
  checks, visible-word retention in the explicit name, independent mouse/Space
  activation of a button in the rich label, separate trailing content, and exact
  standalone callbacks for mixed → checked → unchecked → checked. Existing
  `checkbox_list_item` suites retain missing-identity, collection precedence,
  pending/explicit loading guards, rich link/description/end-button isolation,
  and wrapped alignment geometry coverage. These are not raster comparisons.
- Validation: direct rustfmt, Node syntax checks on both item browser suites,
  JSON parsing and `git diff --check`. Cargo, Chrome and runtime suites were
  intentionally not run; coordinator must execute the suites declared in
  `docs/closure-evidence/CheckboxListItem-closure-01.json`.
- **Appearance BLOCKED:** no reproducible upstream rendered reference captures
  or actual image-comparison test were found in the reviewed evidence. Exact
  prerequisite: captures at the pinned revision with browser/version, viewport,
  device scale, fonts, theme and states fixed, followed by an executable image
  comparison against matching Rust captures. DOM, AX and geometry checks do
  not establish visual parity. No manual device or spoken-output checks were
  performed. Parent closure remains with the coordinator.

## Closure follow-up: CheckboxListItem-closure-05

- Read project instructions, both port notes, recovery notes, and saved Git result
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Reviewed current code against that
  result: assigned production behavior and named examples already exist; later
  closure-01 and CheckboxList tests are retained. No production changes needed.
- Re-fetched and read pinned `CheckboxListItem.tsx`, its English documentation,
  `docs/specs/components/CheckboxList/CheckboxListItem.spec.md`, and both
  `CheckboxListItemBasic` / `CheckboxListItemShowcase` `.doc.mjs` and `.tsx`
  templates under `packages/cli/assets/templates/blocks/components/CheckboxListItem/`.
  The documented coarse/fine policy differs from pinned implementation/spec;
  requirement 05 follows the assigned policy, as already documented above.
- **05:** Existing `checkbox_list_item` browser suite holds the fine-pointer box
  and asserts box paint without row paint. For coarse box, label and description
  it asserts shared row/box paint, one alternating checked change per release,
  and removal of both paints. These computed-style tests are not raster parity.
- **06:** Strengthened `aria_label_replaces_rich_label_reference_without_naming_the_row`
  to render the actual Recommended Badge beside Pro plan. Browser `checkboxAX`
  resolves the exact inline example input via DOM and its partial AX tree, asserts
  `Pro plan Recommended option`, visible-word inclusion, retained badge text and
  no row aria-label. AX assertions do not claim actual spoken output.
- **07–08:** Existing example tuple comparison checks all labels, descriptions,
  initial selections, disabled Beta and divider differences. Added exact-input AX
  name/description/checked/disabled assertions for all seven rows. Basic retains
  controlled label-click and Space changes; Showcase now toggles Marketing via
  description and Space, rejects Beta label/description/box clicks and Space, and
  asserts the final four-item selection stays `[true, true, false, false]`.
- Validation: direct rustfmt, Node syntax check and `git diff --check` only.
  Cargo, Chrome and runtime suites were not run, per assignment. Coordinator must
  run `checkbox_list_item` Rust and browser suites listed in the evidence JSON.
- **Pinned appearance BLOCKED:** missing reproducible upstream rendered reference
  captures at the pin, with browser/version, viewport, scale, fonts, theme and
  interaction states fixed, and an executable image-comparison test against
  matching Rust output. No reference raster or image comparison is claimed;
  DOM, AX and computed paint cannot establish visual parity. No manual device
  checks or spoken-output checks were performed. Parent closure is coordinator-owned.

## Blocked outside the assigned paths

- The upstream CheckboxList context also resets at an overlay's layer boundary. That requires a reset in `src/layer/layer_scoped_context.rs`, which was not assigned. Ordinary nesting with a new CheckboxList still supplies its own context.
