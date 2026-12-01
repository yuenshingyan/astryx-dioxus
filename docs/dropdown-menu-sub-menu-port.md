# DropdownMenuSubMenu — checklist follow-up

Source-compared `DropdownMenuSubMenu.tsx`, its English API, and the `DropdownMenuWithSubmenu` template at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The previous implementation and evidence are in `docs/dropdown-sub-menu-port.md`.

## Implementation

- **03, 06:** Returning to a flyout cancels its hide timer without preventing a subsequent leave from scheduling another. A mouse moving onto an enabled trigger focuses it without transferring focus into the flyout. A click shortly after hover-open confirms it; a later pointer click can close it.
- **04, 06:** The viewport size cap applies to the flyout body, not its anchor-positioned box, so Chromium can try the inline flip. If neither side fits, a final viewport placement keeps the surface reachable. The default remains intrinsic with a 160 px minimum, and a custom minimum can grow for content.
- **08:** In a regioned submenu, Tab moves through the header, the menu as one stop, and the footer; arrow navigation still enters the rows from that stop. Header and footer remain outside the submenu's own `role="menu"`.
- **09:** Disabled triggers now also prevent pointer focus on mouse down, without preventing keyboard navigation or replacing host listeners. The existing capture handlers continue to spend the disabled click and reserved open keys before they reach the caller.
- Kept the existing `DropdownMenuWithSubmenu` family example. Added separate flyout, nested drill-in, loading/disabled and modal fixtures. Upstream has no additional named submenu template.

## Verification only / still open

- `tests/dropdown_menu_sub_menu.rs` asserts default disclosure and delays, spinner placement, distinct menu test ID, and ContextMenu slot suppression.
- `tests/dropdown_menu_sub_menu.browser.mjs` exercises hover reentry and late click, open/close notifications, trigger mount and handler delivery, content growth and viewport placement, nested drill-in and checkbox selection, dialog Tab and deferred blur, and an adaptive touch open after a pointer-kind change. The existing `tests/dropdown_sub_menu.browser.mjs` covers plain flyout naming and RTL navigation.
- The coordinator runs SSR, browser and shared checks and regenerates `assets/astryx.css`; no browser or Rust build was run for this follow-up. Confirm real touch/pen and diagonal hover intent, placement in other engines and RTL, dark/forced-colors appearance, spinner announcements, and screen-reader exposure of nested dialogs. The checklist remains open.

## Blocked / out of scope

- **08:** The dialog is still a DOM descendant of the *parent* menu. Moving regioned panels to an upstream-style sibling host needs approval for changing surface ownership. Diagonal hover uses a close delay rather than the upstream safe triangle.
- **05:** ContextMenu supports compound child rows but has no data-mode `items` API; adding it would require changes to `src/context_menu/component.rs`, outside this assignment. DropdownMenu's nested data path is unchanged.
- The named family example already lives in `examples/showcase/dropdown_sub_menu.rs`, outside this assignment. Its previously omitted decorative icons were not changed or duplicated.
