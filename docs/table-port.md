# Table children-mode checkpoint

`src/table/component.rs` composes caller-supplied native sections in a styled table. Like the pinned Table, it renders its own scroll viewport and observed content box using the shared scroll hook. The hook still manages horizontal overflow and gives the viewport a tab stop only when content overflows. Table styles apply to its own rows and cells, leaving standalone components unstyled. The API exposes density, divider, alignment, and overflow choices, plus striping and hover.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Table/Table.tsx` (`233b1621e1921bfbc17cc6442ac3500deadbe749`), `Table/BaseTable.tsx` (`61f66413f4dce56577a70751c3cb3e38180f332e`), `Table/table.stylex.ts`, and the Table spec (`7bb1254d54cf2f2ace355871635fe60228d38e30`). The showcase adapts TableShowcase and TableGridDividersTable to explicit rows and cells; it does not reproduce data-mode column sizing.

For FR1, the viewport emits `aria-labelledby` when supplied, otherwise the explicit `aria-label`, otherwise `Table`. The native table keeps both caller-provided naming attributes so the browser can apply native accessible-name precedence; it never receives the generic fallback. A native caption remains in place. Both the existing `label`/`labelled_by` props and forwarded ARIA attributes are supported.

The naming follow-up verifies the emitted attributes and native nesting with `cargo test --locked --test table`. It does not recheck the browser accessibility tree or scroll behavior. At the earlier children-mode checkpoint, all five standard Rust checks passed, and Chrome verified compact grid padding and dividers, scrolling, conditional viewport focusability, and table and viewport names in the accessibility tree. The six earlier table component suites and showcase navigation also passed.

For positional data mode, pass `columns: Vec<TableColumn>` with `data` or `shared_data` to generate a single header row, even when the body is empty. Match the column order to each row's `cells`. An explicit data header overrides generation; without either input, data mode renders no header. See the [TableHeader checkpoint](table-header-port.md).

## Table-closure-09 audit (partial; BLOCKED)

Reviewed `AGENTS.md`, all eight Table family port notes, `docs/queue-recovery.md`,
column-virtualization recovery notes, and the pinned `BaseTable.tsx`, `Table.tsx`
and Table specification at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The requested saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
changes only Stack Toast verification, not Table. No production code was changed.

- **Table:09:** Not implemented. `TableData::into_sections` constructs every cell;
  Table has no virtualization opt-in. Unconditional full rendering is not proof
  of admission fallback. Recovery notes identify `307902af` / `09c413e0`, but that
  representation requires mandatory column widths and string headers, incompatible
  with current rich `Element` headers and existing struct literals. Prerequisite:
  coordinator-approved compatible column geometry/capability API and recovery of
  the separately owned row/column virtualization integration. Shared hook files,
  `src/lib.rs` exports and affected external callers are outside this allowlist;
  their changes require coordinator authorization. Pins alone do not prove windowing.
- **Table:10:** Existing `table` browser assertions cover inline scrolling,
  conditional tab order and AX names. New `table_closure` browser assertions check
  native section/row/cell ownership, actual ArrowRight scrolling, removing the
  sequential stop after overflow disappears, and retention of existing focus.
  Bounded row windowing and its vertical keyboard path remain blocked by the
  missing capability/runtime integration above.
- **Table:11:** New Rust assertion
  `generated_table_preserves_rich_components_inside_native_cells` checks Avatar,
  Link, Badge and StatusDot inside one generated native cell and a scoped header.
  New browser assertions require SVG glyphs for unsorted/ascending/descending
  controls and different ascending/descending glyph markup. Existing
  `use_table_sortable_state` checks multi-sort priority descriptions, sort state
  and row order; `use_table_selection` checks header/body checkbox names,
  keyboard selection and indeterminate state. Its detail example is caller-owned,
  not proof of the pinned expansion plugin. A general expansion/detail plugin and
  default compact empty-state replacement/disable API are absent and remain open.
- **Table:12:** Not implemented. No `row_index_start` / `row_count` props or global
  ordinal construction exist. The new Rust test checks only the valid ordinary
  native default (no inferred count or indices); it does not verify offset/count
  behavior. An integrated implementation and focused offset/unknown-total/header
  tests are still required independently of visible numbering.

Declared executable suites: Rust `table`, `table_closure`; browser `table`,
`table_closure`, `use_table_sortable_state`, `use_table_selection`. These are
behavioral tests, not pinned reference-image comparisons. No visual parity,
manual device testing or spoken output is claimed. Cargo and Chrome were not run;
`node --check tests/table_closure.browser.mjs`, standalone
`rustfmt --edition 2024 --check tests/table_closure.rs`, evidence JSON validation,
and `git diff --check` passed (the first rustfmt check found formatting, corrected
before rechecking).
The coordinator must execute the suites and retains parent closure. Evidence is
recorded in `docs/closure-evidence/Table-closure-09.json`.

### Integration test repair

The coordinator's integration run failed before the rich-cell assertions because
`Link`'s default event handlers were constructed outside a Dioxus runtime.
`generated_table_preserves_rich_components_inside_native_cells` now constructs
its entire fixture in `VirtualDom::new`, rebuilds it, and renders that DOM with
`dioxus_ssr::render`. All native markup, rich-content, and ARIA assertions are
unchanged. This is a test-harness repair only; production code is unchanged.
Cargo and Chrome remain unrun here; coordinator execution is still required.

## Table-closure-13 audit (partial; BLOCKED)

Read the Table family port notes, resize/column-virtualization port and recovery
notes, `AGENTS.md`, and `docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only Stack Toast
verification, with no Table work to recover. Read the upstream Table entry,
component and consumer documentation and all three assigned template TSX/metadata
pairs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No production code or showcase was changed.

