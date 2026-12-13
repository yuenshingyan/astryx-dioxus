# Pinned StackItem recipe raster reference

`reference.html.gz` is static React output from the unmodified CLI templates at
[Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e).
It uses the actual upstream HStack, StackItem, Card, and Text, and includes the
pinned reset and built Core and Neutral stylesheets. This is neither a CSS
reconstruction nor a capture of the published catalog. The generator checks the
original template Git blobs before rendering:

| Template | Git blob | Live Dioxus row |
| --- | --- | --- |
| `StackItemFill.tsx` | `4cca4cf1853b2cdbe0f6d7f9a8ba4cab73ca3894` | `#stack-item-fill` |
| `StackItemShowcase.tsx` | `027a116639cb76ade8320969212752730dfe103b` | `#stack-item-showcase` |

Uncompressed HTML SHA-256: `a0f87270e4d4737d8bd2afdf404e8749937db99029f981237667761aa1f29f45`.
The embedded Figtree Latin WOFF2 is the same font asset used by the showcase.
See [upstream and font notices](../../../THIRD_PARTY_NOTICES.md).

## Regenerate the HTML

Use the upstream source archive or a clean checkout at the exact commit above
with Node.js (generated with v22.23.2) and the pinned `pnpm@11.10.0` on `PATH`.
From the upstream root, with `DIOXUS_REPO` pointing to this repository:

```sh
pnpm --filter astryx --filter '@astryxdesign/build...' \
  --filter '@astryxdesign/core...' --filter '@astryxdesign/theme-neutral...' \
  install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/core build
pnpm -F @astryxdesign/theme-neutral build
fixture="$DIOXUS_REPO/tests/fixtures/stack-item-closure"
cp "$fixture/reference.tsx" packages/themes/neutral/.stack-item-reference.tsx
pnpm exec esbuild packages/themes/neutral/.stack-item-reference.tsx --bundle \
  --packages=external --platform=node --format=esm --jsx=automatic \
  --outfile=packages/themes/neutral/.stack-item-reference.mjs
NODE_ENV=production node packages/themes/neutral/.stack-item-reference.mjs \
  "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" > "$fixture/reference.html.gz"
```

## Capture and compare

With the coordinator's CDP browser and `showcase` preview already running, run:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8115 \
  STACK_ITEM_RASTER_DIR=/path/to/captures node tests/stack_item_closure.browser.mjs
```

This runs offline from upstream. It captures both full recipe rows (not the
catalog headings), in separate tabs in the same Chrome session: 1200 × 800,
DPR 1, Neutral light, LTR, 16px root, identical Figtree bytes and 548 × 112
white crops with a 24px inset. Only the surrounding frame and inherited
environment are set by the test. The suite checks each recipe is in its crop at
the pinned width cap with the expected labels and loaded font. It then asserts
nonblank captures and zero differing decoded RGBA pixels per recipe, including
the Cards, text, gaps, and remaining-space sizing. The report records browser
identity, crop coordinates, PNG digests, differing-pixel counts, and the first
differing coordinate if any. Set `STACK_ITEM_RASTER_DIR` to keep the PNG pairs.
