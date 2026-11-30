# DropdownMenuRadioItem checkpoint

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`DropdownMenu/DropdownMenuRadioItem.tsx`, `DropdownMenuRadioItem.doc.mjs`,
`DropdownMenuRadioGroup.tsx`, `menuItemHover.ts`, `menuItemRoles.ts`, and the
`DropdownMenuGroupWithSelectable` family template.

## Implementation and examples

- **02**: Enabled radio rows now use the menu's existing mouse-hover focus
  path. That path skips disabled rows without excluding them from keyboard
  navigation. There is no separate hover highlight.
- The existing sorting example now shows the description, leading clock Icon,
  trailing Badge, and Dioxus `onmounted` access on the same radio row. There
  is no standalone upstream named radio-item example. The existing titled
  **DropdownMenuGroup — Selectable rows** family example remains unchanged.

## Verification-only behavior

- **01**: The group is required and owns the selected value. The row compares
  its required value with the group's value and requests changes on activation.
- **02**: `aria-disabled`, arrow and typeahead reachability, and disabled
  activation guards already exist.
- **03**: Item already renders the required label and optional slots and forwards
  `onmounted` to the `menuitemradio` element. The radio indicator is decorative.
- **04**: The radio row has no variant, size, or color option of its own. The
  group decides whether activation closes the popup; the family example keeps
  it open.

## Regression coverage and remaining verification

`tests/dropdown_menu_radio_item.rs` checks row-level controlled and disabled
attributes, the absence of sequential tab stops, and the required group.
`tests/dropdown_menu_radio_item.browser.mjs` covers root and slot rendering,
disabled accessibility-tree state, arrow/typeahead discovery, blocked keyboard
and pointer activation, mouse-hover focus, exclusive selection, and both
inherited close policies. The browser suite and Rust tests were not run here;
focused execution is left to the coordinator.

Manual screen-reader announcements, touch and pen interaction, cross-browser
behavior, and visual comparison against the published examples remain open.
The checklist remains open.

## Blocked implementation

None for the assigned radio-item requirements.
