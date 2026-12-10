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

- **Grid:06–08:** Rendered appearance comparison still needs upstream captures at matching viewport, theme, and font settings. The pinned source comparison is not a rendered baseline.
- **Grid:09–10:** Reproducible upstream references and an executable decoded-pixel comparison are now available below; rendered parity remains unverified until the coordinator runs it.

### Grid-closure-09: verification-only follow-up

Reviewed the saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before editing. That tip changes Stack Toast suite routing,
not Grid. The current `GridShowcase` and `GridWithGridSpan` already match the
pinned templates, so no production Rust, showcase, or CSS changes were made.

`tests/grid_closure.rs` mounts the actual `GridExamples` showcase. Its two tests
assert the Grid heading, three fixed tracks, 400px width, gap-2, twelve direct
unsized default Cards and ordered Item labels; and the Column Spanning heading,
three tracks, gap-4, 500px cap, nine ordered Cards, two cyan featured surfaces,
label/supporting text, two gap-1 vertical stacks, first two-row span, and final
`1 / -1` column span. Neither composition adds a role or tab stop.

`tests/grid.browser.mjs` already measures the featured item's two-row extent and
the summary's full-grid width. New `tests/grid_closure.browser.mjs` captures both
complete original React templates and actual Dioxus grids in LTR and RTL, checks
equal geometry/content/variants, and requires nonblank captures and zero differing
decoded RGBA pixels. The [offline reference and recipe](../tests/fixtures/grid-closure/README.md)
pin the original templates, built Core/Neutral/reset styles, Figtree, viewport,
DPR, theme, origin, and crop. No DOM assertion is counted as appearance parity.

Locally verified: upstream Git blobs against the pinned GitHub tree, byte-identical
repeat reference generation, direct rustfmt, JavaScript syntax, and diff whitespace.
Cargo and Chrome were deliberately not run; the coordinator must run `grid_closure`
and `grid` Rust suites, and `grid_closure` and `grid` browser suites. Pixel parity,
manual device/AT checks, other engines, and parent Grid closure are not claimed.

#### Integration repair

At checkpoint `add6696760ab51932596643b9b68fdbff3162894`, the coordinator's
`grid` (5 tests) and `grid_closure` (2 tests) Rust suites passed. The existing
`grid` browser suite timed out waiting for the Auto-Fit grid to narrow after
assigning the slider value and dispatching a synthetic input event; the raster
suite was not reached. No production Grid changes were present at that checkpoint.

The browser suite now focuses the native range and sends CDP Home/End key pairs
for its 100px/480px endpoints. It asserts focus, the native slider value, the
handler-updated panel style, and the measured panel width before checking the
existing narrow single-track/full-card and wide two-track geometry. This avoids
using a fabricated input event as evidence of user interaction and distinguishes
a control/handler failure from a layout failure. No timeout or retry was added,
and the original geometry assertions remain. JavaScript syntax and diff checks
were run locally; Cargo and Chrome were not run. The coordinator must rerun both
browser suites; neither the resize repair nor pixel parity is claimed passed.

At checkpoint `8fa414417669e2a5f309d8daa39eb2dd1ac75586`, both focused Rust
suites passed again. The native slider endpoint, handler style, and measured
100px panel assertions also passed; the next wait required the grid to be
**strictly** narrower than 100px and timed out. The repair replaces that
unsupported strict boundary with an immediate, diagnostic assertion that the
grid has positive width and fits the 100px endpoint (0.1px geometry tolerance),
still below the configured 180px track minimum. The one-track and full-card
assertions remain unchanged, as do the 480px endpoint and spanning assertions.
No production code, retries, or timeouts were changed. JavaScript syntax and
whitespace checks passed locally; Chrome and Cargo were not run as instructed.
The coordinator must rerun `grid` and `grid_closure` browser suites; this is not
a claimed browser or raster pass.
