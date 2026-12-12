# Center port

## Source and scope

This audit used [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Git blob hashes matched the pinned tree for `Center.tsx` (`4e2c74dac91ee1e66e6edfd540936f0b5da35358`), `Center.spec.md` (`29bd13dfa191340f6111664ea524b28b33656579`), the English docs and upstream tests, and all three CLI templates and their metadata. The audit also verified `BaseProps`, `mergeProps`, `themeProps`, the naming helper, shared size/spacing types, Layout's padding modules, theme tokens, and the Card, Stack, Icon, IconButton, Text and Heading sources used in the patterns. The pinned package lock resolves Heroicons 2.2.0; all seven local glyph paths match the corresponding outline SVGs in that tag.

## Evidence by checklist item

- **Axis and inline display:** The bundled selectors and SSR reflection match the pinned flex rules. `Horizontal` sets main-axis `justify-content`; `Vertical` sets cross-axis `align-items`; `Both` sets both. This preserves the FR2 gap: in vertical writing the single-axis names do not denote physical axes. The default is block-level flex; the inline modifier uses `inline-flex`. The showcase now includes explicit vertical-only and inline examples.
- **Padding:** The eleven supported values match the pinned spacing tokens. Source and SSR confirm per-edge resolution (edge → axis → uniform), explicit zero, and no publication of container-padding variables. The bundle uses logical properties, not physical side names.
- **Sizing and semantics:** SSR verifies numeric pixels, CSS values, native child order, no added role/name/tab stop, and caller opt-in to root semantics. CSS-wide keywords such as `inherit` apply to the dimension itself instead of to an intermediate custom property. PR #241's focused Chrome suite verified that computed `width`, `max-width`, and `min-height` match the explicitly sized parent in the `inherit` case.
- **Templates:** Horizontal Center uses the pinned 520px Card and six named, small ghost formatting controls; the writing-mode caveat is now shown alongside it. Inside a Card uses the pinned 400px Card, 200px Center, Inbox icon, bold body text (not a semantic heading in the source), and supporting description. Center uses the pinned full-width 240px box and level-four heading. All three render in the focused SSR suite. This verifies recipe composition, not every dependency's behavior or published pixels.

## Remaining closure evidence

### Verification only

Review of the pinned implementation, contract, Storybook default and all three CLI recipes found the listed behavior and named examples already implemented. This follow-up changes no runtime code, styles or examples.

- **Layout and rendering (historical):** PR #241 passed the Center Chrome suite and full CI. It covered inherited dimensions, inline display, and flex axes and logical padding in horizontal and vertical writing with LTR and RTL. It compared the three Rust recipes to clones with source-derived flex declarations, not to rendered upstream recipes. The earlier focused SSR runs covered markup and the isolated Storybook fixture's Section variant, sizing, axis and box styles, not their paint.
- **Live root adapters (historical):** PR #243's Chrome run verified the mounted `div`, caller attributes, protected `data-axis`, native click delivery and width precedence (prop → caller class → caller inline style). Dioxus `onmounted` and CSS inputs are adapters, not literal React `ref` or StyleX `xstyle` parity.
- **Accessibility regression (pending coordinator run):** `tests/center.browser.mjs` now queries Chromium's AX nodes for the actual Center root and six formatting buttons. It checks that the root adds no semantic role, name or focusability and that the buttons expose the expected names and roles. It also sends native Tab events from a preceding control through all six buttons to a following control, checking order and absence of extra stops. These assertions are stronger than DOM label checks but do not establish screen-reader speech or virtual reading order.

### CLI recipe raster comparison (Center:raster)

The saved result `5e751c92` (recorded in the queue at `f8e2af30`) is already present. Its AX/native Tab checks and the existing flex geometry and native root/click assertions are unchanged. Those assertions do not compare upstream paint.

The [opt-in raster test](../tests/fixtures/center-closure/README.md) uses the three unmodified CLI templates at `476a315` as the independent reference. It captures the reference and the full showcase recipes in the same Chromium viewport (1024 × 768, DPR 1), in matching 640 × 304 frames under Neutral light with Figtree. It reports different-pixel counts and maximum channel deltas for `CenterHorizontal`, `CenterInsideACard`, and `CenterShowcase`; the assertion requires zero changed pixels in each pair.

**BLOCKED:** No rendered upstream CLI reference HTML or raster results are available. Generate the self-contained HTML from the clean upstream revision and its locked, built Core and Neutral theme packages using the linked recipe, then run the comparator with the coordinator's Chrome and showcase preview. The four pinned Storybook Default PNGs are not these recipes. No Cargo or browser checks were run by this assignment.

### Open parent gate

- **Storybook raster comparison:** The four upstream `core-center--default` Neutral/Probe light/dark PNGs were previously verified against the pinned Git blobs and visual manifest; all are 1024 × 768. Capture the existing Rust `#center-story-default` fixture in isolation with the upstream viewport, framing, typography, theme and color mode. Probe capture is blocked on an equivalent test theme with matching token and component overrides and typography; Neutral dark mode is not a substitute.
- **Manual screen-reader verification:** With the rendered showcase and a screen reader, verify caller reading order, absence of an extra Center landmark or Tab stop, and spoken names Bold, Italic, Underline, List, Link, and Image. No manual AT check was run in this follow-up.
