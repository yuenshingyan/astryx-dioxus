# CheckboxList

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/CheckboxList/` (component, context, item, `requiredGroup.ts`, docs and required-group tests), `docs/specs/components/CheckboxList/CheckboxList.spec.md`, and the three CheckboxList CLI templates. The checklist stays open.

## Implemented in this assignment

- **03–04:** Explicit required groups use Field's required marker rules; `is_optional` takes precedence when both flags are set. FormLayout defaults do not themselves require a CheckboxList. A required editable group gives native `required` to its first enabled, editable option in DOM order while none is checked. The group reacts to controlled options' state and observes row moves through the shared content observer. The browser owns validation and focus; the application's status supplies visible error text. As upstream, with no eligible option there is no native validation target; callers must handle a required group with no editable options.
- **06:** Group disabled and read-only state reaches each row and native checkbox. Disabled options stay focusable via `aria-disabled` and reject interaction. Only `is_disabled` activates the group reason, which describes both the group and every checkbox via one shared hover/focus tooltip. Read-only options reject changes without the disabled treatment.
- **01, 07:** Compact density now selects the small checkbox inside CheckboxList. `container_class` / `container_style` apply to Field outside InputGroup and horizontal-label layouts; `control_class` / `control_style` target the `role="group"` visual control, never the native input. An error status also marks each checkbox invalid, even without a message. Width and detached messages remain owned by Field.
- **08–10:** `examples/showcase/checkbox_list.rs` reproduces the named notification preferences, select-all with indeterminate state, and trailing pricing badges templates. A separate export form demonstrates validation, read-only, and a disabled reason.

## Verification only

- **01–03, 05, 07:** Reused the List densities and divider default, collection `value`/`on_change`, standalone `is_checked`/`on_check`, per-item optimistic action spinner/busy behavior, Field label and description, and detached warning/error/success rendering. No group `default_value` was added.
- `tests/checkbox_list.rs` adds checks for required marker rules, disabled and read-only attributes, reason reference order, error state, density/checkbox size, and style slot targets. `tests/checkbox_list.browser.mjs` adds bulk selection, trailing content, native submit and focus across keyed reorder, disabled tooltip discovery by keyboard and mouse hover, and disabled/read-only activation guards. `tests/checkbox_list_item.browser.mjs` retains the standalone and pending interaction coverage. Browser and Rust tests were not run in the assignment worktree.
- Manual screen-reader speech, disabled-reason behavior on physical touch devices, and matched upstream visuals (including compact sizing, read-only paint, and the three templates) remain open.

## Closure follow-up: CheckboxList-closure-01

- Reviewed `AGENTS.md`, both CheckboxList port notes, recovery notes and saved
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. The assigned production files and
  existing CheckboxList suites are unchanged from that saved result. Re-read
  pinned `CheckboxList.tsx`, `CheckboxListContext.tsx`, `requiredGroup.ts` and
  `CheckboxList.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
- No production changes: the requested defaults, collection/standalone modes,
  optional precedence and native validation are already present.
- Added `tests/checkbox_list_closure.rs` for omitted defaults and standalone
  checked state. Added `StandaloneRequiredClosureExample` and
  `tests/checkbox_list_closure.browser.mjs` to assert validation skips both an
  individually read-only and disabled option, standalone selection clears and
  restores required, optional overrides required, and status remains caller-owned.
- Evidence and executable suite names are in
  `docs/closure-evidence/CheckboxList-closure-01.json`. Cargo and Chrome were not
  run, as requested; the coordinator must execute the declared suites.
- No appearance closure is claimed. Pinned appearance remains **BLOCKED** on
  reproducible upstream rendered reference captures (fixed browser, viewport,
  device scale, fonts, theme and states) and an actual image comparison with
  Rust output. DOM/attribute assertions do not establish visual parity. No
  manual device or spoken-output checks were performed.

### Integration assertion repair

- The coordinator's integration run passed all seven `checkbox_list` tests but
  failed the new closure test's document-wide absence check for
  `data-label-hidden`. CheckboxListItem intentionally hides its native labels.
- Scoped that check to the opening attributes of the group label resolved by
  `aria-labelledby`; production code is unchanged. Replayed the captured failing
  HTML with Python: the visible group passes despite hidden row labels, and a
  hidden-group mutation fails. This is an assertion replay, not a Rust suite run.
- Cargo and Chrome remain unrun here; the coordinator must rerun declared suites.

## Closure follow-up: CheckboxList-closure-05

