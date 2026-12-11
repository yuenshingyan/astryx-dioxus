# useScrollableArea

Source reviewed: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`hooks/useScrollableArea.ts`, its English docs and tests, `scrollGeometry.ts`,
`scrollKeyboardDelegation.ts`, `scrollOwnerRegistry.ts`, and the owning
`ScrollableArea` component and docs. The migration checklist remains open.

## Implemented

- `:01`–`:06`: The public `use_scrollable_area` requires logical axis and keyboard
  owner. Overscroll defaults to allow and Sticky containment to when-scrollable.
  It reuses the existing family measurement controller and reports inline/block
  state only when effective (>1px on a requested axis with scroll-capable computed
  overflow). Fitting and unrequested axes are at both edges. The named viewport
  takes a Tab stop only while effective and retains current focus when it starts
  fitting. Its role defaults to `group`; CSS may customize the native focus ring
  without suppressing it. Content-owned access leaves keyboard attributes to the
  caller, which must provide access to the full range.
- `:07`–`:08`: Automatic ownership shares the existing native Tab delegation
  code. It reads the current content at forward entry and falls back to the
  viewport for input, composite, and nested-scroll ownership. Reverse Tab from
  the delegated action skips the viewport; pointer and programmatic focus do not
  delegate. Geometry observers do not track focusability.
- `:09`–`:10`: Pass each getter resolved Dioxus attributes (classes/styles in
  place of StyleX) and any `onmounted` ref, then spread each result once. Use a
  real content box inside the viewport. The controller observes both and owns
  live overflow and chaining, stripping conflicting inline values through the
  browser CSSOM without parsing or discarding unrelated declarations. It registers
  per-axis state in a private DOM-realm owner registry and unregisters on removal
  or disposal. SSR renders inactive state with no hook-owned Tab stop. The
  internal ScrollableArea and Table call sites keep their existing interfaces.
- `examples/showcase/use_scrollable_area.rs` contains Activity history (named
  viewport), Recent reports (automatic with a changing first control), and
  Document log (content owns keyboard reachability).

## Verification only

- `tests/use_scrollable_area.rs` checks defaults, SSR state and owned semantics,
  caller attributes, and the three example arrangements.
- `node tests/use_scrollable_area.browser.mjs` exercises the actual controller
  against native DOM and CDP keyboard events: forward/reverse and changing
  eligibility, unsafe fallback, focus ownership/retention, fitting clip versus
  Sticky containment, the 1px threshold, computed overflow, logical edges,
  chaining CSS, inline style preservation, stable state, and owner cleanup.
  Set `USE_SCROLLABLE_AREA_SHOWCASE_URL` to additionally test the mounted Dioxus
  examples' merged refs, reactive state, and keyboard entry.
- Rust and browser tests are pending coordinator runs, including the existing
  ScrollableArea, Table, and AppShell regressions for the shared controller/keyboard
  helper. Cross-engine and OS keyboard behavior, screen reader announcements,
  forced-colors/focus-ring visibility, sticky positioning during scroll, actual
  native wheel/touch chaining, and rendered comparison remain manual checks.

## Closure assignment `useScrollableArea-closure-01`

Reviewed the pinned upstream `packages/core/src/hooks/useScrollableArea.ts`,
`scrollGeometry.ts`, and
`docs/specs/components/ScrollableArea/modules/useScrollableArea.spec.md` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Required axis/keyboard owner, named
owner labels and roles, policy defaults, logical mapping, and effective state
already exist; no production changes were needed for requirements `:01`–`:04`.
The Rust options type has no `Default` implementation and its constructor requires
both axis and owner; the named enum variants require a `String` label. Blank names
use the existing documented safe content-owned fallback.

Recovery review: `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes the Stack Toast
verification target, not this hook. The current standalone hook contribution
(`61762eca`) is already present. `docs/queue-recovery.md` lists no additional saved
useScrollableArea patch to recover.

Focused coverage added:

- `use_scrollable_area_closure::explicit_axis_and_keyboard_owner_preserve_policy_defaults`
  checks all axes and owners, Allow/WhenScrollable defaults, and explicit
  Contain/Always selection.
- `use_scrollable_area_closure::all_axes_and_named_owner_roles_render_inactive_semantics`
  checks all three axes, content/fixed/automatic owners, default Group and explicit
  Group/Region, trimmed labels, no SSR Tab stop, and all inactive logical edges.
- `use_scrollable_area.browser` now compares full inline/block state across 30
  axis × writing-mode × direction combinations, including both sideways modes.
  Signed native offsets at 0, 1, 2, range−2, range−1 and range assert the shared
  edge tolerance; unrequested axes must remain inactive. Computed containment is
  compared per physical axis. Added assertions also check default Allow while
  effective and full inactive state under computed `hidden` overflow. Existing
  checks distinguish 1px fitting from 2px scrollable geometry and default fitting
  `clip` from explicit Always containment.

Local checks: standalone rustfmt, Node syntax check and `git diff --check` only.
Cargo and browser execution are intentionally deferred to the coordinator. Suites:
`cargo test --locked --test use_scrollable_area --test use_scrollable_area_closure`
and `node tests/use_scrollable_area.browser.mjs`. No device, spoken-output, or
visual-parity verification is claimed. The pinned module specification explicitly
owns no visual representation; these four requirements concern API/behavior, not
pinned appearance. Parent closure and the separate showcase registration remain
with the coordinator.

## Blocked integration

- Registering the named examples in the shared showcase requires
  `examples/showcase.rs`, which is outside this assignment. The SSR test includes
  the module directly; the optional live example probe needs the showcase entry.
