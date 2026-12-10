# LayoutPanel checkpoint

`LayoutPanel` renders one non-shrinking `div` that owns its padding and overflow. It scrolls by default; disabling scrolling clips overflow. An overflowing panel without a caller role acquires a named group through the shared scroll-region hook. A numeric width of zero clips content and disables automatic scroll naming. On its own it does not make children inert. The numeric-zero path also omits the panel divider: the pinned source leaves the divider on, but a 1px border floors the border-box width at 1px, defeating the zero-width geometry. CSS string widths, including `"0px"`, still follow ordinary CSS sizing.

Sources reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Layout/LayoutPanel.tsx`, `Layout/LayoutPanel.doc.mjs`, `hooks/useScrollRegionProps.ts`, `Resizable/useResizable.ts`, `Resizable/resizablePane.ts`, and the two `LayoutPanel/` CLI template implementations. The migration checklist stays open.

## Implemented; verification pending

- **03:** The omitted scroll name now resolves `@astryx.scrollRegion.label` in the active locale and falls back to `Content`. An explicitly supplied `scroll_label`, including the literal `Content`, does not translate. The browser suite checks the locale change and both AX names.
- **05–06 (hook region):** `LayoutPanel { resizable: region }` uses `region.size()` instead of the fixed `width` prop. Use an adjacent `ResizeHandleWithOptions` with the same region and axis. It already moves contained focus to the handle and makes a collapsed panel inert; this works with `controls` or with the correctly placed sibling. The SSR suite checks width precedence. The browser suite exercises horizontal and vertical keyboard sizing, programmatic collapse with focus inside, inertness, and keyboard reopening for both the attached and adjacent-width paths. These paths currently snap, not slide.
- **08–09:** The named Navigation and Showcase examples reuse the existing 140px start-slot arrangements with `List` and `ListItem`, preserving the current-page cue. The browser suite checks the titles, rows, and slot arrangements, including the Showcase header and footer. The active row's paint is demo styling, not a selected-state API on `ListItem`.

## Verification-only

- **01–02, 04**, fixed width in **05**, and existing scrolling/role behavior in **03:** no production changes. The logical content-facing divider, independence from Layout divider defaults, shared gap, explicit padding, and full bleed were already implemented. The focused browser suite measures LTR/RTL inset and divider geometry, computed border paint, child bleed, overflow and clipping; the SSR suite checks all 11 padding steps and preserves caller attributes.
- Rust and browser suites were not run for this change. Matched raster comparison, manual keyboard and screen-reader checks (including spoken output), and other browser engines remain open. Computed paint and AX assertions do not establish those results.

## Closure assignment LayoutPanel-closure-01

Reviewed the current implementation and the pinned `LayoutPanel.tsx` and
`LayoutPanel.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The supplied saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
changes Stack Toast verification only; it contains no LayoutPanel patch to recover.
`docs/queue-recovery.md` contains no LayoutPanel-specific recovery entry.

Requirements 01–04 already have production implementations; none were changed.
`tests/layout_panel_closure.rs` adds explicit/omitted divider versus Layout-default
coverage for both slots and the optional role/label matrix with scrolling disabled.
`tests/layout_panel.browser.mjs` additionally checks the initial default AX name
`Content` and both clipped overflow axes without scroll measurement on disabled
panels. Existing suites retain all eleven padding-step assertions, logical border
mirroring, translated names, zero/full-bleed geometry and handle-only dividers.

Local checks: direct rustfmt of the new Rust test, Node syntax check of the browser
suite, JSON parsing of the evidence manifest, and `git diff --check`. Cargo and
browser runtime checks were deliberately not run; the coordinator owns them.

**BLOCKED (pinned appearance):** no matched upstream LayoutPanel raster captures
are available in the repository. Prerequisite: reproducible captures of the pinned
upstream start/end, divider and padding states (including LTR/RTL), with fixed
viewport, theme, font and scale, plus an executable comparison against Rust output.
Computed styles and AX checks do not establish visual parity. No manual device or
spoken-output verification is claimed. Parent closure remains with the coordinator.

## Closure assignment LayoutPanel-closure-05

Reviewed `AGENTS.md`, the recovery notes, the supplied saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast tooling only), and the
current panel, handle, examples and tests. Re-fetched `LayoutPanel.tsx` and
`LayoutPanelNavigation.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`;
the former matches the previously saved source byte-for-byte.
No production implementation or showcase changes were needed for existing behavior.

- **05:** Added `fixed_panel_width_preserves_pixels_and_arbitrary_css` for fractional
  pixels, `ch` and `clamp` widths, and
  `region_width_owns_sizing_with_a_matching_adjacent_handle_on_both_axes` for
  hook width precedence and the separator orientation on each matching axis.
  Existing `layout_panel` browser tests resize on ArrowRight/ArrowDown and compare
  resulting widths. Hand-built/shared props remain unavailable; this is not full
  region/props parity.
