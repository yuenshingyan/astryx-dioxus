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

## Blocked

- **05–06 (hand-built or hook-backed props and motion):** The Rust Resizable API exposes a region, not the shared upstream props form. The hook/handle also lack the upstream pane-lending and edge-reveal lifecycle. This needs the Resizable owner's `src/resizable/use_resizable.rs`, `src/resizable/resize_handle.rs`, and `src/resizable/mod.rs`, a Resizable-owned counterpart to `resizablePane.ts` (`src/resizable/resizable_pane.rs`), and `src/lib.rs` for any new public props export. Those paths are outside this assignment. A separate LayoutPanel-only controller would bypass the same-region handle contract. Once that work lands, verify motion direction and reduced-motion behavior in the browser.

```sh
SHOWCASE_URL=http://127.0.0.1:8127 node tests/layout_panel.browser.mjs
```
