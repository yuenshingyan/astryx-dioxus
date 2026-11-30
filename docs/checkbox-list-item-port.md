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

## Blocked outside the assigned paths

- The upstream CheckboxList context also resets at an overlay's layer boundary. That requires a reset in `src/layer/layer_scoped_context.rs`, which was not assigned. Ordinary nesting with a new CheckboxList still supplies its own context.
