# Layout checkpoint

`src/layout/component.rs` composes five logical slots with the public Layout regions, or with arbitrary caller elements. The outer root owns mount callbacks, native attributes, caller styles, and `data-height`. The inner stack resets inherited Layout-specific sizing and outer insets. Slot presence and divider defaults update without remounting content; a layer boundary clears inherited defaults. Conditional empty nodes and fragments count as absent. A caller component that itself renders nothing is still a supplied slot, as its output is not inspected.

`content_width` keeps a single LayoutContent scrollport at the edge with zero or one side panel when the width can participate in alignment arithmetic. Both panels, arbitrary content, intrinsic widths, percentages, and bare variables use the constrained composition where applicable. A LayoutContent inside a side panel cannot qualify the middle row for open-edge alignment. CSS `"0"` is lowered to `0px` like numeric zero so it can be subtracted from a length. LayoutPanel receives its logical side from Layout rather than from example CSS.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Layout.tsx` (Git blob `73bea724b5de6749e38adf488c8d85bb2b738095`), `Layout.spec.md` (`c4fa592a3c4b22c9e148363eb661eaa1dfbf06bb`), and seven JSX templates with their catalog descriptors. The showcase adapts Lists with native static lists. Panel resize, sliding collapse, and focus handoff still depend on `useResizable` and LayoutPanel integration; the existing ResizeHandle is a standalone keyboard-only separator. The complete upstream overlay CSS reset contract has not been ported or verified across overlay components. The migration checklist stays open.

At the previous checkpoint all five standard Rust checks passed. Chrome verified seven showcase arrangements, logical RTL panel order, conditional removal, edge scrolling and inset alignment. The four Layout region suites, StackItem, and showcase navigation also passed.

This follow-up's five focused SSR tests verify slot composition and native semantics, root metadata, divider context isolation, and width-path selection; they do not measure layout. The native showcase target also compiled. The new browser probes cover the constrained arbitrary-content lane, string and numeric zero, asymmetric inset escape, fill versus auto, adjacent-header flush, and nested padding/width reset. The caller-owned landmark has a separate Chrome AX assertion. These probes await the integrator's browser run; there is no new Chrome DOM/AX or computed geometry/paint evidence, no published raster comparison, and no manual screen-reader speech verification.

AppShell already applies Layout's CSS reset at its root. Overlay-wide inset isolation still needs the layer surface owners to apply and verify the full reset at their DOM roots; `LayerContentBoundary` resets Rust contexts without creating a DOM node. The named AppShell composition and template appearance are not signed off by SSR or arrangement-presence checks.

## Remaining verification

The source comparison against `476a3153417dbf75c565f7df05b0784e94ddd59e` covered `Layout.tsx`, `Layout.doc.mjs`, `docs/specs/components/Layout/Layout.spec.md`, and the seven template implementations and descriptors. The existing Rust component already implements children fallback, explicit content precedence, conditional slot suppression, fill/auto, local outer-inset tokens, and the constrained/open-edge width split; this pass did not change those paths.

The showcase now includes the documented Orders page inside a height-bounded, full-bleed AppShell. AppShell owns the main landmark; the example gives the end panel a complementary role and the name “Order details.” The page Layout deliberately passes no padding. The seven catalog titles, body copy, file-browser stacks and muted Card, and Projects band alignment follow the pin. Static ListItem selection is expressed with caller-owned `aria-current` and the selected paint token until its own selection API is available. Full Bleed retains the pinned muted Section and adds a Table to demonstrate the documented edge-to-edge use case.

### Verification-only handoff (agent-02)

The assigned examples and behavior were present in the saved work and match the pinned source at the implementation level, with the showcase adaptations noted above. No component behavior was rewritten.

- **Layout:02–04:** `tests/layout.rs` now checks explicit empty content, shorthand, omitted/empty surrounding slots, and all eleven spacing tokens. `tests/layout.browser.mjs` probes live header/start/footer removal, edge insets and content-node preservation, fill versus auto, and nested container/default insets.
- **Layout:06–07:** Browser probes cover full-width header/footer dividers, zero/one/two panels in LTR and RTL, percentage and percentage math, intrinsic and bare-variable fallback, and length-valued `calc(var(...))`. SSR also covers an arbitrary numeric width outside the documented recommendations.
- **Layout:09–16:** The browser probes now check Orders landmarks and insets, Basic Card scrolling, Content Only's absent bands, and Full Bleed's table bounds. All seven named templates still need rendered comparison against the pin; do not treat presence or geometry assertions as visual sign-off.

### Layout-closure-02 — behavior verification only

Reviewed the saved Layout result `61939cf239150e7f9168886edfb18a2a022b089f`
from the queue tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md`. Re-read the pinned Layout source and specification;
the local upstream copies hash to the Git blobs recorded above. Existing production
behavior was retained, with no component or CSS changes.

- `layout` Rust suite adds `omitted_and_conditional_regions_have_identical_open_edges`
  for all four surrounding regions, including end. Omission/`Option::None` is the
  Rust adapter for JS null/undefined; a false conditional supplies an empty Element.
  Existing tests cover shorthand, explicit-content precedence, and all eleven tokens.
