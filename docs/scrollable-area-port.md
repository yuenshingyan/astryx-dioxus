# ScrollableArea checkpoint

`src/scrollable_area/` renders one named native viewport and one observed normal-flow content box. Logical axis selection follows the viewport's writing mode. The viewport enters the tab order only while a requested axis overflows; when focused content starts fitting, it retains focus until blur. Fitting areas clip by default without establishing a sticky scroll boundary. The content publishes its own logical insets, while full bleed consumes inherited insets at the viewport.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `ScrollableArea.tsx` (Git blob `93e7cf40c0af87ebce68364f38fa4b6f974df5ae`), `useScrollableArea.ts` (`2cfcb802aecb1935e6515e63b7ed8248adabd5cf`), and the six catalog templates. The showcase adapts all six arrangements with simplified file content and native CSS sticky headers. The browser hook is internal to this port; standalone hook consumers and the upstream scroll-owner registry are not implemented.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified overflow and edge flags, RTL and vertical writing-mode mapping, sticky containment CSS, overscroll policy CSS, and focus retention on overflow loss. LayoutContent, StackItem, and showcase navigation regression suites passed. Actual gesture chaining, sticky positioning during scroll, other browsers, published screenshots, and manual assistive technology remain unverified. The migration checklist stays open.

## Scroll-state styling follow-up

Following FR4 in the pinned `ScrollableArea.spec.md`, only the viewport opts into `container-type: scroll-state`, behind the same `@supports` condition as `ScrollableArea.tsx`. This lets supporting browsers use descendant scroll-state queries without making them a dependency of native scrolling. Hook-owned edge state, overflow rules, keyboard focus, and existing full-bleed behavior are unchanged.

`cargo test --locked --test scrollable_area` checks the guard in the public CSS bundle and retains the SSR viewport test. The browser probe now also checks the computed container type on the viewport and content box; it was not run for this follow-up.

```sh
SHOWCASE_URL=http://127.0.0.1:8142 node tests/scrollable_area.browser.mjs
```

## Inline Rail full-bleed composition

The pinned `ScrollableAreaInlineRail.tsx` template (blob `5836cea981ba7ed117e6a49661842251e3868030`) places the named inline region in a padded Card, rather than using a standalone fixed-width scroller. The showcase now follows that arrangement: the viewport consumes the Card's inherited inset, while its content publishes independent spacing steps (`4` inline, `0.5` block start, `4` block end). It uses the seven source file cards; the “View all” link targets the existing Workspace files demo instead of the upstream placeholder fragment.

The SSR regression checks the rendered example's region, bleed opt-in, content insets, and cards. The browser probe adds checks for the viewport reaching the Card's inside border, the first card aligning with the heading within the Card's border adjustment, and actual inline overflow. That probe was not run for this change; raster and assistive-technology parity are not verified, and the checklist remains open.

## Named sticky, overscroll, and board arrangements

The showcase keeps the original simplified probes and adds four separate catalog
arrangements. The pinned component, hook, specs, and catalog template sources
were matched by Git blob hash against the tree for `476a3153417dbf75c565f7df05b0784e94ddd59e`.

| Template | Added arrangement |
| --- | --- |
| `ScrollableAreaStickyGroupHeaders` | A scrolling panel title above three section-local sticky labels and twelve file cards in two-column grids. |
| `ScrollableAreaStickyPassthrough` | Two fitting inner viewports: Shared with you passes sticky positioning to the outer panel; Templates opts into its own boundary. Archived follows in the outer viewport. |
| `ScrollableAreaOverscrollChaining` | Two framed 150px inner viewports in one 300px panel, with file grids and instructions contrasting default chaining with containment. |
| `ScrollableAreaTwoAxisBoard` | One viewport for the heading and four 180px columns, with sixteen file cards in the scrolling content. |