- **Table:13:** The pinned consumer guidance permits data, `pixel()`,
  `proportional()` and function-free columns in RSC; any `renderCell`/function prop
  requires a `"use client"` wrapper. This Rust library has no React RSC boundary,
  keyed record column inference, or equivalent serialization contract. Widths
  currently belong to the resize plugin, not `TableColumn`. New Rust assertion
  `static_width_configuration_renders_without_a_caller_callback` constructs
  the resize config outside a Dioxus scope, renders generated keyed headers with
  120/120/80 px declarations, no separators, and all three native data cells.
  This establishes only the existing pure configuration/SSR subset, not RSC
  interoperability. Prerequisite: coordinator-approved Rust/Dioxus interpretation
  of the RSC/function-prop requirement (or a React integration target and its
  boundary tests); do not infer serializability from `Element` or `Callback`.
- **Table:14:** Existing Team members rows and hover opt-in reproduce the text,
  but not the source layout: upstream has a 600 px Card and weights 1:2:1 plus an
  80 px Age column. Current `TableColumn` has no width field and the example uses
  children mode without those declarations. Prerequisite: coordinator-approved
  compatible Table-owned width/geometry API reconciled with resize and recovered
  virtualization, plus reproducible pinned reference captures and a raster
  comparison of the full example (including hover). Using an interactive resize
  plugin solely to simulate base column sizing is not evidence of that API.
- **Table:15:** Existing `use_table_column_resize` browser assertions check empty
  output during pointer preview, exact changed-key patches after release, retained
  widths, and RTL terminal proportional redistribution with no last splitter.
  The new `table_closure` browser comparison shrinks the untouched RTL fixture by
  60 px, requires fixed Name to stay 160 px, Email to shrink 40 px and last Role
  20 px, verifies the table fills the new width, no splitter on Role and no commit
  from layout alone, then restores and checks Role's initial width. This fills
  the responsive-flex coverage gap without changing existing behavior. Both suites
  remain unrun here. Pinned appearance remains BLOCKED pending reproducible
  reference captures and an actual raster comparison of Draggable Columns;
  these geometry/interaction assertions do not establish visual parity.
- **Table:16:** Current Table has no column-virtualization capability/runtime or
  Wide Table fixture. Sticky columns alone cannot establish horizontal windowing
  or caller retention of all 121 columns and 40 readings. Prerequisite: reconcile
  saved `307902af` / `09c413e0` with current rich `Element` headers and existing
  selection/resize/filtering APIs using an approved compatible geometry API;
  coordinate separately owned runtime/hook/export changes outside this allowlist.
  Then add the pinned Sensor/120-month fixture and assertions for off-window
  omission, pinned Sensor retention, changing horizontal windows, unchanged caller
  data/definitions, and a reproducible reference-image comparison. Historical
  uninstalled tests are not declared as executable evidence.

Declared executable suites: Rust `table_closure`, `table`,
`use_table_column_resize`; browser `table_closure`, `table`,
`use_table_column_resize`. The coordinator must run these against the combined
showcase. Local checks passed: `node --check tests/table_closure.browser.mjs`,
standalone `rustfmt --edition 2024 --check tests/table_closure.rs`,
`python3 -m json.tool docs/closure-evidence/Table-closure-13.json`, and
`git diff --check`. These are syntax/format/evidence checks only; Cargo, Chrome,
and all runtime suites were deliberately not run. No manual device, spoken-output, RSC boundary, or
pinned visual-parity result is claimed. Parent closure remains with the
coordinator. Evidence: `docs/closure-evidence/Table-closure-13.json`.

