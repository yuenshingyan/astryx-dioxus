# CheckboxIndicator pinned raster reference

`reference.mjs` renders the compiled upstream React components and the actual
**Restyle an indicator (the common path)** declaration from
`packages/core/src/Indicator/Indicator.doc.mjs` (Git blob
`baeea1c083f94fa368c423634e10fef6f4a9a908`). The fixture runs that declaration via
upstream `defineTheme`, extending built Neutral for the same base palette as the
showcase, and includes upstream `generateThemeCSS` output because SSR does not
run the Theme provider's stylesheet injection effect. It uses the upstream
Core, reset and Neutral CSS, not the Rust stylesheet or a reconstructed DOM.

From a separate clean checkout of `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, use the pin's `packageManager`
version and build with `pnpm install --frozen-lockfile` and `pnpm build`. Then:

```sh
cp "$DIOXUS_REPO/tests/fixtures/checkbox-indicator-closure/reference.mjs" \
  apps/docsite/.checkbox-indicator-reference.mjs
(cd apps/docsite && node .checkbox-indicator-reference.mjs) > "$CHECKBOX_INDICATOR_REFERENCE_HTML"
```

The coordinator can run the following against its existing CDP browser and
showcase preview. `CHECKBOX_INDICATOR_RASTER_DIR` is optional; it retains both
PNGs for each case. The test does not start a server or fetch the reference
from the network.

```sh
cd "$DIOXUS_REPO"
CHECKBOX_INDICATOR_REFERENCE_HTML="$CHECKBOX_INDICATOR_REFERENCE_HTML" \
CHECKBOX_INDICATOR_RASTER_DIR="$CHECKBOX_INDICATOR_RASTER_DIR" \
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8122 \
  node tests/checkbox_indicator_closure.browser.mjs
```

The comparison captures each indicator in a 40×40 white frame at 1024×768,
DPR 1, Neutral light, with no owner focus or hover. The frame stays in the
indicator's original theme/host ancestry; surrounding labels and row layout
are outside this indicator-paint comparison. It requires nonblank captures and
**zero changed decoded RGBA pixels** in each pair. Cases: default unchecked,
checked, small mixed and disabled; branded unchecked, checked and checked-disabled;
the branded enabled and disabled CheckboxInput visuals; and both branded
RadioList visuals. The report includes the upstream HTML SHA-256, Chromium
version and per-case diff counts. No PNG comparison result is recorded yet.

Without the reference HTML, the same executable still runs its token/target,
reduced-motion and direct-example assertions and a separate forced-colors
raster test. The latter compares each rendered mark against the same box with
only the mark hidden and requires at least eight changed pixels with a 3:1
contrast ratio. It measures Chromium emulation, not a Windows device or speech.
