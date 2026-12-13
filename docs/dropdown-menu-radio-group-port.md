# DropdownMenuRadioGroup port

Pinned source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, [`DropdownMenuRadioGroup.tsx`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/DropdownMenu/DropdownMenuRadioGroup.tsx), [`DropdownMenuRadioGroup.doc.mjs`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/DropdownMenu/DropdownMenuRadioGroup.doc.mjs), and [`DropdownMenuGroupWithSelectable`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/DropdownMenuGroup/DropdownMenuGroupWithSelectable.tsx).

## Implemented

- The existing `DropdownMenu` dismisses radio selections by default. Rows now carry the group’s keep-open policy to that same dismissal handler when `has_close_on_select` is false. The parent still owns navigation, activation, dismissal, and focus return.
- The showcase sort menu starts at an explicit `None` and updates caller state on selection.

## Verification-only

- Existing contracts: required `label` and `on_change`; `None` leaves all rows unchecked; `aria-labelledby` takes precedence over `aria-label`; the named root is a non-tabbable `role="group"` with the menu's shared 2px row spacing. Passing `dioxus::events::onmounted(handler)` in `attributes` gives the handler access to the group root, like the upstream ref. Like upstream, the group accepts general children at the type level; callers should pass only `DropdownMenuRadioItem` choices.
- `tests/dropdown_menu_radio_group.rs` covers empty controlled selection, a click that emits the item's value without updating checked state when the caller declines to commit, the two naming attributes, and policy propagation. `tests/dropdown_menu_radio_group.browser.mjs` checks the mounted group root, the exact root's AX name with and without a resolvable heading reference, the 2px gaps between radio rows, keyboard navigation without selection, default close and focus return, keep-open activation, and the titled radio/checkbox composition.
- **05** — The existing `DropdownMenuGroupWithSelectable` matches the pinned example's composition and initial state: Run settings contains a titled Model group with Balanced selected, a divider, and a titled On completion group with Notify me checked and Retry on failure unchecked. The browser suite checks that arrow navigation crosses into the checkbox group, radio and checkbox changes stay independent and keep the menu open, and both sets of changes persist on reopening.
- Rust and browser execution is pending with the coordinator. These assertions do not verify spoken output or pinned visual parity.

## Blocked

- Compile-time enforcement of explicit `value` (including explicit `None`) requires approval to break the published `DropdownMenuRadioGroupProps` builder API, which currently allows omission. Omission still means no selection, never uncontrolled state.