## Table-closure-05 audit (partial; BLOCKED)

Reviewed `AGENTS.md`, README setup guidance, all Table-family port notes,
`docs/queue-recovery.md`, and the column-virtualization recovery audit. Saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes Stack Toast
verification only. Inspected recovery `307902af` and correction `09c413e0`;
neither is installed here. Retrieved the pinned `Table.tsx`, `Table.doc.mjs`
and `BaseTable.tsx` from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` and inspected current Table data,
component and plugin ownership. No production code was changed.

- **Table:05:** Existing positional columns provide keys and rich headers, but
  not record inference, column alignment, renderCell, or Table-owned widths.
  New `positional_columns_preserve_declared_order_without_implicit_behaviors`
  asserts two explicit scoped-header contents in definition order, two native
  cells in positional order, rich cell markup, and no checkbox, splitter, sort
  attribute or button without opt-in. Existing
  `static_width_configuration_renders_without_a_caller_callback` asserts the
  resize plugin's 120/120/80 px declarations, three native cells and no
  splitters. Neither proves base Table sizing. Required: an approved compatible
  record/column API covering inference, key/header/width/align/renderCell and
  width floors (omitted 60px; explicit proportional 120px or minWidth), then
  measured equal/weighted/fixed geometry tests. Column data are configuration,
  not appearance variants. Pinned appearance also needs reproducible references
  and executable image comparisons; no such full data-mode comparison exists.
- **Table:06:** New
  `legacy_blank_and_duplicate_row_ids_keep_all_native_rows_in_source_order`
  asserts one native body, five rows/cells, each marker exactly once and source
  order for blank, whitespace, duplicate and index-like IDs. This checks legacy
  rendering only, not keyed DOM retention or virtualization admission. Required:
  approved identity-selector API for property/function keys, finite numeric and
  string identity semantics, and unique/invalid-key admission tests. Current
  `TableDataRow.id` is a mandatory String, not upstream's optional idKey.
- **Table:07:** Individual sorting, selection, filtering, pagination, column
  settings and structural helpers exist under their upstream owners, but
  `TablePlugins` contains only infinite_scroll; other behaviors use separate
  props/caller transformations. The new positional test checks the no-opt-in
  rendering subset only. Required: coordinator-approved compatible named
  transform pipeline and tests of ordered composition and selective opt-in;
  independent helpers do not establish that pipeline.
- **Table:08:** No virtualization capability, row/column planner or admission
  integration exists in current Table. Full rendering is not an invalid-list
  fallback test. Recovery changes `TableColumn.header` from Element to String
  and requires a width field, breaking existing callers. Required: coordinator
  approval of a compatible geometry/capability API, reconciliation of saved
  column work with current headers/selection/filtering/resize, plus separately
  owned row capability and shared scroll-hook integration (outside this
  allowlist). Then test one/both capability admission, invalid lists, positive
  finite sizes, complete flat data and bounded/unbounded parent height.

Executable suites declared: Rust `table_closure` and `table`; browser `table`
(existing native/scroll/name regression coverage only). New Rust assertions are
unexecuted. Local standalone rustfmt, Node syntax, JSON parsing and whitespace
checks passed. Cargo and Chrome were deliberately not run; the coordinator must
run runtime suites on the combined commit and retains parent closure. No manual
device checks, spoken output or pinned visual parity are claimed. Evidence:
`docs/closure-evidence/Table-closure-05.json`.

## Table-closure-17 audit (partial; BLOCKED)

Read `AGENTS.md`, all eight Table family port notes, the infinite-scroll,
row-virtualization and sticky-column port/recovery notes, and
`docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only Stack Toast
verification scripts, not Table. Retrieved and read all four assigned Table
CLI template `.tsx`/`.doc.mjs` pairs from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current Table component,
data construction, toolbar, product and sticky-column examples and existing
focused suites. No production code, showcase or styles changed.

- **Table:17:** Loading already exists. New `table_closure` browser scenario
  disables IntersectionObserver and compares every ordered product row after
  individual commands (4 initially, then 8/12/16/20), with command and sentinel
  absent at completion. Existing `use_table_infinite_scroll` covers automatic
  loading to 20, pending future gating, caller-controlled loading, rejection and
  empty terminal batches. Rust Future/Result adapts the caller Promise; rows and
  loading remain caller-owned. The example has no artificial transport delay.
- **Table:18:** BLOCKED. Table has no row virtualization capability or visible
  range planner and no Fixed Height Rows fixture. Unconditional full rendering
  cannot establish bounded windowing or unbounded fallback. Required first:
  coordinator-supplied shared both-axis viewport geometry subscription, or
  authorization to extend `src/hooks/use_scrollable_area.rs` and `.js` outside
  this allowlist; then compatible Table-owned identity/admission/window planning
  preserving current rich Element cells. Add the pinned 1000-product, 56px-row,
  320px-parent example and compare mounted ranges across vertical scroll and
  bounded/unbounded parents, retaining all caller data/columns. No placeholder
  test against a missing API was added.
