# Grid port

Grid renders a native `div` without adding a role, tab stop, or item wrappers. Fixed columns preserve `1fr` minimum-content behavior. Responsive fill and fit use native CSS repeat tracks; a positive cap uses the effective column gap and lets a lone track shrink below its minimum width. Gap steps reuse shared tokens. Row height, axis alignment, sizing precedence, and reflected theme attributes follow the pinned source. Track declarations stay in the component CSS layer so caller classes and media queries can override them.

## Source and verification

Compared against [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Twenty retrieved Grid source/spec/test/template and token blobs were checked against that revision's Git tree, including:

| Upstream path | Git blob |
| --- | --- |
| `packages/core/src/Grid/Grid.tsx` | `b9ec203c718fbee3868a5d164574b694989e0785` |
| `packages/core/src/Grid/GridSpan.tsx` | `7c109c52923e91c4e306fe07faf4a260703fc2db` |
| `docs/specs/components/Grid/Grid.spec.md` | `9170217bd04de747a7869cd6491de39638f46396` |

The showcase uses the five pinned template titles, card content, and span arrangements. The Card Gallery uses `GridRepeat::default()` (`Fill`). Both responsive demos cap the count at two: their pinned width limits already allowed at most two tracks, but the cap also lets a single track shrink below the 180px minimum on narrow containers.

Responsive Auto-Fit retains the six pinned teams and uses a native range input instead of the upstream Layout and ResizeHandle. The source only shows populated tracks at its supported widths. The Rust demo adds a “Show one team” checkbox so a wide panel visibly collapses the unoccupied second track and stretches the remaining card. The spanning examples use the public [GridSpan](grid-span-port.md) component. Upstream splitter fidelity remains outside this Grid change.

### Queue follow-up

- **Already implemented (Grid:01–05):** The public track, spacing, alignment, sizing, and GridSpan composition behavior matches the pinned source for the checklist inputs. No runtime or stylesheet changes were needed. The showcase adds a numeric `row_height` example: a direct child uses one row beside a three-row item, then a two-row item fills the remaining space.
- **Already implemented (Grid:06–10):** `GridDashboardLayout`, `GridGalleryExample`, `GridResponsiveAutoFit`, `GridShowcase`, and `GridWithGridSpan` are presented under their pinned titles in `examples/showcase/grid.rs`. The native slider and sparse Auto-Fit state are the existing showcase adaptation described above.

### Remaining verification

- **Grid:01–05:** Run the SSR and browser suites. New coverage checks all eleven spacing tokens on each axis, fixed counts at narrow widths, fill versus fit with empty tracks, capped reflow below the minimum, measured spans and gaps in numeric rows, direct-child tab order in LTR and RTL, and media overrides of both track declarations. The existing alignment matrix checks both axes, including browser `normal`.
- **Grid:06–10:** Run the browser suite for named pattern geometry, including dashboard and featured spans, consistent gallery card widths, and the Auto-Fit controls at the widest and narrowest settings. No live geometry results were obtained in this queue follow-up. The test needs a local showcase preview:

```sh
SHOWCASE_URL=http://127.0.0.1:8112 node tests/grid.browser.mjs
```

The original port passed the five standard Rust checks, including the full Cargo test suite and the WASM showcase build check. Those results predate the new coverage. No Cargo builds, Rust tests, or browser checks were run for this follow-up.

### Blocked verification

- **Grid:06–10:** Rendered appearance comparison still needs upstream captures of all five pinned templates at matching viewport, theme, and font settings. The pinned source comparison is not a rendered baseline.
