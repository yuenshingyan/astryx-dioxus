# Pinned Center CLI recipe comparison

This opt-in raster test requires an independently built upstream reference.
The upstream Git tree has PNGs for the separate Storybook Default story, not
these three CLI block recipes. The upstream inputs are from
`meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`, under
`packages/cli/assets/templates/blocks/components/Center/`:

| Template | Git blob | Showcase capture root |
| --- | --- | --- |
| `CenterHorizontal.tsx` | `a0e115dbd7e1b8e324dac9eceee800a7b759e503` | Card containing `#center-formatting` |
| `CenterInsideACard.tsx` | `906227e1862d962dda049f522630d980371f63a2` | Card containing `#center-empty-state` |
| `CenterShowcase.tsx` | `863868008efeb97e173dcb74fedec3db60015c2d` | `#center-showcase` |

## Build the reference

In a separate clean checkout of that upstream revision, run its locked setup
(`pnpm install --frozen-lockfile`) and `pnpm build` using the upstream
`packageManager` version. Then, from the upstream root:

```sh
cp "$DIOXUS_REPO/tests/fixtures/center-closure/reference.tsx" apps/docsite/.center-reference.tsx
pnpm exec esbuild apps/docsite/.center-reference.tsx --bundle --packages=external \
  --platform=node --format=esm --jsx=automatic --outfile=apps/docsite/.center-reference.mjs
node apps/docsite/.center-reference.mjs "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" \
  > "$CENTER_REFERENCE_HTML"
```

The generator renders the original templates with upstream React, Core CSS,
reset and built Neutral theme. Only the reference data markers and shared
Figtree font bytes are added. Keep the resulting self-contained HTML with the
capture report; do not substitute Rust HTML or a StyleX reconstruction.

## Capture and compare (coordinator)

From the Dioxus root, with a coordinator-owned CDP browser and showcase preview
already available:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8114 \
  CENTER_RASTER_DIR="$CENTER_RASTER_DIR" \
  node tests/fixtures/center-closure/compare.mjs "$CENTER_REFERENCE_HTML" \
  > "$CENTER_RASTER_REPORT"
```

This needs no network access to upstream at test time. Both arms use the same
Chromium, 1024 × 768 viewport, DPR 1, Neutral light, horizontal LTR, and the
showcase's Figtree font. Each full recipe, including its Card where present,
is captured in a 640 × 304 white frame at (32, 32) with 24px inset. Only the
framing and inherited environment are set by the test, not component styles.
Set `CENTER_RASTER_DIR` to save both PNGs for every recipe. The report records
the reference HTML digest, browser, capture dimensions,
relative root boxes, per-arm PNG digests, different-pixel counts, and maximum
RGBA channel deltas. The test requires nonblank captures and exactly zero
changed pixels in each pair. A nonzero count is a failure; the report is
written before that assertion, not treated as an accepted tolerance.