- **Table:19:** Pinning already exists. Existing `use_table_sticky_columns`
  browser comparisons cover every row's pin array and measured cumulative
  insets, LTR/RTL physical edges, moving central cells, start/middle/end shadow
  opacities and direction, seam geometry, resize and pin clearing/no overflow.
  Existing SSR tests check native cells before client pinning. No redundant
  assertions or production changes were needed.
- **Table:20:** Existing controlled caller selection, static in-flow placement,
  start actions and end count/clear are covered by `table_selection_toolbar`.
  Extended it to invoke Export and Delete with two selected rows: Export reports
  two without clearing, Delete reports two and clears all checks/toolbar, and
  both leave the three caller-owned body rows intact. Existing keyboard clear,
  LTR/RTL slot order and cross-page count checks remain. The shared-state Rust
  closure test covers real selection-helper/plugin/toolbar integration; the
  local bulk showcase itself still uses explicit report checkbox cells, not the
  exact five-user/weighted-column template. Exact fixture/column parity requires
  a compatible Table-owned width/geometry contract; it is not claimed here.

All four pinned appearance comparisons remain BLOCKED: provide reproducible
reference captures with pinned revision, font/theme, viewport/DPR and relevant
loading/selection/direction/scroll state, then compare matching port captures
with executable raster assertions. DOM/geometry tests do not establish visual
parity. No captures or image comparisons for these full recipes are supplied.
No manual device, spoken-output or parent-closure claim is made.

Declared executable Rust/browser suites and per-requirement evidence are in
`docs/closure-evidence/Table-closure-17.json`. Local checks: Node syntax checks
for both edited browser suites, the three existing deterministic Node bridge
tests in `use_table_infinite_scroll_closure` (all passed), JSON parsing and
`git diff --check`. No Cargo, Chrome, runtime browser suite or background service
was run; the coordinator runs declared suites on the combined commit and keeps
parent closure.

## Table-closure-21 audit (partial; BLOCKED)

