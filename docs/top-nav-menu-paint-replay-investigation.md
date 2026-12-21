# TopNavMenu: recorded paint versus composited screenshots

Follow-up to the original-runtime verification published in #533. These probes
change no production code or acceptance input and claim no integration credit.
The public worktree stayed clean throughout; installed browser/Node tools only.

## New executed evidence

Artifact directory:
`.git/astryx-evidence/top-nav-menu-source-e389bc76/surface-investigation/`.

- `run-02-focused-frame`: twelve complete cases, top-level and cross-site iframe,
  each light/dark × closed/open/row-hover. The same compiled interaction assertions
  pass in both contexts. Viewport1200×1600 and DPR1 were checked. Corresponding
  original-versus-port raster differences remain the same; simply embedding the
  candidate in an iframe does not fix the discrepancy. Initial iframe focus
  failure is retained in run01; focusing the real iframe fixed probe setup,
  without replacing `document.hasFocus()` or any assertion.
- `run-03-layer-agent-after-navigation`: enabling Page/DOM/LayerTree after page
  navigation obtains128 layer events and12 paint-command records. Earlier absent
  LayerTree events were an instrumentation limitation, not evidence that the
  browser cannot supply them. The combined setup change does not identify which
  individual enabling step was necessary.
- Home's recorded rounded-rectangle commands match exactly: local bounds
  `(109,8)-(172,40)`, radius8, color`#33DFE2E5`, AntiAlias. The candidate also has
  an SVG `saveLayer` elsewhere in the picture; that is a lead, not a cause claim.
- `run-05-source-icon-shape-declaration-order`: removing the extra glyph span
  in the captured clone, matching the pinned Icon owner's direct child shape,
  does not fix20 pixels or remove that SVG layer. No shared Icon change retained.
  The earlier script declaration-order error is retained in run04.
- `run-07-source-initial-overflow`: visible overflow set before the cloned popup's
  first layout/open still does not fix Home. It introduces additional differences;
  no production change retained.

## Recorded-paint replay

`run-06-recorded-paint-replay` retains all twelve complete1200×1600 paint replays,
command logs, layer events, original screenshot comparisons and full replay
comparisons. Replay is not a substitute for the composited scene: separate layers
can carry popup content absent from the selected layer's replay.

`run-08-inspect-existing-replays` compares the complete Home neighborhood
`(140,39,66,34)` in those existing replays. All six reference/candidate pairs are
**bit-identical**, with no RGB tolerance. Their replay pixel at global(145,40)
(the screenshot clip's disputed(113,8)) is39/39/42/255 in dark mode on both sides.
The composited screenshots instead yield38/38/41/255 for the reference and
40/40/43/255 for the candidate when open. Thus the discrepancy is not present in
that Home paint primitive's recorded replay; it appears in the later full-scene
path. This does not establish which compositing/raster/capture operation causes it.

The Home-region analysis is explicitly a primitive diagnostic. Full images and
full-frame differences remain preserved. The acceptance comparator, capture
matrix/geometry, allowed corners and75-second per-process budget remain intact.
No replay replaces a screenshot; no screenshot failure is filtered away.

## Status

Canonical TopNavMenu remains blocked on its existing20-pixel dark/open failure.
No CSS/API changes, mask, tolerance increase, waiver, new dependency, inventory
closure or claim of complete parity. Main remains221/261. The next supported
investigation is the scene's compositing/layer path, not another guessed Home CSS
change. Full native/WASM CI passed for the separate #533 documentation head;
these read-only/diagnostic follow-ups did not rerun Rust tests or full CI.