- `layout` browser suite now resolves all eleven own-outer tokens on composed regions,
  comparing seven outer insets with their pixel values while five internal gaps stay
  at 16px. SSR separately verifies the actual prop-to-token mapping. A new nested
  showcase probe checks the spacing-4 fallback without a padding container; the
  existing nested Section probe checks the enclosing 24px inset instead.
- Existing browser height probes compare constrained fill with growing auto and
  actual overflow; the live slot probe compares edge geometry after region removal.

Cargo, Chrome, and services are reserved for the coordinator and were not run.
These are executable behavior/geometry assertions, not reference captures or visual
parity comparisons. This assignment makes no pinned appearance, manual device, or
spoken-output claim. No implementation prerequisite is missing for :02–:04;
parent closure and runtime verification remain with the coordinator.

### Layout-closure-06 — content-width behavior verification

Reviewed the saved Layout contribution `61939cf239150e7f9168886edfb18a2a022b089f`
in the tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the recovery notes.
Re-fetched the pinned `Layout.tsx` and `Layout.spec.md`; their Git blob hashes
match the source references above. Existing production behavior already implements
:06–:07, so no component or CSS changes were made.

- `layout_closure` adds a twelve-width/four-panel-combination SSR matrix asserting
  width serialization and the aligned versus constrained path, plus arbitrary
  pixel widths to ensure 640/960 remain recommendations rather than an enum.
- The existing executable `layout` browser suite now compares actual child bounds
  for zero/start/end/both panels, full-bleed band bounds, centered band interiors,
  and divider widths across width probes in LTR and RTL. Added percentage-bearing
  calc/max/clamp showcase probes complement the existing min, percentage,
  intrinsic, bare-var, and guaranteed-length calc(var(...)) assertions.
- Ran standalone rustfmt on the new Rust suite, Node syntax validation, JSON
  parsing, and `git diff --check`. Cargo, Chrome, and services were not run,
  per assignment; the coordinator owns runtime verification and parent closure.

These checks measure behavior/geometry, not pinned appearance. No new reference
capture or raster comparison, visual-parity claim, manual device check, or spoken
output is supplied by this assignment.

### Layout-closure-06 — integration assertion repair

The coordinator's run at `b8f3a997cc692aeb0e018cd6451b10846b7e1a4b`
passed all eight `layout` and both `layout_closure` Rust tests, then failed the
new browser child-inset assertion: actual `[256,128]`, expected `[248,128]`.
The test incorrectly treated Layout's 8px outer padding as the panel-adjacent
inner inset. Existing CSS correctly keeps that inner inset at spacing-4 (16px).
Corrected start/end/both child expectations to `[256,128]`, `[128,256]`, and
`[256,256]` respectively, in both LTR and RTL; added explicit computed-padding
comparisons for those inner edges. No production behavior was changed.

Re-read the saved pin and region port notes before repairing. Local repair checks:
Node syntax validation, JSON parsing, and `git diff --check`. No Cargo, Chrome,
or service was started; the repaired browser suite awaits the coordinator run.
These remain geometry assertions, not pinned appearance evidence.

### Layout-closure-09 — named arrangements verification

Reviewed `AGENTS.md`, all four Layout region port notes, `docs/queue-recovery.md`,
and the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing.
That commit itself changes Stack Toast verification tooling; its tree already
contains the Layout arrangements. Re-fetched and read `Layout.tsx`, `Layout.doc.mjs`,
`Layout.spec.md`, and the Basic Card, Content Only and Content Width templates and
catalog descriptors directly at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The Orders example is in `Layout.doc.mjs`; the three catalog descriptors use 4:3
previews. Current production components, CSS and showcase already implement these
arrangements, so none were changed.

Extended existing executable browser suite `layout` (`tests/layout.browser.mjs`):

- **Layout:09:** retains AppShell main/complementary AX assertions and zero shell
  versus 16px page insets. Adds 320px end-panel width, order details/body text,
  header/row adjacency and absence of a nested main landmark.
- **Layout:10:** retains positive body scrolling with stationary bands. Adds exact
  title/actions, both divider flags, 300px Card height and contiguous band/body bounds.
- **Layout:11:** checks Card ancestry, Simple Content, exactly one content region,
  no header/footer/panel, inherited Card insets and the original body text.
- **Layout:12:** measures the actual Centered Form recipe, not only width probes,
  at 600px and 320px in LTR/RTL. Compares full-width band/scrollport edges, centered
  360px inner caps, direct-child readable insets, 1px dividers and Cancel/Submit.
  Temporary width/direction changes are restored after each measurement.

Local checks: Node syntax validation, JSON parsing and `git diff --check`.
Cargo, Chrome and services were not run as instructed; the coordinator must run
the declared suites (`layout` and `layout_closure` Rust, `layout` browser).
No manual device checks or spoken output are claimed. Parent closure remains
with the coordinator.

