# Token catalog capture fixture

`reference.json.gz` contains React static markup for all six unmodified Token
recipes, rendered in light and dark Neutral with upstream `Theme`. It also
contains upstream reset, compiled StyleX, and compiled Neutral CSS in cascade
order. The source is `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`, not a
live docsite deployment. Astryx source is MIT licensed; see
[`THIRD_PARTY_NOTICES.md`](../../../THIRD_PARTY_NOTICES.md). The template's
TagIcon, UserIcon, StarIcon, and ShieldCheckIcon are from Heroicons 2.2.0 (MIT).

## Regenerate

In a clean, separate checkout of the pinned upstream revision, using Node
22.23.2 and the upstream package manager (pnpm 11.10.0):

```sh
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 pnpm install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/build build
pnpm -F @astryxdesign/core build
pnpm -F @astryxdesign/theme-neutral build
```

Then, from this port's root, run:

```sh
node tests/fixtures/token-closure/generate.mjs /path/to/built/upstream
```

For a clean source archive from the pinned GitHub codeload URL rather than a
Git checkout, append `--archive`. The generator checks Git blob hashes of the
six templates, Token, reset, Neutral theme source, and upstream lockfile.

`tests/token_closure.browser.mjs` captures the fixture and the Dioxus examples
with the same Chrome target, 1200 × 1600 viewport, DPR 1, and vendored Figtree
font. It crops each example in an isolated 424px-wide frame on the theme surface;
the port's extra details readout and the removable recipe's third (Undo) group
are excluded from the idle comparison. Both local additions are tested separately.
The six idle recipes produce twelve light/dark raster comparisons.
Each comparison checks raster dimensions and painted content, then bounds the
fraction of painted pixels exceeding an RGB delta of 3 to 1%. This compares the
rendered recipes, not the catalog's surrounding page or interactive states.
The test does not need a network connection to upstream.