Read `AGENTS.md`, README setup guidance, all eight Table-family port notes and
`docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only Stack Toast verifier
scripts; there is no Table work to recover from it. Downloaded and read the four
assigned CLI template `.tsx`/`.doc.mjs` pairs from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current component,
filtering/toolbar implementation, showcases and focused suites. Existing
behavior did not require production changes.

- **Table:21:** `use_table_column_settings` already checks the Columns listbox
  name, disabled essential Name option, hiding columns, appending a restored
  column with all five users' cells in matching order, and essential-column
  retention. Its Rust suite checks controlled requests without mutating caller
  definitions. No duplicate test was added. This is the native MultiSelector
  adaptation, not proof of pinned picker appearance.
- **Table:22:** Extended `table_closure` to compare each existing header's filter
  label, SVG presence, empty visible text and dialog popup semantics; ID must
  have no trigger. Real CDP Enter/Escape events must toggle both `aria-expanded`
  and `:popover-open`. Existing `use_table_filtering_closure` checks draft,
  dismissal, Apply/Reset and filtered rows. The fixture has two members and
  Name/Status/Team/Joined/Score, not the pinned five employees with
  Name/Email/Role/Department. Exact fixture parity requires permission to edit
  `examples/showcase/use_table_filtering.rs` outside this allowlist, or a
  coordinator-supplied equivalent fixture.
- **Table:23:** Existing `table_selection_toolbar` compares unchanged table
  content offset on selection and fixed bar position versus moving table across
  scroll. Added actual capped-height/overflow checks, comparison of sticky bar
  offset with the caller's computed inset, and clearing while scrolled: reserved
  space must preserve the original table content offset and all 15 report rows.
  The fixture is a 16rem/15-report/md-toolbar adaptation without metric cards,
  not the pinned 640px/40-user/sm-toolbar recipe.
- **Table:24:** Extended `table_closure` to compare every heading and numeric
  value against the pinned five metric rows, and logical-end alignment on all
  numeric body cells. Existing `table` checks compact padding, interior grid
  borders, suppressed final borders, scroll/focus and accessible names. The
  fixture does not reproduce the pinned proportional(2) Metric/four 90px
  columns or quarter-header alignment. Exact sizing needs the compatible
  coordinator-approved Table-owned geometry contract (current columns have only
  key/header), or approval of a scoped caller-sized adaptation.

**Pinned appearance remains BLOCKED for all four recipes.** Required:
reproducible pinned references with viewport, DPR, font, theme and relevant
picker/filter/selection/scroll state metadata, matching port captures, and an
executable raster comparison. Existing isolated cell/header/row replays are not
full-recipe comparisons. No DOM or geometry assertion here claims visual parity.
No manual device or spoken-output check was performed.

Declared existing executable Rust suites: `table`, `use_table_column_settings`,
`table_selection_toolbar`. Browser suites: `table`, `table_closure`,
`use_table_column_settings`, `use_table_filtering_closure`,
`table_selection_toolbar`. Local verification: Node syntax checks for both edited
browser suites, evidence JSON parsing and `git diff --check`. Cargo, Chrome,
runtime suites and background services were deliberately not run; the coordinator
runs the suites on the combined commit and retains parent closure. Evidence:
`docs/closure-evidence/Table-closure-21.json`.

### Table-closure-21 integration repair

The coordinator's checkpoint `ab77f164fd8bd287f020e588a01c246d48bff722`
passed the 14 declared Rust tests and the `table` browser suite, then failed
`table_selection_toolbar` at the new sticky-inset comparison. The first repair
accounted for Section margins but omitted the caller's scrollport padding.
The full saved check log reports `afterBar: 32`, `expectedBar: 16`,
`inset: 16`, `margin: 0`, `border: 0`; the earlier negative-margin diagnosis
was incorrect for this fixture. Its caller supplies `padding-block-start:
var(--spacing-4)` in `LocalBulkActions`.
The repaired assertion compares the measured border edge against scrollport
`clientTop + paddingBlockStart + insetBlockStart + marginBlockStart`, with all
measured values in its failure message. The existing stationary-bar,
moving-table, reserved-space and clear-selection assertions remain unchanged.
No production code changed, and no integration checkpoint was merged.
Local Node syntax, JSON parsing and whitespace checks passed; Cargo, Chrome
and runtime suites remain unrun locally and require coordinator execution.
Pinned reference-image prerequisites above remain BLOCKED.

## Table-closure-25 audit (partial; BLOCKED)

Read `AGENTS.md`, README migration guidance, all eight Table family port notes,
`docs/queue-recovery.md`, and the separate Container Reveal audit. Reviewed saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: only Stack Toast verifier
changes, with no Table work to recover. Retrieved and read the assigned four
CLI template `.tsx`/`.doc.mjs` pairs at upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current Table data,
component, filtering, grouped examples/tests and Card's published-inset contract.
No production code, showcase or styles changed.

- **Table:25:** Existing `use_table_grouped_rows` checks exact group labels and
  counts, all six people, one full-span cell, keyboard collapse/focus retention,
  count retention, expansion, and measured full-row width under overflow in the
  custom example. No duplicate test was needed. Its base recipe retains the
  pinned people and 140px Role header, not base proportional column sizing.
- **Table:26:** The In Card recipe is absent. The pinned recipe uses a 520px
  Card, Team Members heading, four users and Name/Role/Email weights 1:1:2.
  Card already publishes logical edge padding; Table does not consume it for
  bleed/edge compensation. No test is presented as proof of this missing
  behavior. Required: Table-owned inset consumption, the matching recipe and
  the compatible weighted-column geometry contract being coordinated for Table.
- **Table:27:** New `table_closure` browser assertions measure every existing
  inline editor below the heading's actual text Range and inside its native
  header cell; they also check editor presence versus the unfiltered ID spacer.
  Existing `use_table_filtering_closure` exercises commits, clear, enum/list
  choices, spacer height and small size. This verifies the existing two-member
  adaptation, not exact pinned five-employee fixture parity. Exact parity needs
  permission to edit `examples/showcase/use_table_filtering.rs` outside this
  allowlist (or a matching mounted fixture) and compatible weighted sizing.
- **Table:28:** New Rust
  `caller_checked_cell_does_not_enable_table_selection_semantics` asserts one
  generated row/cell with a checked, named caller checkbox, no utility selection
  cell and no `aria-selected`, `data-selected` or selection class without the
  plugin. It does not prove row paint or avatar-slot reveal. The leading-mark
  recipe is absent and the shared `useContainerReveal` is not implemented.
  Required first: coordinator integration of that separately owned hook,
  exports and stylesheet registration outside this allowlist; see
  `use-container-reveal-port.md`. Do not move it into Table or invent a Table-only
  reveal substitute. Then add the automation recipe and real mouse/focus,
  any-selection and coarse-pointer tests, including no selected-row highlight.

**All four pinned appearance comparisons remain BLOCKED.** Supply reproducible
full-recipe pinned references with viewport, DPR, font, theme and relevant
collapse/filter/reveal/selection/scroll state metadata, then matching port
captures and executable raster comparisons. Existing isolated row/cell replays
and DOM/geometry checks do not close these recipes. No reference capture or
image comparison was created or claimed here.

Evidence and existing executable suites are declared in
`docs/closure-evidence/Table-closure-25.json`. Local verification: standalone
rustfmt, Node syntax, JSON parsing and whitespace checks only. Cargo, Chrome,
runtime suites and background services were deliberately not run; the coordinator
runs declared suites on the combined commit and retains parent closure. No
manual device testing or spoken output is claimed.

## Table-closure-29 audit (partial; BLOCKED)

Read `AGENTS.md`, README setup/migration guidance, the Table family port notes,
pagination/resize/tree/expansion notes and `docs/queue-recovery.md`. Reviewed
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only
Stack Toast verifier scripts, with no Table work to recover. Downloaded and
read all four assigned CLI template `.tsx`/`.doc.mjs` pairs from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current Table props,
data construction, existing examples and focused tests. Production code,
showcases and styles are unchanged.

- **Table:29:** The existing pagination suites verify the headless layout
  adapter, numbered controls, below/both placement, names, requests and retained
  caller rows. They intentionally do not slice data. The pinned recipe instead
  has 20 named users, five rows per page, and Name/Email/Role weights 1:2:1.
  That recipe and `paginateData` are absent. Exact parity requires the compatible
  pagination/plugin contract approval already recorded in
  `use-table-pagination-port.md`, approved Table-owned column geometry, then a
  matching caller-sliced example with page-by-page assertions. Existing retained
  rows are not evidence of the pinned recipe's slicing.
- **Table:30:** Existing `use_table_column_resize` already checks measured
  flexible/pixel geometry, real pointer preview, release commits with exact
  changed-key patches, accepted widths, constraints and RTL keyboard/cancel.
  New `table_closure` browser assertions compare all keyed headings and all 15
  cell values of the existing five-user resize recipe, plus hover opt-in.
  No behavior change or redundant drag test was needed.
- **Table:31:** New Rust assertion
  `rich_email_links_and_role_badges_keep_their_native_column_positions` renders
  all five pinned users inside a Dioxus runtime. It checks five native rows,
  four cells each, email anchor count/text/mailto destination, role label and
  blue/purple/green Badge tone, and name/age positions. This tests existing
  positional rich composition, not a Table-owned `renderCell` API. The mounted
  named recipe and its weighted Email/80px Age sizing remain absent; add them
  after the compatible Table-owned geometry contract is approved.
- **Table:32:** The pinned metadata and TSX conflict. Metadata promises
  inherited tree columns, depth indentation and chevron/right-click toggling;
  TSX instead renders Ada Lovelace, Alan Turing and Grace Hopper orders with
  full-width arbitrary Line items detail panels and initially expanded
  `ord-1001`. The current tree suites verify inherited cells, depth and native
  chevrons, not right-click, and the detail plugin is not installed. Required:
  coordinator resolution of the governing pinned contract before selecting a
  tree versus detail implementation; then integrate the chosen upstream-owned
  behavior and test its matching recipe. Do not silently substitute tree data
  for order details or claim ordinary row clicks prove context-menu expansion.

**All four pinned appearance comparisons remain BLOCKED.** Provide reproducible
full-recipe pinned reference captures, recording revision, viewport/DPR, font,
theme and relevant page/hover/resize/expansion state; capture matching port
states and run executable raster comparisons. Existing isolated cell/header/row
replays and DOM/geometry assertions are not full-recipe visual parity evidence.
No reference image, manual device test or spoken-output result is claimed.

Evidence and executable suite names are in
`docs/closure-evidence/Table-closure-29.json`. Local checks: standalone rustfmt,
Node syntax, evidence JSON parsing and `git diff --check`. Cargo, Chrome, runtime
suites and services were deliberately not run. The coordinator must execute the
declared suites on the combined commit and retains parent closure.

## Table-closure-33 audit (partial; BLOCKED)

Read `AGENTS.md`, README guidance, Table family and row-index/status/selection/
sorting port notes, and `docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only Stack Toast
verification scripts; there is no Table patch to replay. Downloaded and read all
four assigned CLI template TSX/metadata pairs at upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected Table data/plugin
integration, mounted recipes, and existing focused suites. Production code,
showcase and styles are unchanged.

