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

## Closure evidence

The saved queue at `f8e2af308` names `fedfe2b0` as its applied result. That
commit is already in this branch, so no production code was changed. The pinned
implementation, API docs, and `DropdownMenuRadioItem.spec.md` agree on required
`value` and `label`, optional slots, and the lack of item-local variant, size,
or color props. The Rust component signature has the same required inputs and
no such visual props.

- `dropdown_menu_radio_item` (Rust) checks both controlled matches, including a
  selected disabled row, and rejects a label string as a value match. It also
  checks disabled and tab-stop attributes and the missing-group error boundary.
- `dropdown_menu_radio_item` (browser) checks the mounted `menuitemradio` root,
  slot order and omissions, the disabled Chromium accessibility-tree state,
  focus via arrows and typeahead, inert keyboard and pointer activation, and
  exclusive selection and both inherited close policies.
- `dropdown_menu_radio_group` (browser) checks the same titled Model and On
  completion groups, divider, and initial selections as the pinned
  `DropdownMenuGroupWithSelectable` recipe. It asserts that selection moves
  from Balanced to Fast to Thorough without closing Run settings.

Rust and browser execution is left to the coordinator. The Chromium
accessibility-tree assertion does not verify spoken output. No manual device
or cross-browser checks were performed. The checklist remains open.

Pinned appearance is not verified by these DOM tests. A visual comparison
requires reproducible reference captures of the open `DropdownMenuGroupWithSelectable`
recipe (template blob `12d35ca5e4cd3a63e849121718db21537fa5c9a9`) rendered with
Core and the theme built at the pin, and pixel comparison against matching
Dioxus captures in the same browser, viewport, DPR, font, theme, and input state.
There is no radio-item-specific named template or pinned capture for this recipe.
