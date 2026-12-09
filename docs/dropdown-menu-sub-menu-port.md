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

## Closure assignment `DropdownMenuSubMenu-closure-01`

Requirements 01–04 already exist in production; this assignment changes tests only.
Re-read the pinned source and spec (Git blob hashes `e303c2585051b5d1adda0e521203b3f48aa72efd`
and `70d76c0c03e26042f4b43633026e6e38950e3623`, respectively), the earlier port notes,
and `docs/queue-recovery.md`. Reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
its diff only changes Stack Toast verification tooling, so there is no submenu patch to recover.

- `dropdown_menu_sub_menu` now additionally asserts explicit flyout/drill-in serialization,
  custom width and timing props, independent disabled/loading combinations, and exactly
  one remaining caret versus two spinner rotors.
- `dropdown_menu_sub_menu_closure` adds browser assertions at 149/150ms and 199/200ms
  with a scoped virtual hover clock, plus 899/900ms and 1199/1200ms overrides. It asserts
  synchronous Enter/Space/ArrowRight opening despite a 60-second hover delay, real
  emulated touch activation within two seconds, loading spinner/caret replacement,
  the short-content intrinsic 160px minimum, and disabled click/open-key/hover/touch rejection.
- The existing `dropdown_menu_sub_menu` browser suite remains required: it checks forced
  flyout and drill-in, adaptive coarse-pointer sampling across root reopen, custom 240px
  minimum growing for long content, and viewport capping at 220px.

Local checks passed: `node --check tests/dropdown_menu_sub_menu_closure.browser.mjs`,
`rustfmt --check --edition 2024 tests/dropdown_menu_sub_menu.rs`, JSON parsing, and
`git diff --check`. Cargo and browser execution are deferred to the coordinator as requested. These are
behavioral/geometry assertions, not pinned appearance comparisons; no raster parity,
manual device checks, or spoken output is claimed. No checklist or parent closure is changed.

### Integration repair

The coordinator's checkpoint `ef5903982226bd8aa80400d6e45ff3b6706bd288` passed all
four focused Rust tests, but the existing browser suite timed out expecting checkbox
selection to close the nested drill-in stack. `DropdownMenuCheckboxItem` defaults
`has_close_on_select` to false. The browser test now waits for focus at each pushed
view, asserts the checkbox becomes checked while the root and drilled view stay open,
and explicitly unwinds each level with Escape before proceeding. Production code and
the fixture's default checkbox behavior are unchanged.

Repair checks: Node syntax checks for both declared browser suites, evidence JSON
parsing, and `git diff --check`. Cargo and browser execution remain deferred to the
coordinator; no Chrome, background service, or manual device testing was run.

## Closure assignment `DropdownMenuSubMenu-closure-05`

Requirements 05–08 have existing production behavior; this follow-up leaves production,
showcases, CSS, checklist, and parent closure unchanged. Reviewed `AGENTS.md`, both
submenu port notes, recovery notes, and saved commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the saved diff only repairs Stack Toast tooling, not submenu code). Re-read the pinned
upstream source/spec; their cached files hash to `e303c2585051b5d1adda0e521203b3f48aa72efd`
and `70d76c0c03e26042f4b43633026e6e38950e3623` in the tree at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- New Rust suite `dropdown_menu_sub_menu_closure` asserts required row content,
  optional icon/description, compound nesting with checkbox/radio state, nested data
  `items` conversion, and header-only/footer-only named modal surfaces.
- Extended executable browser suite `dropdown_menu_sub_menu` asserts RTL inline-end
  placement and edge auto-flip with swapped arrows, same-root-surface drill-in and
  both Back labels, exposed dialog role/name, and that focus leaving without pointer
  leave does not close the regioned flyout. Existing assertions cover keyboard focus,
  Back/Left/Escape restoration, checkbox selection, Tab/Shift+Tab wrapping, ContextMenu
  slot suppression (Rust), and deferred pointer/focus exit.
- Evidence is recorded in `docs/closure-evidence/DropdownMenuSubMenu-closure-05.json`.
  These are behavioral, semantic, and geometry tests, not reference raster comparisons.
  No pinned appearance, manual device check, or spoken output is claimed.

Local checks: Node syntax, standalone rustfmt check, evidence JSON parsing, and
`git diff --check`. Cargo, browser execution, and shared checks were intentionally
not run; the coordinator must run the declared suites. The existing ownership
blocker below remains: full upstream region-host parity needs approval to change
root surface ownership. No unapproved adaptation was attempted.

### Closure-05 integration failure: awaiting AX diagnostics

Checkpoint `717209fef19215039324e4f9c8c12bc515a71382` passed all seven
focused Rust tests but failed the browser assertion `modal dialog is exposed with
the trigger name`. This is an actual failed accessibility assertion, not evidence
of passing requirement 08. The previous DOM assertions and focused-row wait passed;
they do not establish AX exposure. The remaining browser assertions and closure
browser suite were not reached by that run.

The assertion is retained without relaxing its role, ignored-state, or exact-name
checks. Its failure now reports every exposed dialog's AX name (including name
sources) and backend DOM node ID, so the coordinator can distinguish missing role
exposure from incorrect naming. No production repair is claimed without that
result. Local verification is limited to Node syntax, JSON parsing and diff checks;
Cargo and Chrome were not run, as instructed.