- **Table:33:** Existing `use_table_row_index` browser assertions compare all
  five track/number pairs, native header scope, actual right-edge number gaps,
  computed monospace family and tabular numerals. Rust
  `prepends_the_default_header_and_follows_table_positions` checks numbering in
  both display orders. Existing `use_table_row_index_closure` compares every
  RGBA pixel and all six cell bounds of the complete index column with an
  independent pinned-source replay in Neutral light/dark (600px LTR table,
  DPR 1 capture, local Figtree and the shared system mono stack). This is a
  reproducible scoped appearance comparison, not a full-recipe raster.
- **Table:34:** Existing `use_table_row_status` browser assertions check semantic
  error/success/warning glyph distinctions and tone resolution, caller-selected
  clock, raw CSS icon paint, custom dot dimensions, accessible names and tooltip
  hover/dismissal. Added `table_closure` assertions comparing all six pinned
  Job/Owner/State rows and all four headings, and the recipe's previously
  unchecked Queued gray marker: exactly 8x8, no SVG, correct label, follows two
  supplied gray paints without changing the semantic error glyph. Existing Rust
  status tests compare named glyph output against shared Icon. Active-theme
  artwork still requires integration of the shared Icon theme registry, and
  released palette requires shared named icon tokens (see row-status notes);
  those owners are outside this allowlist. Injected colors test routing, not
  shipped palette parity.
