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

## MoreMenu-closure-05 follow-up (agent-06)

- Read `AGENTS.md`, these port notes, `docs/queue-recovery.md`, and the saved
  tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. The saved wrapper,
  original Rust tests, and Bottom Sheet example already implement the forwarding
  contracts; subsequent closure-01 work adds the logical geometry matrix.
  Recovery notes contain no additional MoreMenu patch. No production code was
  changed or repeated.
- Re-read pinned `MoreMenu.tsx`, `MoreMenu.doc.mjs`, and the
  `MoreMenuBottomSheet.tsx` template at revision
  `476a3153417dbf75c565f7df05b0784e94ddd59e`.
- **05:** Existing `forwards_logical_placement_alignment_and_presentation_policy`
  checks omission versus popover/adaptive. New
  `presentation_and_controlled_state_remain_independent` covers all four
  presentation policies crossed with absent/false/true controlled state (12
  cases), asserting presentation metadata, controlled-state presence/value,
  and trigger disclosure. The adaptive breakpoint defect below remains blocked.
- **06:** `tests/more_menu.browser.mjs` now checks refused controlled open and
  close requests, callback output, unchanged visibility/disclosure on refusal,
  and parent-prop-driven opening/closing. The new caller-owned visibility
  showcase keeps a working Save action outside the secondary menu. Existing
  browser assertions cover internal keyboard opening/selection/closing and
  accepted controlled sheet requests. Shared `onDown`/`onMove` inspection confirms
  omission uses a 150 ms scroll delay and 10 px post-open pick movement while
  explicit popover uses a 500 ms hold. These timing paths were **not executed**;
  this assignment does not claim touch-device verification.
- **07:** Existing
  `custom_icon_disabled_state_and_host_data_preserve_owned_disclosure` asserts
  host data reaches the trigger once while attempted caller ID/name/disclosure
  overrides do not render. The browser suite additionally asserts Save is
  operable outside the menu and absent from its secondary actions.
- **08:** The browser suite now asserts the exact Bottom Sheet heading, a
  nonzero visible trigger before opening, four named project actions in order,
  in addition to the existing dialog/modal, bottom-edge geometry, callback and
  focus-return assertions. This is observable behavior, not appearance parity.
- Checks run: targeted `rustfmt --edition 2024` and `rustfmt --check`,
  `node --check` on both browser suites, evidence JSON parsing, and
  `git diff --check`. Cargo, Chrome, background services, shared suites,
  device checks and spoken-output checks were not run. Coordinator executable
  suites: Rust `more_menu`, `more_menu_closure`; browser `more_menu`,
  `more_menu_closure`.
- **BLOCKED — 05 shared adaptive policy:** authorization to modify
  `src/dropdown_menu/dropdown_menu.js` and its shared theme breakpoint source
  is required; the wrapper must not fork shared policy. The implementation
  currently matches coarse primary pointer AND width <=639px, missing default
  md=768px, active-theme md, and height <500px. Coordinator should run boundary
  coverage for coarse/fine pointer, widths 767/768 and heights 499/500 after
  shared repair.
- **BLOCKED — 08 pinned appearance:** no reproducible reference captures or
  executable raster comparator are available. Required prerequisite: pinned
  upstream and Rust captures with identical theme, fonts, viewport and sheet
  state, approved reference asset/comparator paths (outside this allowlist),
  and an actual output comparison. No DOM assertion or geometry assertion here
  establishes pinned visual parity. Shared sheet chrome/motion differences below
  remain outside this assignment.

## Integration repair (MoreMenu-closure-05)

- Reviewed checkpoint `dc56c802b6d1ba3e872e93088e9a43649c32aadf` failure
  without merging it. `presentation_and_controlled_state_remain_independent`
  expected `bottom-sheet`, but shared DropdownMenu intentionally renders the
  internal `data-menu-presentation="sheet"` token for `BottomSheet`.
- Corrected only that expected token. All 12 policy/state combinations,
  controlled metadata and disclosure assertions remain intact; no production
  behavior changed. Re-read the pinned upstream wrapper and saved result.
- Checks: targeted `rustfmt --check`, static comparison of all four expected
  tokens against the shared controller mapping, evidence JSON parsing and
  `git diff --check`. Cargo and Chrome were not run, as requested; the
  coordinator must rerun declared suites. Adaptive policy and pinned visual
  comparison blockers above remain unresolved.

## MoreMenu-closure-09 follow-up (agent-06)

- Reviewed `AGENTS.md`, recovery notes and saved result at
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing. Recovery notes
  contain no additional MoreMenu patch; the saved wrapper matches the current
  wrapper. All four assigned recipes already exist; production/example code
  is unchanged.
- Read pinned `MoreMenu.tsx`, `MoreMenu.doc.mjs`, and Default, Showcase,
  With Dividers and With Sections templates at
  `476a3153417dbf75c565f7df05b0784e94ddd59e`. Default and Showcase have
  Edit/Duplicate/Delete text rows; Dividers separates Delete; Sections places
  Edit/Duplicate under Actions and Delete under Danger zone. The local divider
  recipe additionally marks Delete destructive (upstream does not set that
  variant). Local icon paths are not upstream Heroicons artwork. These
  differences are not treated as visual parity.
- Extended executable browser suite `more_menu` with a four-recipe loop:
  asserts exact headings and ghost/secondary variants, opens each with Enter,
  asserts expanded state and ordered actions, checks text-only flat
  Default/Showcase rows and exact section-title-to-row associations, navigates
  Edit → Duplicate → Delete across separators/headings, then asserts Escape
  closes, resets disclosure and returns focus. Existing assertions retain
  precise divider ordering, destructive Delete, and observable Showcase
  Duplicate callback output. This is behavior coverage only.
- Checks run: `node --check tests/more_menu.browser.mjs`, evidence JSON parsing,
  and `git diff --check`. Cargo, Chrome, background services and shared suites
  were not run, per assignment. No manual device or spoken-output checks claimed.
  Coordinator suites: Rust `more_menu`; browser `more_menu`.
- **BLOCKED — 09–12 pinned appearance:** no reproducible reference captures for
  these four pinned upstream recipes and corresponding executable raster
  comparison are available. Required prerequisite: pinned-renderer reference
  images plus matching Rust output at identical theme, fonts, viewport, scale
  and open/closed state, with a runnable image comparator and agreed tolerances.
  DOM and keyboard assertions do not prove visual parity. Parent closure remains
  with the coordinator.

## Blocked outside assigned paths

- **05 — Adaptive breakpoint:** `src/dropdown_menu/dropdown_menu.js` currently uses `(max-width: 639px) and (pointer: coarse)`. The shared policy needs a coarse **primary** pointer and either width below the active theme's md breakpoint (768 px by default) or height below 500 px. It must be fixed in the shared controller, not overridden in MoreMenu.
- **04, 05, 08 — Shared surface fidelity:** The shared native popover positioning in `assets/styles/components/dropdown-menu.css` is not upstream Layer's positioning fallback. The explicit sheet uses the local modal sheet surface, not Astryx's MenuBottomSheet chrome/motion; that remains a shared DropdownMenu surface difference in `src/dropdown_menu/component.rs`, `src/dropdown_menu/dropdown_menu.js`, and `assets/styles/components/dropdown-menu.css`.