The focused SSR suite checks the named viewports, content placement, and cards.
The checklist remains open: SSR cannot show sticky pinning and release during
scroll, actual wheel/touch chaining, or overflow and heading travel on both axes
in the new arrangements. Integrated web build, browser/keyboard and assistive
technology checks, and published visual comparison have not been done for these
arrangements. Standalone hook consumers and the upstream scroll-owner registry
remain outside this follow-up.

## Effective naming and file panel

Compared the component, scroll hook and geometry helper, and all six templates
at the pinned revision. The file-panel showcase now places its heading and
three file grids inside the same 300px viewport. The other five named
arrangements already use the corresponding upstream structures.

The pinned hook always emits the name for viewport-owned keyboard entry. This
port instead applies the required label only while a requested axis can scroll,
as required by the Dioxus checklist. The viewport keeps its configured role;
if it loses overflow while focused, it stays focused without remaining a Tab
stop. Scroll state and containment now require both scroll-capable computed
overflow and a range greater than the upstream 1px tolerance. Table still owns
its own viewport name.

The CSS bundle check, Rust formatting, JavaScript syntax, and whitespace checks
passed. Cargo and browser checks were not run. The checklist remains open for
live geometry, keyboard/assistive-technology behavior, native gesture chaining,
sticky positioning, and visual comparison of the six templates.

## Closure assignment ScrollableArea-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding tests. The assigned options already
exist; no production code, CSS, generated bundle, or showcase was changed.
Re-fetched the pinned component, hook and specification from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Git blob hashes match the component
and hook cited above; the specification blob is
`bb4fe4499e8d2e76f9063ae9427095ee18b9e0f5`. Defaults, active-axis overscroll,
fitting sticky ownership, and viewport-only inherited-inset consumption agree
with these sources.

Added `tests/scrollable_area_closure.rs` for public defaults and identical
content/published padding under both bleed settings. Added
`tests/scrollable_area_closure.browser.mjs` for eighteen logical axis / writing
mode / direction cases and native wheel chaining at nested viewport ends.
Extended the existing browser suite to compare computed content padding with
and without bleed while asserting the viewport width changes. Existing sticky
geometry and overscroll precedence assertions remain executable in
`tests/scrollable_area.browser.mjs`.

Validation: JavaScript syntax checks, standalone rustfmt check on the new Rust
test, JSON parsing and `git diff --check`. Cargo, Chrome, and the full shared
checks were not run, per assignment; the coordinator must execute the declared
Rust/browser suites. These assertions do not establish raster parity, manual
device behavior, touch chaining, or spoken output.

**BLOCKED (pinned appearance only):** need reproducible upstream reference
captures at the pin with matching viewport/theme/font/scroll state and an
executable raster comparison against the port. No such reference captures are
available in the allowed files. DOM/geometry assertions are not visual evidence;
parent closure remains with the coordinator. Requirement-level assertions and
suite names are in `docs/closure-evidence/ScrollableArea-closure-01.json`.

## Closure assignment ScrollableArea-closure-05

Reviewed `AGENTS.md`, the recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending tests. The
component and existing SSR suite are unchanged from that saved tree. Retrieved
component, specification and hook at the pinned revision; their Git blob hashes
match the references above. Requirements `:05`–`:08` already have production
implementations, so this assignment changes tests and evidence only.

`tests/scrollable_area_closure.rs` now asserts every one of the 77 public
padding-prop/spacing pairs, their four published edges, and explicit-zero
edge-over-axis-over-uniform precedence. Existing `tests/scrollable_area.rs`
already asserts viewport-only arbitrary sizing, child placement, default zero
insets and behavior-owned semantics.

`tests/scrollable_area_closure.browser.mjs` adds computed padding versus
published-inset and numeric-token comparisons, normal-block/minimum-size and
intrinsic-inline geometry, percentage-height non-basis, and direct flex/grid
wrapper boundaries. It also tests unrequested-only overflow versus requested
block overflow for naming, Tab eligibility and active-axis containment. The
existing browser suite supplies real Tab/arrow scrolling, focused overflow-loss
continuity and containment remapping; the closure suite retains wheel chaining.
Scrollbar suppression assertions check native presentation remains enabled,
not platform raster appearance or manual scrollbar dragging.

