# DropdownMenuGroup checkpoint

Source reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `DropdownMenuGroup.tsx`, its English docs and spec, `renderDropdownItems.tsx`, the group cases in `DropdownMenu.test.tsx`, and both `DropdownMenuGroup/` catalog templates.

## Implemented

- **05** — Replaced the inline native-button preview with `DropdownMenuGroupShowcase`: a Version menu with the two named compound groups, real menu rows, and demo toasts on activation.

## Verification-only

- **01–03** — The group already has no finite variants. Its visible, noninteractive title supplies `aria-labelledby`; omitting it leaves the group unnamed unless the caller names it. Action, checkbox, radio-group, and submenu children pass through. The menu controller already traverses rows rather than headings for arrow navigation and typeahead. Put interactive controls in the menu's header or footer, not in the title.
- **04** — Data `Section` already uses the same heading target and styles as the compound group. The Rust data renderer reuses the compound group's `aria-labelledby`; upstream data sections instead use `aria-label` with a hidden-from-AT visual heading. Compound host props reach the group root; pass `dioxus::events::onmounted(handler)` through `attributes` to access the element (the Dioxus counterpart to a ref).
- **06** — Retained `DropdownMenuGroupWithSelectable`: the existing Run settings menu uses compound radio and checkbox rows under Model and On completion. The data API has no selectable row type.

The focused SSR tests cover naming, root props, row order, and supported compound child types. The browser test covers real keyboard focus across group boundaries, heading exclusion from typeahead, action feedback, mounted root access, computed heading parity between data and compound groups, and group names in the Chromium accessibility tree. The existing radio-group browser test also exercises selection in the selectable example.

## Pending and blocked

No implementation blockers. Browser and Rust tests are pending coordinator runs; manual screen-reader announcements and screenshot comparison with the upstream catalog remain open. The checklist remains open.

```sh
cargo test --locked --test dropdown_menu_group
SHOWCASE_URL=http://127.0.0.1:8144 node tests/dropdown_menu_group.browser.mjs
```