- Reviewed the recovery notes and saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`;
  existing assigned behavior and prior tests are retained, with no production changes.
  Re-fetched pinned `CheckboxList.tsx`, `CheckboxListContext.tsx`, documentation,
  and `CheckboxListSelectAllPattern.doc.mjs` / `.tsx` at the revision above.
- **05:** Extended `checkbox_list_item` browser assertions to activate a second
  item while the first action is pending, check both optimistic values and
  per-row/input busy/spinner state, settle one action while the other stays busy,
  and assert final accepted selection. Existing tests cover declined/accepted
  actions and same-item repeat activation guards.
- **06:** Added `disabled_message_is_not_an_individual_items_reason`: a reason
  without group disabling produces neither tooltip nor description references,
  even with a disabled child. Extended the existing read-only browser case to
  reject native click as well as Space and remove tooltip description references.
  Existing tests cover focusable disabled options and hover/focus discovery.
- **07:** Added
  `every_status_supports_optional_messages_and_only_error_invalidates_items`
  across warning/error/success and absent/empty/nonempty messages. It checks
  detached status, one message ID, description reference and per-input invalidity.
  Existing tests cover label/description, children, width and style-slot targets.
  **BLOCKED:** upstream accepts no root styling props, but public legacy `class`
  and `style` aliases remain. Exact prerequisite: approval to remove those public
  setters (a breaking API change); this assignment does not silently remove them.
- **08:** Extended `checkbox_list` browser assertions to check all five original
  labels and initial checked/mixed states and the AX `checked=mixed` property of
  Select all. Existing Space interactions assert partial → all → none → partial.
- Validation performed here: direct rustfmt on the changed Rust test, Node syntax
  checks of both changed browser suites, and `git diff --check`. Cargo and Chrome
  were not run per instruction; the coordinator must execute the declared suites.
  No manual device or spoken-output checks were performed.
- Pinned appearance remains **BLOCKED**: reproducible rendered upstream captures
  at the pin, with browser/version, viewport, scale, fonts, theme and states fixed,
  and an actual image-comparison test against Rust output are required. No raster
  comparison is present or claimed; DOM, AX and computed-opacity checks are not
  visual parity evidence. Evidence is in
  `docs/closure-evidence/CheckboxList-closure-05.json`.

## Closure follow-up: CheckboxList-closure-09

- Reviewed `AGENTS.md`, both port notes, recovery notes and saved Git result
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. The named notification and
  end-content examples are unchanged from that result; the later standalone
  required fixture is unrelated and retained. No production/showcase code changed.
- Fetched and read `CheckboxListShowcase.doc.mjs` / `.tsx` and
  `CheckboxListWithEndContent.doc.mjs` / `.tsx` from
  `packages/cli/assets/templates/blocks/components/CheckboxList/` at
  `476a3153417dbf75c565f7df05b0784e94ddd59e`. **09** has no metadata description;
  **10** describes contextual trailing price/status badges. The current examples
  already match their labels, descriptions, initial selections and badge variants.
- Extended executable browser suite `checkbox_list`: `notificationOptions`
  compares all three visible label/description/initial-selection tuples and AX
  checkbox names, descriptions and checked values. `expectedAddOns` / `addOnRows`
  compare all three labels, descriptions, initial selections, trailing badge
  labels and success/info/purple variants; AX assertions ensure badge text is not
  folded into checkbox names. Space toggles Pro then Free independently, checks
  unchanged badge content/variants after each update, and restores the original
  selection. Both named lists assert dividers. These are behavioral assertions,
  not visual comparisons.
- **09–10 appearance BLOCKED:** no reproducible upstream rendered reference
  captures or actual raster-comparison test are available in the reviewed saved
  evidence. Required prerequisite: captures of both templates at the pinned
  revision with browser/version, viewport, device scale, fonts, theme and selected
  states fixed, then an executable comparison against matching Rust captures.
  DOM, AX and badge variant checks do not establish pinned visual parity.
- Validation: `node --check tests/checkbox_list.browser.mjs` and
  `git diff --check`. Cargo, Chrome and all runtime suites were not run per
  assignment; coordinator must run the declared suites. No manual device or
  spoken-output checks are claimed. Evidence is in
  `docs/closure-evidence/CheckboxList-closure-09.json`; parent closure stays open.

### CheckboxList-closure-09 integration repair

- The coordinator reported seven passing `checkbox_list` Rust tests, then an AX
  description assertion failure for Enterprise. The assertion searched the whole
  showcase by checkbox name, which is not a unique element identity (the showcase
  also contains an Enterprise selectable card). No production code changed.
- `checkbox_list` now resolves `#checkbox-list-add-ons input` through CDP DOM,
  asserts exactly three inputs, and requests each exact input's partial AX tree.
  It still asserts role, badge-free name, exact description and checked property;
  it no longer accepts a same-named checkbox from another example.
- Validation: Node syntax check, `git diff --check`, and a mocked-CDP replay of
  the actual changed assertion block. The replay passes the scoped inputs despite
  an unrelated Enterprise checkbox and rejects missing-input, missing-description,
  badge-contaminated-name and wrong-checked mutations. This is an assertion replay,
  not a browser runtime test. Cargo and Chrome remain unrun per instruction;
  coordinator must rerun `checkbox_list`. Pinned appearance remains blocked on
  the reference captures and image comparison described above.

## Blocked / follow-up

- **07:** The existing public `class` and `style` setters in `src/checkbox_list/component.rs` are retained as field aliases until their breaking removal is approved. No root styling props were added.
- The previously recorded overlay context reset is outside the assignment: `src/layer/layer_scoped_context.rs`. A nested CheckboxList still creates its own context.
