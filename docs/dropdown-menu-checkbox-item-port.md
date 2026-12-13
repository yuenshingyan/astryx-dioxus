# DropdownMenuCheckboxItem port

Reviewed Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`DropdownMenu/DropdownMenuCheckboxItem.tsx`, `DropdownMenuCheckboxItem.doc.mjs`,
`menuItemHover.ts`, and the `DropdownMenuGroupWithSelectable` family template.
The checkbox item has no standalone named upstream example.

## Implementation and example

- **02**: Enabled checkbox rows now participate in the popup's mouse-hover
  focus. The existing disabled guard skips unavailable rows on hover without
  excluding them from keyboard navigation.
- **03**: `has_close_on_select` uses the menu's existing selection policy.
  By default a toggle keeps the menu open; an opted-in enabled row closes it.
- Replaced the inline preview with a titled **Canvas display** group in a
  dropdown. It shows independent grid and label toggles, a disabled row, a
  close-on-select row, and an Icon/description/Badge example. The already
  ported **DropdownMenuGroup — Selectable rows** family template is unchanged.

## Verification-only behavior

- **01**: The caller already owns the boolean value. Activation requests its
  inverse without touching sibling values.
- **02**: Existing `aria-disabled`, blocked activation, and arrow/typeahead
  reachability are covered without reimplementing them.
- **04**: Item already renders the label, description, leading Icon, and end
  content. Existing attribute forwarding delivers Dioxus `onmounted` to the
  row root as the equivalent of the upstream ref.
- **05**: The row already owns `menuitemcheckbox` and `aria-checked`; the shared
  CheckboxIndicator supplies decorative paint, not a second control.

## Regression coverage and open verification

`tests/dropdown_menu_checkbox_item.rs` asserts SSR semantics and keeps the
DOM close-policy flag under component control. The browser suite exercises
mouse and keyboard toggles, both close policies and trigger focus return,
disabled keyboard reachability and pointer skipping, grouped accessibility,
slot markup, and the mounted row root. No Rust or browser tests were run in
this worktree; focused execution is left to the coordinator.

Manual screen-reader checks, touch/pen and cross-browser interaction, and
published visual comparisons remain open. The checklist remains open.

## Closure assignment DropdownMenuCheckboxItem-closure-01

Re-read the pinned checkbox TSX and API doc at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, the current implementation,
`docs/queue-recovery.md`, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That saved result changes only
Stack Toast queue verification, not this component. The existing checkbox
behavior and browser assertions already address requirements **01–04**; no
production changes were necessary.

Added `activation_requests_inverse_without_committing_and_disabled_rows_emit_nothing`
to the `dropdown_menu_checkbox_item` Rust suite. It dispatches two clicks for
each checked/unchecked and enabled/disabled combination, asserting that enabled
rows request the inverse twice, disabled rows emit no requests, and rendered
`aria-checked` never changes without a caller commit. Existing browser assertions
cover accepted updates, independent sibling state, keyboard/pointer disabled
behavior, both close policies, slot content, and `onmounted` reaching the row root.

Local checks: targeted rustfmt check, browser JavaScript syntax, and evidence JSON
parsing only. Cargo and browser execution are deliberately left to the coordinator.
No visual comparison, manual device check, or spoken-output check is claimed;
DOM/slot assertions do not establish pinned appearance parity.

## Closure assignment DropdownMenuCheckboxItem-closure-05

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verification only), recovery notes, existing row/indicator/group
implementation, and pinned upstream checkbox source and
`DropdownMenuGroupWithSelectable.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. No production changes were needed
for **05**: the row owns the checkbox role/state and the shared indicator is
decorative. The family example already has Notify me and Retry on failure
inside the titled On completion group.

Added Rust test
`titled_group_rows_own_checkbox_semantics_even_with_conflicting_attributes`:
it checks both values and disabled states, rejects conflicting caller semantics,
and asserts the shared marker is hidden from accessibility, has no control role,
checked attribute or tab stop, and adds no native input. Extended the existing
`dropdown_menu_checkbox_item` browser suite to compare both family rows' explicit
label/state/group-title/marker tuples, resolve the visible group title, verify
accessible checked states, and reject nested exposed controls beneath either row.
These tests verify semantics, not pinned appearance.

Local checks passed: targeted `rustfmt --edition 2024 --check`, `node --check`,
`git diff --check`, and evidence JSON parsing. Cargo and browser execution were
not run, as instructed; the coordinator must run the declared suites. No manual
device or spoken-output checks are claimed. No visual parity claim is made;
that still requires reproducible pinned-reference captures and a real output
comparison. Parent checklist closure remains with the coordinator.

## Blocked implementation

None for the assigned checkbox-item behavioral requirements. Visual parity remains
outside this evidence: it requires reproducible pinned-reference captures and an
actual output comparison before any appearance claim.
