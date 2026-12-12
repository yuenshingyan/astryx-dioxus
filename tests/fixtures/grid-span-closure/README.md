# GridSpan upstream raster reference

`reference.html.gz` contains static React output from two CLI templates at
`meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`. The generator verifies
each template against its pinned Git blob:

| Template | Git blob |
| --- | --- |
| `GridSpanColumns.tsx` | `1e41033a5e8a6d4af9b8c905dff1b6a2b44b1213` |
| `GridSpanShowcase.tsx` | `6a6b245e1e02a5411e75d7373d88b33742083313` |

The bundle includes the pinned reset and built Core and Neutral stylesheets,
not handwritten CSS or Dioxus output. It embeds the same Figtree Latin WOFF2
as the Dioxus showcase.
See [upstream and font notices](../../../THIRD_PARTY_NOTICES.md).

## Regenerate the HTML

Use a clean checkout or GitHub source archive at the exact upstream pin above,
with Node.js (generated with v22.23.2) and upstream's `pnpm@11.10.0`. Run from
that upstream root, with `DIOXUS_REPO` set to the absolute path to this repo:

```sh
pnpm --filter astryx --filter '@astryxdesign/build...' \
  --filter '@astryxdesign/core...' --filter '@astryxdesign/theme-neutral...' \
  install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/core build
pnpm -F @astryxdesign/theme-neutral build
fixture="$DIOXUS_REPO/tests/fixtures/grid-span-closure"
cp "$fixture/reference.tsx" packages/themes/neutral/.grid-span-reference.tsx
pnpm exec esbuild packages/themes/neutral/.grid-span-reference.tsx --bundle \
  --packages=external --platform=node --format=esm --jsx=automatic \
  --outfile=packages/themes/neutral/.grid-span-reference.mjs
NODE_ENV=production node packages/themes/neutral/.grid-span-reference.mjs \
  "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" > "$fixture/reference.html.gz"
```

Uncompressed HTML SHA-256: `47a551db1e79439761016e4b01947cd1d5276bfb2c43a43260675cc2c7ce8de1`.

## Capture and compare

With coordinator-owned Chrome CDP and showcase preview already available:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8113 \
  GRID_SPAN_RASTER_DIR=/path/to/captures node tests/grid_span_closure.browser.mjs
```

The suite works offline from upstream and requires no build dependencies at
test time. It renders the reference and the live Dioxus grid in separate tabs
of the same Chrome instance. It captures each full grid without catalog
headings at a 1200 × 800 viewport, DPR 1, Neutral light, 16px root font, and the
same integer pixel origin. The crops are 448 × 220 for Columns and 448 × 312
for Showcase, including a 24px margin on each side. It repeats the capture in
LTR and RTL. In each pair the test compares every decoded RGBA pixel,
including gutter, the unsized two-row Card in Showcase, Card surfaces and
borders, and Text paint. It rejects blank captures and nonzero pixel
differences. The report records both PNG digests, differing-pixel count, and
the first differing pixel, if any. `GRID_SPAN_RASTER_DIR` is optional; when set
it saves both PNGs for each pattern and direction.