Validation performed: standalone rustfmt, Node syntax checks, JSON parsing and
`git diff --check`. Cargo and Chrome were deliberately not run; the coordinator
must execute `scrollable_area` and `scrollable_area_closure` Rust suites and
`scrollable_area.browser` and `scrollable_area_closure.browser` browser suites.
No production code, showcase, CSS or generated stylesheet changed.

**BLOCKED (pinned appearance):** reproducible upstream captures at the pin with
matching viewport/theme/fonts/platform/pointer/scroll state and an executable
raster comparison against the port are missing. Geometry/DOM assertions do not
establish visual parity. No manual device or spoken-output verification claimed;
parent closure remains with the coordinator. Requirement evidence is recorded in
`docs/closure-evidence/ScrollableArea-closure-05.json`.

### Integration repair: computed inset units

The coordinator's integration run passed both focused Rust suites and the
existing browser suite, then found the closure browser comparison was comparing
computed `0px` padding with a published `0rem` custom-property token. The closure
probe now resolves each published inset through an absolutely positioned,
hidden child's computed width before comparing pixel lengths. The numeric
spacing assertions remain unchanged; the resolver is removed in `finally`.
No production changes were needed. Node syntax, JSON parsing and whitespace
checks passed locally; Cargo and Chrome were not run. The coordinator must rerun
the declared suites. The pinned-appearance reference blocker above is unchanged.

## Agent-09 checklist review

Compared the current worktree and saved ScrollableArea branches against the
pinned component, hook, contract and six catalog sources. All six named
arrangements (`:09`–`:14`) and the component structure, options and live
measurement (`:01`–`:08`) were already present. The existing internal hook also
supports caller-owned boxes; the public standalone hook entry is out of scope.

**Implementation:** The viewport now owns overscroll precedence (`:02`, `:06`).
Previously a caller's viewport style could defeat `contain` or add containment
on an inactive axis. Both axes default to `auto`; only an axis reported as
requested and effective can opt into `contain`. The changing-content showcase
probe now exercises this policy during overflow loss and writing-mode changes.

**Verification only:** Added SSR assertions for default semantics and published
insets, logical padding precedence, and viewport sizing. Extended the Chromium
probe with native Tab and arrow-key scrolling, overscroll precedence and axis
changes, section-label pinning and release, fitting sticky passthrough versus
containment, and heading travel on both axes in the named board. These new
assertions were not run here. Native wheel/touch chaining, platform scrollbar
operability, assistive technology, cross-engine behavior, and rendered
comparison of all six named arrangements still need verification.

**Blocked items:** No implementation blockers or required out-of-scope file
changes identified. The coordinator owns browser/Rust runs and regeneration of
`assets/astryx.css`; the migration checklist remains open.

## Closure assignment ScrollableArea-closure-09

Reviewed `AGENTS.md`, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending tests. Retrieved
and read the pinned component, hook, specification and four assigned templates
at `476a3153417dbf75c565f7df05b0784e94ddd59e`; verified downloaded files against
the Git tree blob hashes. The four template blobs are `5836cea981ba7ed117e6a49661842251e3868030`
(Inline Rail), `522855fb0930459fce07648cdccb2dcf5e6fbf77` (Overscroll),
`52156cfb5c927a6d1a412efbd51cc1a578b6be1c` (Showcase), and
`e82a4bb00f5ad6860227c4b8e2135d8d851f52d6` (Sticky Section Labels).
All four arrangements already exist; production code, CSS and showcase are unchanged.

