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

SSR tests cover root semantics, DOM order, fixed and responsive declarations, caps, gap overrides, sizing, and invalid numeric inputs. The root composition case also checks that caller class, ARIA, and inline styles survive, while Grid retains ownership of reflected alignment and appends explicit sizing after caller declarations.

The Chrome showcase test covers the five patterns, responsive resizing, full spans, RTL, and caller media CSS precedence. It now includes a separate alignment fixture for the pinned spec's FR5: all four explicit values and browser `normal`, with measured item offsets and sizes in LTR and RTL. It also checks that a caller media rule can override both axes without changing the reflected props. Live execution of the new geometry assertions is pending integrator verification. The test needs only a local showcase preview:

```sh
SHOWCASE_URL=http://127.0.0.1:8112 node tests/grid.browser.mjs
```

The original port passed the five standard Rust checks, including the full Cargo test suite and the WASM showcase build check. Those results predate the alignment fixture. No Cargo builds or browser checks were run for the showcase follow-up.

### Remaining verification

- **Grid:01–05:** Measure fixed counts at narrow widths, fill versus fit with empty tracks, capped reflow below the minimum, both-axis gap precedence, all alignment choices including browser `normal`, and explicit sizing and row-span geometry. Confirm direct children, keyboard/reading order in LTR and RTL, and that caller media rules can replace both track declarations.
- **Grid:06–10:** Compare all five rendered patterns against the pinned templates. Specifically verify the dashboard widget and summary spans, the gallery's consistent widths at one and two columns, the Auto-Fit range and checkbox (including full-row stretch at wide and narrow settings), the fixed showcase’s three columns, and the featured row and full-width column spans.
