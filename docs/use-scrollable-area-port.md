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

## Closure assignment `useScrollableArea-closure-05`

Reviewed `AGENTS.md`, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification only),
`docs/queue-recovery.md` (no saved hook patch requiring recovery), and the pinned
`packages/core/src/hooks/useScrollableArea.ts`, `useScrollableArea.doc.mjs`,
`scrollKeyboardDelegation.ts`, and module specification at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The current hook already implements
`:05`–`:08`; no production or showcase changes were necessary.

Extended the existing executable `use_scrollable_area.browser` suite:

- `:05`: fixed viewport entry stays on the viewport despite a safe first button;
  assert `group` / `Activity history`, `:focus-visible`, and a solid 3px outline.
  Capture all four exterior outline strips, compare exactly with a reproducible
  same-node explicit `3px solid currentColor` reference, and require each strip
  to differ from an `outline:none` negative control. Fitting removes the sequential stop without blurring existing
  focus; forward Tab skips it, and restored overflow restores the stop.
- `:06`: a separate content-owned fixture preserves caller `tabindex=-1`, role,
  and name. Native Tab enters its link; native End/Home reach reported end/start
  without moving focus; the next Tab exits. This demonstrates the integration
  promise, not hook-supplied keyboard handling. Existing Rust
  `content_owner_preserves_integration_attributes` checks the prop boundary.
- `:07`: extend fallback cases to textarea, select, popup, tab role, editable
  ancestry, and active-descendant composite; retain existing input, toolbar,
  native nested scroller and registered nested-owner cases. Same-node eligibility
  changes are rejected/accepted on fresh entry. Delegated native button PageDown,
  End, PageUp, and Home assert native scrolling and both edges; existing native
  link ArrowDown asserts scrolling too.
- `:08`: visit a later descendant and reverse twice, asserting first action then
  the preceding outside button (not the viewport). Changing eligibility never
  transfers existing focus or continuously removes the automatic viewport stop.
  Existing native pointer and programmatic focus assertions retain the viewport.

The PNG reference/control captures are generated on each suite run from the
same isolated DOM, viewport metrics, and caller CSS, with no live assets. They
verify visible focus paint, not pinned component visual parity: the pinned
module specification explicitly states that this hook owns no visual
representation. No manual device or spoken-output checks are claimed.

Local verification: `node --check tests/use_scrollable_area.browser.mjs` and
`git diff --check` passed. Cargo, Chrome, and all executable Rust/browser suites
were deliberately not run, per assignment; the coordinator must run
`cargo test --locked --test use_scrollable_area --test use_scrollable_area_closure`
and `node tests/use_scrollable_area.browser.mjs` against the combined commit.
Parent closure and shared showcase registration remain coordinator-owned.

### Integration repair

The coordinator's `7168013e48f90d794b14c9b9d27fef6949b51bcc` run passed both
focused Rust suites but failed the exact whole-scrollport PNG comparison.
Decoded actual/reference captures in the saved check log show the native overlay
scrollbar thumb disappearing between captures. The repaired comparison clips
only the four exterior outline strips, excluding unrelated interior scrollbar
animation while retaining exact PNG equality for every edge and separate
negative-control inequality for each edge. No production code, pixel tolerance,
retry, dependency, or scrollbar styling was added. Local Node syntax, evidence
JSON parsing, and diff whitespace checks passed; executable Rust/browser suites
remain coordinator-run (no Cargo or Chrome run locally).

## Closure assignment `useScrollableArea-closure-09`

Reviewed `AGENTS.md`, the pinned `packages/core/src/hooks/useScrollableArea.ts`
and module specification at `476a3153417dbf75c565f7df05b0784e94ddd59e`, the saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only), and
`docs/queue-recovery.md` (no additional saved hook patch). Requirements `:09` and
`:10` already exist in the implementation; production code is unchanged.
Dioxus uses resolved native attributes/classes/styles rather than StyleX props.

Focused verification added to existing executable suites:

- `use_scrollable_area::resolved_getters_preserve_props_handlers_and_compose_each_ref_once`
  spreads each getter once onto a native viewport/content pair. It asserts both
  caller classes, title, data, ARIA description and inline style survive; spoofed
  owner/content markers are replaced; all ten style-namespace overflow/chaining
  conflicts are removed from viewport props; exactly one mounted/click listener
  remains per box. Dispatching events asserts both caller refs run exactly once
  and both caller click handlers survive composition.
- `use_scrollable_area.browser` changes sizing through CSSOM rules only (no
  observed DOM mutations or window resize). Content-only growth must activate
  `hidden/auto` overflow and block containment; viewport-only growth must restore
  `clip/clip` and `auto/auto` chaining. Equal-state content growth must retain the
  registered owner object and publish no extra bridge report. These additions
  distinguish observing each real box from merely observing its style attribute.
  Existing assertions cover missing/display-contents content, fitting versus
  explicit Always Sticky containment, owned accessibility, conflicting inline
  overflow with unrelated custom CSS retained, logical edges, and cleanup.

Local checks: standalone rustfmt, Node syntax, JSON parsing, and whitespace checks.
Cargo and Chrome were not run, per assignment. Coordinator commands:
`cargo test --locked --test use_scrollable_area --test use_scrollable_area_closure`
and `node tests/use_scrollable_area.browser.mjs`. Execution results remain pending.
The pinned module explicitly owns no visual representation; no pinned appearance,
manual device, screen reader, or native gesture verification is claimed for this
behavior-only assignment. Parent closure and shared showcase registration remain
coordinator-owned.

### Closure-09 integration repair

The coordinator's `910ab51b990f704b80bdae452d9e9c75f516bace` check found
`Mutation` missing from the focused test's imports. Added the explicit
`dioxus::core::Mutation` import used by the mounted/click event assertions;
production behavior and assertions are unchanged. Standalone rustfmt and
`git diff --check` passed. Cargo and Chrome were not run; both declared Rust
suites and the browser suite still require coordinator execution.

## Blocked integration

- Registering the named examples in the shared showcase requires
  `examples/showcase.rs`, which is outside this assignment. The SSR test includes
  the module directly; the optional live example probe needs the showcase entry.
