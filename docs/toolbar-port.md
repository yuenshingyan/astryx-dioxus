# Toolbar checkpoint

Toolbar composes Section and SizeProvider around a named action row. It supports two or three lanes, divider edges, gap overrides, and horizontal or vertical orientation. A private list-focus controller provides one roving tab stop for ordinary controls, reverses horizontal arrows in RTL, and leaves editing keys to inputs and nested widgets.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Toolbar/Toolbar.tsx` (`c6b70196c044a774fa59361fa339bda89e15f806`) and the Toolbar spec (`172882a94e095eec54a839114315a87077cb1084`). The showcase covers three lanes, a native filter input, and vertical navigation. Tab rail and edge compensation, shared keyboard hints, caret-edge handoff, remaining catalog arrangements, published visual parity, and manual assistive technology verification remain open.

At the original checkpoint, all five standard Rust checks passed. Chrome verified the accessible toolbar name, roving tab stop, RTL arrow reversal, vertical navigation, and showcase navigation. The checklist remains open.

## FR4 follow-up: Home and End

The existing controller already moves Home and End to the first and last enabled controls. `tests/toolbar.browser.mjs` now disables each endpoint in turn and checks that the corresponding key moves focus past it and makes the destination the only enabled tab stop. This is regression coverage, not a change to focus behavior. The new browser assertions were syntax-checked but not run in this follow-up. The focused Rust test could not run because the build ran out of disk space.

The port still leaves editing keys with text inputs rather than handing off at caret edges. Focus on an owned control, including pointer-driven focus, can move the port’s tab stop; the pinned spec records that a pointer click does not move the stop upstream. Neither difference is changed or covered by this follow-up. Any follow-up that changes shared focus policy or ownership needs separate approval.

## Tab rail and catalog arrangements

A direct TabList in a Toolbar lane can use the surrounding Section's bottom
rail. Toolbar extends the strip's scrollport through the block padding without
adding height to the lane. A separate TabList divider takes precedence; without
a Section bottom divider, or when the three lanes wrap, the tab keeps its own
indicator position. In a stacked vertical toolbar only the last lane can reach
the rail. TabList still owns selection, keyboard navigation, and overflow.

`examples/toolbar_patterns.rs` adds Tab Navigation, Card Header, Sizes, and Bulk
Actions without changing the existing showcase. Bulk Actions uses caller-owned
selection and Table's children mode; it does not port the upstream Table
selection plugin. The tabbed arrangement uses the existing navigation-mode
TabList. The implementation and template blobs were checked as Git blobs
against `/tmp/astryx-next/tree.json` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Focused Toolbar SSR tests and the WASM type check for `toolbar_patterns`
passed, as did formatting and the CSS bundle check. A mocked-DOM check covered
wrap, unwrap, divider changes, tab removal, and observer teardown. Browser
geometry, interactions, and full-suite verification were not run.

## Three Slot and Table Filter

The focused `toolbar_patterns` example adds a separate Three Slot card with
Back, a centered Title, and Discard/Save notifications. Table Filter combines
job/customer search with Status, Priority, and Customer clauses, folds trailing
clauses into a `+N` popover, announces the result count, and includes a reset,
empty state, and column picker. The earlier arrangements are unchanged.

Both template implementations and their metadata, plus the Toolbar implementation,
API documentation, and spec, were matched by Git blob ID against the pinned tree.
The filter demo uses native Selector options for clause text and reset instead
of the upstream custom value renderer and per-clause clear button. Its flex slot
constrains the existing OverflowList rather than adding parent observation. The
table uses children mode with browser-sized columns rather than upstream data
mode and explicit column widths. These adaptations are not dependency ports.

The focused native example compiled and both existing Toolbar SSR tests passed.
Live resize/fold, native selector keyboard behavior, focus through both popovers,
notifications, published visual comparison, and manual assistive-technology
verification remain open. Shared edge compensation, keyboard hints, caret-edge
handoff, and upstream pointer tab-stop behavior also remain open. No checklist
items were closed.

## Default surface, size cascade, and filter folding

Compared Toolbar and Section's API, Toolbar's spec and implementation, and the
six named template sources and metadata against the pinned Git blob IDs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Toolbar now defaults to transparent
without changing Section's own default. Native Selector consumes the existing
size context, alongside Button, TextInput, and TabList. It keeps its native
selection keys in a toolbar. The Table Filter example budgets the OverflowList's
width independently of the visible clauses so they can both fold and unfold;
the result readout keeps its own width and stays outside the overflow list.

The gap scale, divider edges, orientation, Section-owned chrome and three-lane
layout were already present. The pinned implementation stacks two slots in
vertical mode but keeps three lanes side by side while space allows. Bulk
Actions, Card Header, Sizes, Three Slot, and Tab Navigation already had focused
examples and did not need new implementations.

Still open: runtime verification of the default and alternate surfaces, size
inheritance for all four controls and all three sizes, gap and divider options,
arrow and RTL lane layout, and keyboard navigation, including the native
selector's own keys. The six arrangements still need browser and published
visual comparison, including live Table Filter fold/unfold with changing clause
widths, count announcements, and keyboard focus through both popovers. The native
filter keeps the unset option rather than the pinned custom trigger renderer and
per-clause clear button; the demo keeps children-mode Table and self-measuring
OverflowList rather than porting their upstream dependencies. Shared edge
compensation, keyboard hints, caret-edge handoff, pointer tab-stop parity, and
manual assistive-technology verification remain open.

Checked changed Rust files with rustfmt, the regenerated CSS bundle with
`bundle_styles.py --check`, and the list-focus script's syntax in an async
wrapper. Cargo and browser checks were not run in this follow-up.

## agent-05 checklist review

Re-read the pinned Toolbar and Section sources and the six catalog templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e` after inspecting the saved Toolbar
branches. No Toolbar component behavior needed to be duplicated. The focused
`toolbar_patterns` example now displays all six catalog names, and the main
showcase's Three Slot example uses a heading in its center lane.

