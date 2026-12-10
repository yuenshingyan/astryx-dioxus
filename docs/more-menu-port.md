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

## MoreMenu-closure-01 follow-up

- Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
  the MoreMenu implementation and existing Rust/browser tests match the current
  baseline. `docs/queue-recovery.md` contains no MoreMenu recovery patch; the
  historical `82581998` queue record reports termination (exit 143), not verified
  work. No saved implementation was repeated.
- Re-read pinned `packages/core/src/MoreMenu/MoreMenu.tsx` and
  `MoreMenu.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
  The existing Rust wrapper already forwards the assigned options; production
  code is unchanged. The optional compound API is an existing compatibility
  extension, not a claim that upstream's required `items` prop is optional.
- `tests/more_menu_closure.rs` adds
  `every_explicit_size_overrides_provider_group_and_toolbar` (all three explicit
  sizes in all three contexts) and
  `all_logical_placement_alignment_pairs_render_in_both_directions` (24 pairs).
  Existing `tests/more_menu.rs` verifies default/variant/inherited-size,
  disabled/custom-icon, tooltip/name, and data-row semantics.
- `examples/showcase/more_menu.rs` adds a centered 24-case direction/placement/
  alignment fixture plus a custom-icon nested action with an observable output.
  `tests/more_menu_closure.browser.mjs` checks the default tooltip, custom icon,
  section/divider, keyboard submenu selection, callback output and focus return.
  It compares actual menu/trigger rectangles for primary-axis placement and
  cross-axis start/center/end alignment in LTR and RTL. These are behavioral
  geometry assertions, **not visual parity evidence**.
- Executed only targeted `rustfmt --edition 2024` and `rustfmt --check`,
  `node --check` for both MoreMenu browser suites, and `git diff --check`.
  Cargo, Chrome, shared suites and manual device/screen-reader checks were not
  run. Declared suites for coordinator execution: Rust `more_menu`,
  `more_menu_closure`; browser `more_menu`, `more_menu_closure`.
- **BLOCKED — pinned appearance:** no reproducible pinned MoreMenu reference
  captures and corresponding executable image comparison are available for this
  matrix. Prerequisite: capture the pinned upstream renderer and the Rust
  showcase at matching theme/font/viewport/direction/state, and provide the
  reference assets plus an actual raster comparison test. DOM/geometry checks
  do not establish appearance parity. Shared surface/fallback differences below
  remain outside this assignment's allowed paths; no visual closure is claimed.

## Integration repair (MoreMenu-closure-01)

- Reviewed integration checkpoint `0f2559591a1a0cefab6c7dff20d243cba8e8ad7e`
  failure log without merging it. The coordinator passed both Rust suites and
  `more_menu` browser; `more_menu_closure` failed at `rtl above start` with
  right edges `703.78125 != 616`.
- The matrix previously changed only a wrapper's direction. The shared fixed
  popover uses `position-area` logical axes relative to the viewport containing
  block. The browser suite now sets and asserts document direction for each
  half of the matrix, restores it before nested keyboard checks, and retains
  all 24 separation/alignment assertions and their original tolerance.
- This covers whole-document RTL only. **BLOCKED — mixed-direction embedding:**
  pinned upstream docs explicitly require placement to follow the menu's own
  inherited direction. Local RTL inside an LTR document fails that contract in
  shared DropdownMenu CSS. Prerequisite: coordinator-authorized repair in
  `assets/styles/components/dropdown-menu.css` (outside this assignment), with
  local-direction geometry regression coverage. No production workaround or
  visual parity claim is made here.
- Repair checks: `node --check tests/more_menu_closure.browser.mjs`, evidence
  JSON parsing, and `git diff --check`. No Cargo, Chrome, background service,
  or manual device/spoken-output checks were run; coordinator rerun required.

## Blocked outside assigned paths

- **05 — Adaptive breakpoint:** `src/dropdown_menu/dropdown_menu.js` currently uses `(max-width: 639px) and (pointer: coarse)`. The shared policy needs a coarse **primary** pointer and either width below the active theme's md breakpoint (768 px by default) or height below 500 px. It must be fixed in the shared controller, not overridden in MoreMenu.
- **04, 05, 08 — Shared surface fidelity:** The shared native popover positioning in `assets/styles/components/dropdown-menu.css` is not upstream Layer's positioning fallback. The explicit sheet uses the local modal sheet surface, not Astryx's MenuBottomSheet chrome/motion; that remains a shared DropdownMenu surface difference in `src/dropdown_menu/component.rs`, `src/dropdown_menu/dropdown_menu.js`, and `assets/styles/components/dropdown-menu.css`.