- **Table:35:** Existing `use_table_selection` browser suite already verifies
  row Space activation, deselect/reselect, select-all mixed/all/none callbacks,
  checkbox names, disabled/omitted rows, selected attributes, and focus/input
  retention. No duplicate test or production change was needed. This mounted
  example has Alice/Bob/disabled Charlie/Summary, not the pinned five-user
  Name/Email/Role recipe. Exact fixture/weighted sizing remains unimplemented;
  it needs the coordinator-approved compatible Table-owned width contract and
  matching named recipe, not a claim that the different fixture is identical.
- **Table:36:** Existing `use_table_sortable_state` browser assertions exercise
  native header Enter and click activation, exact ascending/descending row
  orders, `aria-sort`, multi-sort priorities and retained focus. `table_closure`
  also requires different ascending/descending SVG glyph markup. The mounted
  Orders/locale examples are not the pinned five-employee, initially Name-
  ascending recipe with weighted Email/80px Age. Add that named recipe after
  the compatible Table-owned column geometry/composition contract is approved;
  current columns expose only key/header, not width/sortable declarations.

Full-recipe pinned appearance for all four remains **BLOCKED**: supply
reproducible pinned references recording revision, viewport/DPR, font, theme
and relevant hover/selection/sort states, matching port captures, and executable
raster comparisons. The existing index-column comparison proves only that
column; DOM/geometry assertions do not establish full-recipe visual parity.
No manual device checks, spoken output or parent closure is claimed.

Executable suites are declared in
`docs/closure-evidence/Table-closure-33.json`. Local Node syntax, evidence JSON
parsing and whitespace checks passed. Cargo, Chrome, runtime suites and services
were deliberately not run; the coordinator executes the declared suites on the
combined commit and retains parent closure.

## Table-closure-37 audit (partial; BLOCKED)

Read `AGENTS.md`, README guidance, all eight Table-family port notes, the tree,
column-settings-state and sortable-state notes, and `docs/queue-recovery.md`.
Reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: only Stack
Toast verifier changes, not a Table patch to recover. Retrieved and read all
four assigned CLI template `.tsx`/`.doc.mjs` pairs at upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current Table props,
Table-owned stripe/hover CSS, nested tree and sortable showcases, and focused
suites. Existing behavior was retained; production, showcase and styles did
not change.

- **Table:37:** Existing `table_row` checks alternating colors, expansion-panel
  parity, hover replacement, opt-out and disabled/header exclusions.
  `table_row_closure` compares every RGBA pixel with an independent pinned-source
  row replay in Neutral light/dark, including even/odd hover. This establishes
  scoped row paint, not full recipe parity. The named five-user Striped Rows
  recipe with weighted Email and 80px Age is absent. Its exact sizing requires
  the coordinator-approved compatible Table-owned width contract already recorded
  above, then the matching recipe and full-recipe image comparisons.
- **Table:38:** Added `table_closure` comparisons of all Name/Kind/Size headers
  and every initial/expanded cell of the mounted nested tree, aggregate command
  labels, exact collapsed roots, and disconnection of all four removed descendant
  DOM rows. Existing `use_table_tree_state` additionally checks old draft-node
  disconnection, distinct fresh empty draft on reopening, descendant expansion
  memory and collapse-all clearing. Its Rust suite asserts missing descendant
  cell content rather than CSS hiding. The example already composes both hooks;
  no ownership rewrite was needed. Its manual 90px headings do not establish the
  pinned proportional/fixed column contract or appearance.
