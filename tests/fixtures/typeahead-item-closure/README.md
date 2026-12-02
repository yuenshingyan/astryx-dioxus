# Pinned TypeaheadItem row references

`reference.html.gz` contains static React output from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, using the pinned built Core reset,
Core CSS, and Neutral theme. `reference.tsx` checks both catalog template
blobs and server-renders their `renderItem` recipes with the bootstrap data:
three description-only rows for **TypeaheadItem — Basic**, and four with
medium initials avatars for **Typeahead Item**. A third case renders the
pinned component with the Rust showcase's narrow RTL disabled fixture data.
The reference uses the bundled Figtree font (see
[third-party notices](../../../THIRD_PARTY_NOTICES.md)).

## Regenerate

Use a clean checkout or full GitHub archive of the pinned upstream, Node.js
(generated with v22.23.2), and upstream's `pnpm@11.10.0`. From the upstream
root, with `DIOXUS_REPO` set to this repository's absolute path:

```sh
pnpm --filter astryx --filter '@astryxdesign/build...' \
  --filter '@astryxdesign/core...' --filter '@astryxdesign/theme-neutral...' \
  install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/core run build
pnpm -F @astryxdesign/theme-neutral run build
fixture="$DIOXUS_REPO/tests/fixtures/typeahead-item-closure"
cp "$fixture/reference.tsx" packages/themes/neutral/.typeahead-item-reference.tsx
pnpm exec esbuild packages/themes/neutral/.typeahead-item-reference.tsx --bundle \
  --packages=external --platform=node --format=esm --jsx=automatic \
  --outfile=packages/themes/neutral/.typeahead-item-reference.mjs
NODE_ENV=production node packages/themes/neutral/.typeahead-item-reference.mjs \
  "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" > "$fixture/reference.html.gz"
```

Uncompressed HTML SHA-256: `2eb5c68405080e8ccde9ab6e35c069d6218aa00ca82a8a0ed4ff5f0426f2fd2d`.

## Capture and compare

With the coordinator's existing CDP browser and showcase preview:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8175 \
  node tests/typeahead_item_closure.browser.mjs
```

The suite captures upstream and live showcase row content in separate tabs
of the same browser, without contacting upstream. Each pair uses a 1200 × 800
viewport, DPR 1, Neutral light, a 16px root font, and an identical 352 × 220
viewport-relative crop. The suite crops the decoded viewport screenshots so
focusing a field cannot shift the crop to a different part of the document.
Both crops must start on the white stage and contain painted content. The
suite compares every RGBA pixel and fails on clipped rows or any pixel
difference. The crop covers the item content, not the parent field, option
chrome, popup placement, or interaction styling.