**BLOCKED — pinned appearance for :09–:12:** no reproducible matched upstream
reference captures for these four recipes, or executable raster comparison against
Rust output, are supplied here. Prerequisite: capture the pinned Orders and three
catalog recipes with recorded frame dimensions (including catalog 4:3 framing),
viewport, theme/mode, loaded font, direction and device scale, then compare the
matched Rust rasters in an executable test. DOM, AX and geometry assertions above
are not visual parity evidence and must not close pinned appearance.

### Layout-closure-09 — integration assertion repair

The coordinator's check at `8cb84575b44f7497d5aaeaeae0d40944a60b0378`
passed eight `layout` and two `layout_closure` Rust tests, then found Content
Only's four insets were 11px rather than the test's assumed 16px. Re-read the
recovery notes, region port notes, and pinned `Layout.tsx`, `Card.tsx`, and
`LayoutContentOnlyLayout.tsx`. The recipe has an unmodified default Card. Layout
inherits a padding container's inset rather than its standalone spacing-4 fallback.
The current Neutral Card uses spacing-3 (12px) less its 1px border. Corrected
`LayoutContentOnlyLayout is a minimal inset Card with no surrounding bands` to
compare content padding and Card padding with four 11px values, and separately
assert all four Card border-plus-padding insets are 12px. This retains an explicit
expected-value assertion rather than merely comparing two potentially wrong boxes.
No production code, stylesheet, or showcase changed.

Local repair checks: Node syntax validation, JSON parsing, and `git diff --check`.
Cargo, Chrome, and services were not run, as instructed. Runtime verification and
parent closure remain with the coordinator. The pinned-appearance blocker above
is unchanged; this repair supplies no raster comparison or manual device/speech
claim.

### Layout-closure-13 — Dual Panel, Full Bleed, Showcase and Sidebar

Reviewed `AGENTS.md`, the four region port notes, `docs/queue-recovery.md`,
the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and its applied
Layout result `61939cf239150e7f9168886edfb18a2a022b089f`. Re-fetched and read
`Layout.tsx`, `Layout.doc.mjs`, `Layout.spec.md`, and all four assigned templates
and descriptors at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Template blobs:

- Dual Panel: `45995b1f9ba8f181e9efd8be6e8c032e44437aa2`
- Full Bleed: `a0a66e32273177312a18df5c7106c4fc3d6705e4`
- Showcase: `892fc01bbe993c7b6a86d457c244ae47d03679a5`
- Sidebar: `bd7825e85e8e99ca9b5215a5b0c1f4d73cd46a74`

All four arrangements already exist. No production code, CSS or showcase was
changed. The selected List rows remain static caller-owned `aria-current` adapters,
not upstream ListItem selection behavior. Full Bleed retains the pinned muted
Section and the existing additional Table; the pin itself has no table or image.

New executable browser suite `layout_closure` checks the actual mounted recipes
in LTR and RTL, restoring direction after every measurement:

- **:13:** File Browser, two divided 120px logical panels, folder rows and Projects
  current cue, Files lane with muted Card, Details text, shared row bounds, and
  header-only slot topology.
- **:14:** zero computed padding, table and Section edges equal to the scrollport
  edges, Files table name/headers/cells, original Section text, divided header and
  footer, and secondary Close at logical inline end.
- **:15:** Projects heading and adjacent 3 active Badge, divided 140px start List,
  Dashboard current cue, Welcome back/body copy, Section ancestry, and primary
  New Project at logical inline end.
- **:16:** Settings title, divided 150px navigation panel with five settings rows
  and General current cue, General Settings/body copy, Card ancestry, full-width
  header/footer, shared panel/content bounds, and secondary Reset/primary Save
  Changes at logical inline end.

Existing executable Rust suite `layout` retains slot/native-semantics coverage;
existing browser suite `layout` retains the original Full Bleed table-bound check.
Coordinator command for the new suite (using an already running showcase/browser):

```sh
SHOWCASE_URL=http://127.0.0.1:8128 node tests/layout_closure.browser.mjs
```

Local checks: Node syntax validation, evidence JSON parsing and `git diff --check`.
Cargo, Chrome and services were not run, per assignment. Runtime execution and
parent closure remain coordinator-owned. No manual device or speech claim is made.

**BLOCKED — pinned appearance for :13–:16:** no matched reference captures of
these four actual upstream templates or executable raster comparison are available
in this contribution. Prerequisite: capture the pinned recipes and matched Rust
output reproducibly with recorded 4:3 catalog framing, viewport, theme/mode,
loaded font, direction and device scale, then compare decoded image output in an
executable test. Account explicitly for the existing Table and selected-row
adapters. The new DOM/geometry assertions do not establish visual parity.

### Blocked items

None in the assigned implementation scope. The coordinator owns Rust and browser runs; the new probes have not been executed in either runtime. No new rendered, AX, or manual assistive-technology evidence is claimed.

```sh
SHOWCASE_URL=http://127.0.0.1:8128 node tests/layout.browser.mjs
```