- **Table:39:** Existing `use_table_column_settings_state` browser assertions
  already check the named Columns dialog/checkboxes, essential Name protection,
  keyboard Email toggle with exact cell projections, append-on-restore, Reset
  restoring all three pinned members in default column order, and Escape/focus
  return. Rust checks config handoff and default reset behavior. No redundant
  test or production change was needed.
- **Table:40:** Added real CDP pointer press/release for Customer click then
  Shift-click Total, exact seven-order arrays and live sort readout, primary and
  secondary priority descriptions, both ascending attributes, and right-aligned
  totals. Ordinary Total click then must replace Customer and produce the exact
  descending total order/readout. Existing `use_table_sortable_state` continues
  to check keyboard activation and Shift step/removal; Rust checks state priority.

**Full-recipe pinned appearance remains BLOCKED for all four.** Supply
reproducible reference captures of the pinned recipes, recording revision,
viewport/DPR, local font, theme and relevant hover/expansion/picker/sort state;
then matching port captures and executable raster comparisons. The existing
row replay proves only row paint. DOM, data, state and computed-style assertions
here are not full-recipe visual comparisons. No manual device or spoken-output
result is claimed.

Existing executable suites and assertion mappings are declared in
`docs/closure-evidence/Table-closure-37.json`. Local checks: Node syntax for
`table_closure`, evidence JSON parsing and `git diff --check`. Cargo, Chrome,
runtime suites and services were deliberately not run; the coordinator runs the
declared suites on the combined commit and retains parent closure.

### Table-closure-37 integration timeout repair

Checkpoint `de608b135118aa3590f280113a230ff88f12cc1a` passed the declared
Rust suites and `table_row`, but `table_row_closure` exceeded the runner's
75-second limit. The paint suite previously requested 152 individual screenshots.
It now captures seventeen fixed 280x180 tiles in a 1120x900 contact sheet: the
standalone row and all sixteen divider/stripe/hover combinations, in both
Neutral schemes. Idle and both body-row hover states yield twelve screenshots
in total. Each reference tile's CSS is scoped to prevent cross-case leakage;
a solid backing prevents unrelated showcase paint in unused sheet space.
CDP forces and verifies each row's `:hover` for batched paint captures; existing
`table_row` still verifies real pointer hit-testing. Exact RGBA comparison,
local Figtree loading, per-tile fit, hover-reference paint and exception checks
remain. Failures identify the case from the mismatching pixel coordinates.
No timeout increase, retries, production change or integration merge was made.
Node syntax, evidence JSON and whitespace checks passed locally. An inline
Node test of the actual comparator with synthetic decoded pixels also passed:
identical atlas equality, last-row mismatch/case-16 localization, and blank
reference rejection. This does not execute Chromium or validate real captures.
Cargo, Chrome and runtime suites remain deliberately unrun; coordinator execution must verify
the repair's runtime and timing. The full-recipe appearance prerequisites above
remain BLOCKED; this is still only the scoped row replay.

### Table-closure-37 shared behavioral-suite timeout repair

Checkpoint `3a6cfcb699cbda5ff714faea580a55404b279326` passed the declared
Rust suites, then timed out in `table_closure` at 75 seconds. The log does not
identify an individual stalled assertion. Inspection found eight sequential
full-showcase mounts in that suite. The repair registers the same eight
scenarios and runs them in one target with one navigation, eliminating seven
redundant WASM/showcase initializations without removing assertions, increasing
timeouts or adding retries. Each scenario logs its name and elapsed time, and
errors retain their cause with the scenario name.

The manual products scenario's IntersectionObserver override now installs
before the shared navigation, preserving its initial four-row batch even when
earlier interactions scroll. The final sort-glyph scenario explicitly clears
the first scenario's descending Total sort and verifies the no-sort readout
before checking Customer's unsorted/ascending/descending glyphs. Other scenarios
operate on separate fixtures. Production, shared helpers, verifier scripts and
suite declarations are unchanged; no integration checkpoint was merged.

Local checks passed: Node syntax, evidence JSON parsing, whitespace, and an
offline execution of the actual dispatcher with scenario bodies substituted by
a recorder. That check asserts one target, one navigation, eight unique scenario
registrations, and the observer override preceding navigation. It does not run
DOM assertions, prove browser behavior, or establish the repaired runtime.
Cargo, Chrome, runtime browser suites and services remain unrun as instructed;
the coordinator must execute the declared suites within its unchanged budget.
Full-recipe visual references and width-contract prerequisites above remain
BLOCKED. Parent closure remains with the coordinator.

Other appearance combinations were not exhaustively compared. Full data-mode and plugin parity, virtualization, container bleed and edge insets, cut-text tooltips, remaining catalog templates, published visual parity, and manual assistive technology verification remain open. The migration checklist remains open.
