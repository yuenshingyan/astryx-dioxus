# Selector Option: pinned showcase row reference

`reference.html.gz` is server-rendered from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The generator checks the
`SelectorOptionShowcase.tsx` blob, then renders its actual `renderOption`
recipe over the template's four options. This is an offline pinned-source
replay, not a screenshot of the published catalog. It includes the upstream
Core reset and runtime CSS, the built Neutral theme, and the same Figtree
font as the Rust showcase. The template uses the Heroicons 2.2.0 User
outline (MIT; [license](../../../assets/licenses/heroicons.txt)).

## Regenerate

In a clean checkout at the pin, using Node 22.23.2 and the upstream
lockfile with pnpm 11.10.0, set `DIOXUS_REPO` to this repo's absolute path:

```sh
pnpm --filter astryx --filter '@astryxdesign/build...' \
  --filter '@astryxdesign/core...' --filter '@astryxdesign/theme-neutral...' \
  install --frozen-lockfile --ignore-scripts
pnpm -F @astryxdesign/core run build:i18n
pnpm -F @astryxdesign/core run build:esm
pnpm -F @astryxdesign/core run build:css
(cd packages/themes/neutral
  pnpm exec astryx theme build src/neutralTheme.ts -o dist/theme.css --icons-specifier ./icons.mjs
  pnpm exec tsup
)
fixture="$DIOXUS_REPO/tests/fixtures/selector-option-closure"
cp "$fixture/reference.tsx" packages/cli/.selector-option-reference.tsx
pnpm exec esbuild packages/cli/.selector-option-reference.tsx --bundle \
  --packages=external --platform=node --format=esm --jsx=automatic \
  --outfile=packages/cli/.selector-option-reference.mjs
NODE_ENV=production node packages/cli/.selector-option-reference.mjs \
  "$DIOXUS_REPO/assets/fonts/Figtree-latin.woff2" > "$fixture/reference.html.gz"
```

The reference needs only Core's runtime output, not its declarations or
upstream accessibility test builds. Uncompressed HTML SHA-256:
`e686d705200209fc9b3b137d1feb63852e5e4b79aa79f282c299aba1f6f0e104`.

## Capture and compare

With the coordinator's CDP browser and showcase preview already running:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8202 \
  node tests/selector_option_closure.browser.mjs
```

Both captures use the same browser, a 1200 × 800 viewport at DPR 1, a
16px root, and a 332 × 224 viewport-relative crop of the four rows at a
300px host width in Neutral light, LTR. The suite opens the live showcase
picker and stages its actual rendered option content, without restyling the
rows. It checks that every icon, label, and description region paints and
compares every RGBA pixel. The crop excludes the Selector-owned trigger,
popup chrome, row selection highlights, and positioning.