- **06:** Existing `layout_panel` browser tests assert focus moves from the panel
  button to its handle on programmatic collapse, width becomes zero, inert blocks
  refocusing, and Enter reopens and restores focusability. Both directly attached
  and adjacent `width: region.size()` fixtures are covered. These are assertions
  awaiting coordinator execution, not new runtime evidence. Neither hook sliding
  nor hand-built props is implemented; do not close this requirement.
- **08:** The existing named Navigation example matches the pinned fixed 140px
  list/content arrangement. Extended `layout_panel` browser assertions check the
  navigation AX name, three list rows, fixed width and same-row placement beside
  content at both 400px and 220px layout widths. Existing title, current-page and
  row-content assertions remain. The local current-page background is a demo
  adaptation, not proof of upstream `isSelected` appearance.

Checks run: direct rustfmt on `tests/layout_panel_closure.rs`, Node syntax check of
`tests/layout_panel.browser.mjs`, JSON parsing of the closure evidence, and
`git diff --check`. Cargo and browser runtime suites were deliberately not run,
per assignment; coordinator execution is required. No manual device checks or
spoken-output verification is claimed. Parent closure remains with the coordinator.

**BLOCKED (05–06):** prerequisite is Resizable-owner implementation of the shared
props API, hook-owned pane lending and edge-slide lifecycle, including hand-built
props focus/inert handling, in the paths listed below. These paths and any public
exports are outside this assignment's allowlist. Do not duplicate that ownership
inside LayoutPanel.

**BLOCKED (pinned Navigation appearance):** prerequisite is reproducible upstream
Navigation raster captures at the pinned revision, with recorded viewport, theme,
font and scale, and an executable comparison of Rust output to those captures.
None is available here; geometry and DOM assertions do not prove visual parity.

## Closure assignment LayoutPanel-closure-09

Reviewed `AGENTS.md`, the recovery notes, the saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast tooling only),
and the current panel/showcase/tests. Fetched and read the upstream component,
component documentation, specification and `LayoutPanelShowcase.tsx`/`.doc.mjs`
at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The Showcase source SHA-256 is
`f67f6339a335e0b11cf87bab6fee3d48c91052fc3852281d7ac968eac3919e6b`;
its doc hash is `64a6364741079feb439031a2da953c6754e6a70628d5827473dadcbd6e338fcb`.
The source uses one 140px navigation panel, four list rows, muted cards in the
header/content/footer, and dividers on the header, panel and footer. The doc's
sidebar/detail/secondary-content description is a usage description, not three
separate templates.

The existing `LayoutPanelShowcase` already renders this arrangement; no production
or showcase changes were needed. Extended executable browser suite `layout_panel`
with the `Dashboard navigation` AX name and the assertion
`LayoutPanelShowcase retains the pinned sidebar/content/header/footer arrangement`
at 400px and 220px layout widths. It checks fill mode, slot order, exactly one
panel, fixed 140px width, content beside the panel, full-width header/footer above
and below the middle row, three muted cards, and all three dividers. Existing
assertions check the four row labels and Overview's current-page cue. The cue is
still demo styling rather than upstream ListItem selected-state paint.

Checks run: `node --check tests/layout_panel.browser.mjs` and `git diff --check`.
Cargo and browser runtime suites were not run, as instructed; the coordinator
must execute the declared suites. No manual device or spoken-output checks are
claimed. Parent closure remains with the coordinator.

**BLOCKED (09 pinned appearance):** a reproducible capture of the actual upstream
Showcase at the pinned revision is missing. Prerequisite: reference raster(s)
with recorded viewport, theme, fonts and device scale, plus an executable image
comparison against the Rust Showcase at the same settings. DOM, geometry and
computed styles are not visual parity evidence. No synthetic port screenshot is
substituted for that reference.

## Blocked

- **05–06 (hand-built or hook-backed props and motion):** The Rust Resizable API exposes a region, not the shared upstream props form. The hook/handle also lack the upstream pane-lending and edge-reveal lifecycle. This needs the Resizable owner's `src/resizable/use_resizable.rs`, `src/resizable/resize_handle.rs`, and `src/resizable/mod.rs`, a Resizable-owned counterpart to `resizablePane.ts` (`src/resizable/resizable_pane.rs`), and `src/lib.rs` for any new public props export. Those paths are outside this assignment. A separate LayoutPanel-only controller would bypass the same-region handle contract. Once that work lands, verify motion direction and reduced-motion behavior in the browser.

```sh
SHOWCASE_URL=http://127.0.0.1:8127 node tests/layout_panel.browser.mjs
```
