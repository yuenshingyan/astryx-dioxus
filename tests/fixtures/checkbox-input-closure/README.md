# CheckboxInput closure reference

Pin: `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
`reference.mjs` renders the actual built React CheckboxInput under Neutral light,
with upstream reset/Core/theme CSS. It verifies HEAD and tracked cleanliness;
it does not reconstruct upstream DOM or use Rust CSS.

In a separate clean upstream checkout, use its pinned packageManager and run
`pnpm install --frozen-lockfile` and `pnpm build`, then:

```sh
cp "$DIOXUS_REPO/tests/fixtures/checkbox-input-closure/reference.mjs" \
  apps/docsite/.checkbox-input-reference.mjs
(cd apps/docsite && node .checkbox-input-reference.mjs) > "$CHECKBOX_INPUT_REFERENCE_HTML"
```

Using the coordinator's existing preview and CDP browser (no server is started):

```sh
CHECKBOX_INPUT_REFERENCE_HTML=/absolute/path/reference.html \
CHECKBOX_INPUT_RASTER_DIR=/absolute/path/captures \
SHOWCASE_URL=http://127.0.0.1:8320 CDP_URL=http://127.0.0.1:9222 \
node tests/fixtures/checkbox-input-closure/compare.mjs

# Independent behavior suites need no upstream reference:
node tests/checkbox_input_closure.browser.mjs
node tests/checkbox_input.browser.mjs
```

The explicit `compare.mjs` raster suite fails if the reference is missing.
It is separate from the automatically selected `checkbox_input_closure` native
contract suite; a passing native contract suite does not close visual parity. It captures the actual Rust
and upstream fields at 1024×768, DPR 1, light/reduced-motion, without focus or
hover, using the same bundled Figtree face in both documents. A fixed white
480×100 frame, 10px padding, preserves each source's theme ancestry. md checked,
unchecked, mixed, read-only and disabled fields include labels/descriptions;
sm compares the mixed indicator only (the async demo's icon/label is outside that
comparison). It requires nonblank upstream captures and zero changed decoded
RGBA pixels per pair. Both PNGs and a report with HTML SHA-256, Chromium version,
clip and changed-pixel counts are retained. Differences fail; there is no update
or tolerance mode. This is not full sm label/layout, tooltip raster, device,
hover/pressed or spoken-output evidence.

Closure-09 extends the zero-tolerance comparison to the initial `2 of 4 enabled`
select-all field (including its partial dash), and all three complete status
fields. Generate the reference again; older HTML lacks these cases and fails.
Status reference messages preserve the pinned template's text without trailing
periods; the current Rust example adds periods, so a literal pixel comparison
may expose this known adaptation. Do not update references to conceal it.
These are isolated field captures, not a claim about full recipe arrangement
(the upstream group nests its choices in a second Stack; Rust flattens them).
Showcase on/off/mixed captures follow the documented three-state adaptation;
the pinned Showcase TSX itself only has two controls and no descriptions.

No reference HTML or raster result was available during this assignment. The
coordinator must generate the pinned HTML and run the comparisons before claiming
appearance parity. Runtime dependencies/builds here are upstream-only; none are
added to the Rust project.
