# Grid:09–10 upstream reference

`reference.html.gz` is static React output of the original GridShowcase and
GridWithGridSpan CLI templates at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`.
It embeds built upstream Core, Neutral and reset CSS, plus the showcase's Figtree
Latin WOFF2. It contains no Dioxus markup or handwritten component CSS. See
[third-party notices](../../../THIRD_PARTY_NOTICES.md).

The generator validates Git blob hashes for both templates, Grid, GridSpan, and
tokens. The template metadata was also checked against the pinned Git tree:
GridShowcase.doc.mjs `b21b55372380680c5825f2174dec1d588079e106` (Card/Grid,
no description), GridWithGridSpan.doc.mjs
`b3b6d3f725edb309364d85071596524acec74209` (featured spanning items).

## Reproduce

From a clean upstream checkout/archive of that exact pin, with upstream's
`pnpm@11.10.0` and Node.js (generated with v22.23.2), set `DIOXUS_REPO` to this
repository's absolute path:

```sh
pnpm --filter astryx --filter '@astryxdesign/build...' \
  --filter '@astryxdesign/core...' --filter '@astryxdesign/theme-neutral...' \
  install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/core build
pnpm -F @astryxdesign/theme-neutral build
fixture="$DIOXUS_REPO/tests/fixtures/grid-closure"
cp "$fixture/reference.tsx" packages/themes/neutral/.grid-closure-reference.tsx
pnpm exec esbuild packages/themes/neutral/.grid-closure-reference.tsx --bundle \
  --packages=external --platform=node --format=esm --jsx=automatic \
  --outfile=packages/themes/neutral/.grid-closure-reference.mjs
NODE_ENV=production node packages/themes/neutral/.grid-closure-reference.mjs \
  "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" > "$fixture/reference.html.gz"
```

Uncompressed SHA-256 (asserted by the suite):
`a7ef35f71185ecda7e8c7fc5ba100ab506b79bfabe840f6c476556245c99d789`.
Two successive generations were byte-identical in this assignment.

## Capture and compare

The coordinator supplies an already running Chrome CDP endpoint and showcase:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8113 \
  GRID_RASTER_DIR=/path/to/captures node tests/grid_closure.browser.mjs
```

The executable suite captures the pinned React reference and actual live Dioxus
output separately in the same browser, offline from upstream. It compares both
full grids in LTR and RTL with a 1200×1200 viewport, DPR 1, Neutral light, 16px
root size, loaded Figtree, and matching integer origins. Grid widths stay at the
original 400px and 500px. Capture height includes the entire grid plus a 24px
margin on every edge; geometry must match before raster comparison. No component
paint, track, spacing, height, or typography styles are replaced.

Each pair must have equal geometry, text content and Card variants, nonblank
captures, and **zero differing decoded RGBA pixels**. The report records browser
version, viewport, crop, reference digest, PNG digests and the first differing
pixel. Optional `GRID_RASTER_DIR` preserves both PNGs even when comparison fails.
The source and captures are not themselves a parity result: the coordinator must
run the browser suite. No Chrome or Cargo execution occurred in this assignment.