### Closure-05 naming repair (checkpoint `0675d971`)

The expanded diagnostic exposes a dialog, but its computed name is `›`: the
`aria-labelledby` reference reaches the trigger after modal engagement makes it
inert. This is a naming failure, not the previously suspected absent dialog role.
The controller now captures the trigger label before hiding/inerting peers and
uses that name directly on the dialog and its menu during modality. Closing
restores both original naming attributes, alongside the existing inert cleanup.
No nodes move and no root surface ownership changes.

The browser suite retains the exact exposed AX role/name assertion (`Choose label`),
asserts the active dialog and inner menu names, and asserts both original
`aria-labelledby` references and trigger interactivity are restored on Escape.
This repairs production naming rather than relaxing the failed AX comparison.
The coordinator must execute it; this repair is not yet browser-verified.

Local checks: `node --check` for the controller and both declared browser suites,
evidence JSON parsing, and `git diff --check`. No Cargo, Chrome, background service,
manual device test, or spoken-output check was run. The pinned source/spec caches
were re-read and their Git blob hashes verified. The separate full upstream sibling
surface ownership parity blocker remains; changing that ownership needs approval.

## Closure assignment `DropdownMenuSubMenu-closure-09`

Requirement 09 already has production behavior; no library code or CSS changed.
Read `AGENTS.md`, both submenu port notes, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast tooling changes).
Re-read the pinned upstream source and spec, verifying their cached Git blob hashes
against the tree at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`e303c2585051b5d1adda0e521203b3f48aa72efd` and
`70d76c0c03e26042f4b43633026e6e38950e3623`.

- Rust test `row_host_inputs_preserve_owned_popup_wiring_and_separate_menu_test_id`
  asserts row class/style/data/ARIA forwarding, protected role/tabindex/popup and
  disabled/loading state against caller attribute collisions, separate row/menu
  test IDs, and matching controls/label references.
- Extended `dropdown_menu_sub_menu` browser assertions verify mounted row identity,
  caller class/style/ARIA, all three LTR opening keys being spent before caller
  handlers, delivery of an unrelated F6 key, disabled click/key rejection, and
  enabled opening even with caller preventDefault/stopPropagation. Existing hover
  focus and menu test-ID assertions remain.
- Exact callback histories assert no child notification on root-only open, one
  report per hover/key/click transition, a close on root flyout dismissal, and
  drill-in pop/root-reset notifications. The showcase only adds observable host
  inputs, adversarial caller handlers and drill-in callback output.
- Evidence: `docs/closure-evidence/DropdownMenuSubMenu-closure-09.json` declares
  existing executable Rust/browser suite `dropdown_menu_sub_menu`.

Local checks passed: standalone rustfmt checks for both modified Rust files,
Node syntax check, JSON parsing and `git diff --check`. Cargo, Chrome, shared
checks and runtime suite execution are intentionally deferred to the coordinator.
No reference-raster comparison, pinned appearance parity, manual device check or
spoken output is claimed; requirement 09 is behavioral/API verification. Parent
closure/checklist and unrelated ownership blockers remain unchanged.

### Closure-09 integration compile repair

Checkpoint `8c8b6ffff6b0697000c4e59ab5908c702cb3d26a` reported E0282 in
`examples/showcase/dropdown_menu_sub_menu.rs`: the event builder in the caller
attribute vector could not infer the closure parameter before `prevent_default`.
The adversarial caller fixtures now explicitly use `MouseEvent` and `KeyboardEvent`.
No library behavior or assertions changed. Standalone rustfmt, Node syntax, evidence
JSON parsing and diff checks passed; Cargo and browser execution remain deferred to
the coordinator as requested.

### Closure-09 native root dismissal repair

Checkpoint `d4a73d33a5c97d3e85ffa268d03219b3b7c6c16e` passed all five focused
Rust tests but timed out on the exact flyout callback history after the test called
the root's native `hidePopover()`. The root controller's normal `hide()` calls
`closeLevels()`, but native dismissal bypassed that helper. The submenu controller
now also clears its open path on a closed root `toggle`, guarded by the current
root visibility so a stale close event cannot clear a reopened menu. Normal
controller closes already empty the path, so they do not produce duplicate reports.
This stays within submenu state/reporting; root callback/focus ownership is unchanged.

The existing browser regression retains its exact `+/-` histories for native root
closure of both a flyout and a drill-in. It now also requires the closed root,
collapsed trigger and cleared child open marker (plus cleared drill-in marker).
The previous timeout is not claimed resolved at runtime until coordinator execution.

Local checks: controller and browser Node syntax, evidence JSON parsing, cached
pinned upstream source/spec Git blob hashes, and `git diff --check`. No Cargo,
Chrome, background service, shared suite, visual comparison or manual testing was run.

## Blocked / out of scope

- **08:** The dialog is still a DOM descendant of the *parent* menu. Moving regioned panels to an upstream-style sibling host needs approval for changing surface ownership. Diagonal hover uses a close delay rather than the upstream safe triangle.
- **05:** ContextMenu supports compound child rows but has no data-mode `items` API; adding it would require changes to `src/context_menu/component.rs`, outside this assignment. DropdownMenu's nested data path is unchanged.
- The named family example already lives in `examples/showcase/dropdown_sub_menu.rs`, outside this assignment. Its previously omitted decorative icons were not changed or duplicated.