### Verification only

- **01–02:** SSR regressions cover all three inherited sizes across Button,
  TextInput, TabList, and native Selector, the default size overriding an outer
  provider, all eleven spacing tokens, and Section's three surfaces and four
  divider edges. Browser checks for rendered heights and chrome are still open.
- **03–04:** Browser coverage adds ArrowUp and wide-to-narrow lane geometry to
  the existing accessible-name, roving focus, RTL, and Home/End checks. The
  pinned implementation stacks two lanes in vertical orientation, but not three.
- **05–11:** Setting `TOOLBAR_PATTERNS_URL` to a separately served
  `toolbar_patterns` example extends `tests/toolbar.browser.mjs` to check all
  six names, inherited button sizes, archive, card actions, tab selection, Save,
  and the current Table Filter's native keyboard ownership, result count,
  Clear all, end-folding/re-expansion, and column picker. The visual comparison,
  manual assistive-technology pass, and full interactive keyboard sequences in
  the filter popovers are still open.

Only focused formatting, JavaScript syntax, and diff whitespace checks were run
for this review. No Rust build, browser session, or CSS bundle regeneration was
run. The checklist stays open.

## Toolbar-closure-01 verification follow-up

Reviewed `AGENTS.md`, queue recovery notes, and the saved agent-05 result in
`f8e2af30` (Toolbar commit `39208023`); its production and test changes are
already present. Re-fetched pinned `packages/core/src/Toolbar/Toolbar.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e` and verified Git blob
`c6b70196c044a774fa59361fa339bda89e15f806`, and read its API documentation.
No production behavior was changed for requirements 01–04.

- Existing `tests/toolbar.rs` covers default/explicit inherited sizes, every
  gap token, Section surfaces/dividers, and semantic attributes. Added
  `start_only_toolbar_omits_center_and_end_lanes` and
  `center_only_toolbar_keeps_three_lanes_even_with_vertical_navigation` for
  optional slots and three ordered lanes even with empty side content.
- Extended `tests/toolbar.browser.mjs` to assert that opposite-axis arrows do
  not move focus, and compare lane bounding boxes after narrow-to-wide
  re-expansion in RTL (one line, centered heading, reversed logical sides).
  Existing checks cover accessible name, both navigation axes, RTL arrow
  reversal, wide centering, and narrow wrapping.
