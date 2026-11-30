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

## Blocked implementation

None for the assigned checkbox-item requirements.