Added `file_panel_showcase_keeps_heading_and_three_file_grids_inside_fixed_viewport`
to `tests/scrollable_area.rs`: asserts 300px region, one content box, three
grids/twelve cards, heading placement, section labels and four content insets.
Extended `tests/scrollable_area_closure.browser.mjs` to compare actual panel
height and heading travel with the native scroll offset while viewport position
stays fixed. Native wheel cases now also target the named catalog allow/contain
arrangement, asserting ancestor movement versus unchanged ancestor offset with
room to scroll. The named contained viewport is tested at its start with an
upward gesture, where its ancestor has room; the simpler containment fixture
still tests the end with a downward gesture.

Existing `tests/scrollable_area.browser.mjs` already compares rail edge/heading
alignment and exercises Tab/ArrowRight scrolling, and asserts sticky section
label pinning then release inside its viewport. Those assertions were retained,
not replaced with implementation checks.

Validation run: standalone rustfmt check on `tests/scrollable_area.rs`, Node
syntax checks on both browser suites, evidence JSON parsing and `git diff --check`.
Cargo, Chrome, full shared checks and manual/device/assistive-technology checks
were not run, per assignment. The coordinator must execute Rust suites
`scrollable_area` / `scrollable_area_closure` and browser suites
`scrollable_area.browser` / `scrollable_area_closure.browser`. Evidence is in
`docs/closure-evidence/ScrollableArea-closure-09.json`; parent closure remains
with the coordinator.

**BLOCKED (pinned appearance):** need reproducible upstream reference captures
at the pin with matched viewport/theme/fonts/platform/scroll states and an
executable raster comparison against rendered port output for the four assigned
arrangements. No such reference captures are available in the allowed fixtures.
Geometry/DOM assertions do not establish visual parity; no visual parity or
manual spoken-output claim is made.

## Closure assignment ScrollableArea-closure-13

Read the project instructions, recovery notes and saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Retrieved and read the pinned
component, hook, specification and both assigned templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying their Git blob hashes.
Sticky Passthrough is `24ce1f6f64cf3e4dbf8ae90dfe8fe2ea68e3ae92`;
Two-Axis Board is `396437b5233b9db3bf273cb863c103fa46f98e89`.
The arrangements and sticky/scroll behavior already exist, including browser
pinning-versus-leaving and heading-travel assertions in the saved result.
No production code, CSS, generated stylesheet or showcase changed.

Added `two_axis_board_keeps_four_fixed_columns_and_heading_in_one_content_box`
to the existing Rust suite: asserts four 180px columns, sixteen cards, both axes,
300px viewport, heading placement and no nested viewport. Extended the closure
browser suite to establish that both sticky sections actually fit and remain
non-tabbable, while only Always retains hidden/auto rather than clip/clip.
The board probe compares each heading coordinate delta with its native scroll
offset independently, checks the other offset stays unchanged, and verifies a
stationary viewport, oversized content and no nested column scrollers.
Existing sticky pinning/leaving assertions remain in the main browser suite.

Validation: Node syntax checks, standalone rustfmt, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, background services and full shared checks
were not run, per assignment. Coordinator must execute Rust suites
`scrollable_area` / `scrollable_area_closure` and browser suites of the same
names. Evidence is in `docs/closure-evidence/ScrollableArea-closure-13.json`.
Parent closure remains with the coordinator.

**BLOCKED (pinned appearance):** reproducible upstream captures at the pin with
matching viewport/theme/fonts/platform/scroll states and an executable raster
comparison against the rendered port are missing. DOM/geometry checks do not
prove visual parity. No manual device checks or spoken output claimed.

### Closure-09 integration repair: suite identifiers

Corrected this assignment's evidence `browser` entries to `scrollable_area` and
`scrollable_area_closure`. The contribution verifier appends `.browser.mjs`, so
including `.browser` in the identifier incorrectly selected nonexistent files.
Validated the staged evidence with
`python3 scripts/verify_queue_contribution.py --require-closure-evidence --list`
and `git diff --check`. No production or test assertions changed; Cargo and
Chrome remain coordinator-owned. The pinned-appearance blocker above remains.