- Executable coordinator suites: `cargo test --locked --test toolbar` and
  `node tests/toolbar.browser.mjs` against the showcase (`SHOWCASE_URL`). The
  optional unrelated pattern checks still require `TOOLBAR_PATTERNS_URL`.
  Cargo, Chrome, and background services were not run or started here.
- Local checks: direct rustfmt check of `tests/toolbar.rs`, Node syntax check
  of `tests/toolbar.browser.mjs`, JSON parsing, and diff whitespace check.
- **BLOCKED — pinned appearance:** reproducible pinned upstream captures with
  viewport/theme/font/state metadata and an executable comparison of the
  corresponding Rust output against those images are missing. SSR attributes
  and DOM geometry are not image comparisons; this follow-up makes no visual
  parity, manual device, or spoken-output claim. Runtime suites await the
  coordinator; parent closure stays with the coordinator.

## Toolbar-closure-05 verification follow-up

Reviewed the saved `f8e2af30` agent-05 record (applied `39208023`), recovery
notes, current Toolbar/recipe implementations, and pinned Toolbar source plus
Bulk Actions, Card Header, and Sizes implementations and metadata at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The requested production patterns
and toolbar-level sizing already exist; no production files were changed.

- `toolbar_size_is_scoped_to_its_children_not_siblings` adds SSR assertions
  for small buttons in both lanes and unchanged large controls outside the
  toolbar. Existing SSR cases cover all four control families and section tabs.
- `tests/toolbar_closure.browser.mjs` requires `TOOLBAR_PATTERNS_URL` (no silent
  skip), asserts contextual catalog headings, small muted bulk controls,
  deselection/remount, card heading/icon names and both notices, and equal
  child heights within each size with increasing heights between sizes.
  These are DOM/behavior checks, not visual comparisons.
- Coordinator commands: `cargo test --locked --test toolbar`;
  `TOOLBAR_PATTERNS_URL=<served toolbar_patterns URL> node tests/toolbar_closure.browser.mjs`;
  `SHOWCASE_URL=<served showcase URL> TOOLBAR_PATTERNS_URL=<served toolbar_patterns URL> node tests/toolbar.browser.mjs`.
  The last existing suite also exercises the current filter and tabbed patterns.
- Cargo, Chrome, services, and manual device/spoken-output checks were not run.
  Only direct rustfmt, Node syntax, JSON parsing, and diff whitespace checks
  were run locally for this follow-up. Runtime assertions await coordinator.
- **BLOCKED — pinned appearance:** need reproducible reference captures of
  Bulk Actions, Card Header, and Sizes from the pinned upstream, including
  viewport, theme, fonts and state metadata, and an executable test comparing
  corresponding Rust-rendered images against those references. No such
  captures/comparison are present; this change does not claim visual parity.
  Existing children-mode bulk Table and native filter adaptations remain;
  Card Header notices retain generic wording instead of upstream's user-specific
  wording. Parent closure remains with the coordinator.

### Coordinator-route repair

The integration log at checkpoint `90db5a80` reports all eight Toolbar SSR tests
and the existing showcase browser suite passing, then fails before closure
assertions because the runner supplies only `SHOWCASE_URL`. The runner's mapping
is outside this assignment's file scope. The showcase now mounts the existing
`ToolbarPatterns` component from the standalone example under `#toolbar-patterns`;
no recipes or component behavior are duplicated. The closure suite accepts
`SHOWCASE_URL` as well as the explicit standalone URL, scopes its recipe/table
queries on the showcase route, and keeps every existing assertion mandatory.

Declared commands now include `SHOWCASE_URL=<served showcase URL> node
tests/toolbar_closure.browser.mjs` without additional preview configuration.
Direct rustfmt, Node syntax, JSON parsing, and diff whitespace checks passed for
this repair. Cargo and Chrome were not run, and no services were started;
coordinator runtime verification is still required. Pinned image comparison
remains blocked by the reference captures and comparison prerequisite above.

### Blocked by file scope

- **09:** The existing native field-as-chip displays the field name or full
  clause, but does not match the upstream custom trigger and per-clause clear
  button. Adopting the existing `SelectorWithOptions` with `render_value` and
  `has_clear` requires editing `examples/toolbar_patterns/table_filter.rs`,
  which is outside this assignment. The existing native example was left intact.
