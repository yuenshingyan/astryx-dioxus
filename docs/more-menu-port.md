# More Menu: port and verification status

Compared the [MoreMenu implementation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/MoreMenu/MoreMenu.tsx), English API docs, tests, all five templates, and the delegated DropdownMenu and adaptive policy at Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`. The checklist remains open.

## Implemented

- **03–06:** `src/more_menu/mod.rs` forwards DropdownMenu's typed `items`, logical alignment, presentation policy, and controlled visibility/change requests. The existing compound children API remains available for anchored menus; use the data API for sheet or adaptive presentation. Placement and interaction remain owned by DropdownMenu. Omission and explicit `Popover` stay distinct.
- **07:** Host `data-*` attributes go to the icon-only Button through DropdownMenu's trigger API. The trigger name comes from `label`, and DropdownMenu supplies the ID and disclosure attributes. Use MoreMenu for secondary actions; keep primary actions visible outside it.
- **08–12:** `examples/showcase/more_menu.rs` implements the five named templates with shared data items. Bottom Sheet shows a visible Project actions button beside Quarterly plan, with Rename, Duplicate, Share, and Delete project actions. Default and Showcase use Edit, Duplicate, and Delete. With Dividers separates destructive Delete from safe actions; With Sections uses Actions and Danger zone. The examples use local icon artwork where needed and do not perform application operations.

## Verification only

- **01–02** and the existing label/tooltip default in **03:** Button already resolves explicit size, then nearest SizeProvider/ButtonGroup/Toolbar, then md. MoreMenu retains the ghost default, three dots or caller icon, `More options` name and tooltip, and disabled guard.
- **04, 06:** Logical RTL geometry and the 150 ms scroll delay, 10 px pick movement, and explicit popover's 500 ms hold come from DropdownMenu. The shared code has these paths; device behavior and the RTL geometry matrix have not been run for this follow-up.
- `tests/more_menu.rs` adds SSR coverage for trigger and size contracts, host attributes, coexistence of data and compound APIs, disclosure, and presentation forwarding. `tests/more_menu.browser.mjs` extends the original keyboard/focus checks to named data examples and the controlled sheet's selection and focus return. The original checkpoint verified naming, disabled behavior, keyboard selection, and focus return in Chrome; it does not verify this follow-up.
- Local checks: targeted `rustfmt --check`, `node --check tests/more_menu.browser.mjs`, and `git diff --check`. Rust compilation, SSR execution, browser checks, CSS bundling, and visual comparison were not run in this worktree.

## Blocked outside assigned paths

- **05 — Adaptive breakpoint:** `src/dropdown_menu/dropdown_menu.js` currently uses `(max-width: 639px) and (pointer: coarse)`. The shared policy needs a coarse **primary** pointer and either width below the active theme's md breakpoint (768 px by default) or height below 500 px. It must be fixed in the shared controller, not overridden in MoreMenu.
- **04, 05, 08 — Shared surface fidelity:** The shared native popover positioning in `assets/styles/components/dropdown-menu.css` is not upstream Layer's positioning fallback. The explicit sheet uses the local modal sheet surface, not Astryx's MenuBottomSheet chrome/motion; that remains a shared DropdownMenu surface difference in `src/dropdown_menu/component.rs`, `src/dropdown_menu/dropdown_menu.js`, and `assets/styles/components/dropdown-menu.css`.
