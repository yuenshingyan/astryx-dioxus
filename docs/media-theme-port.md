# MediaTheme checkpoint

Source audit: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `theme/MediaTheme.tsx`, `theme/MediaTheme.doc.mjs`, `hooks/useAutoMediaMode.ts`, `hooks/mediaSide.ts`, `hooks/useImageMode.ts`, `theme/onMediaTokens.ts`, `theme/generateThemeRules.ts`, and the three MediaTheme catalog templates and their metadata.

## Implemented in this follow-up

- **06–08:** Named `MediaThemeImageOverlay`, `MediaThemeLightScrim`, and `MediaThemeShowcase` in the existing showcase section, with the catalog titles and pinned offline images. Kept the existing dark gradient and light scrim; restored the Media Overlay's decorative info icon and horizontal title/badge row. The icon uses the Rust library's built-in info glyph.
- **05 (stylesheet-backed themes):** Added a demonstration of the existing `onDark`/`onLight` styling equivalent: CSS scoped to a `ThemeName` targets each media side, overrides its inherited text token and ghost button border, and retains a shared theme radius. The examples force opposite ambient `ThemeMode`s to show that inversion is local. See [Theme](theme-port.md#media-surface-overrides) for the stylesheet contract.

## Existing behavior — verification only

- **01–02:** Required dark/light/auto/off mode and auto-only dark (default) or light fallback are already implemented. The expanded SSR cases assert both auto fallbacks and that explicit modes ignore them. The browser case now covers an explicit light fallback on an unknown gradient and on a real image, including recovery to measured mode when the backdrop becomes a solid color.
- **03:** The existing browser hook measures the parent rather than the wrapper, composites translucent CSS backgrounds over an opaque ancestor, leaves ambient colors alone at 3:1 or better, and otherwise picks the more readable on-color. The browser case exercises both sides of the threshold on the same white backdrop, and checks a dark backdrop selects light ink. The 3:1 threshold selects a context; it is not an accessibility certification.
- **04–05:** The wrapper already uses `display: contents`, paints no background, and sets local tokens and `color-scheme`. The browser case checks transparency, wrapper/child identity and the retained input value, child token inheritance, component overrides, and that the document's theme attribute does not change.

The coordinator's focused SSR tests passed. Its browser run found that the Media Overlay's Primary action was using Button's default secondary variant. The example now selects Primary explicitly, and the browser test checks each named action's rendered variant. The browser repair still needs the coordinator's rerun:

```sh
cargo test --locked --test media_theme
SHOWCASE_URL=http://127.0.0.1:8147 node tests/media_theme.browser.mjs
```

Published screenshot comparisons, keyboard/focus visibility over the images, manual assistive-technology checks, other browser engines, and visual confirmation of the first client frame remain open. The checklist remains open.

## Closure assignment MediaTheme-closure-01

Reviewed the saved Git tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before extending coverage. Re-read the pinned
`packages/core/src/theme/MediaTheme.tsx`, `MediaTheme.doc.mjs`,
`hooks/useAutoMediaMode.ts`, `hooks/mediaSide.ts`, `hooks/useImageMode.ts`, and
`theme/onMediaTokens.ts`. No production changes were necessary for modes,
fallback attributes, automatic CSS-backdrop contrast, or stable wrapper rendering.

- `explicit_modes_ignore_fallback_and_keep_the_wrapper` now tests every explicit
  mode with **both** fallback values; each case asserts a div, retained child
  markup, and the expected media attribute (absent for Off).
- `media_theme.browser` additionally checks the default dark fallback on an image
  and recovery after removing it, custom on-colors selecting either side, the
  dark tie-break, and Off restoring ambient color/token/scheme while the caller's
  white background remains painted. Existing threshold, light fallback, local
  token/scheme, and actual DOM identity/input-value assertions are retained.
- Executed here: direct `rustfmt --edition 2024 tests/media_theme.rs`,
  `node --check tests/media_theme.browser.mjs`, and `git diff --check`.
  Cargo and browser execution are intentionally deferred to the coordinator.
  Declared executable suites: `media_theme` (Rust and browser).

SSR assertions verify initial rendered fallback attributes, **not** the first
painted client frame. No reproducible pinned rendered reference captures or
image-comparison harness for these examples were supplied or produced here;
computed-style assertions are behavioral checks, not visual parity evidence.
Pinned appearance needs reference captures at the pinned revision with recorded
viewport, DPR, theme, fonts, and state, plus a reference/port raster comparison
executed by the coordinator. No device or spoken-output checks are claimed.
Image-pixel sampling remains blocked on the separately owned hook port described
below; do not treat this assignment as full parent closure.

## Closure assignment MediaTheme-closure-05

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, current Theme/MediaTheme implementation, and pinned
`476a3153417dbf75c565f7df05b0784e94ddd59e` MediaTheme source/docs/spec,
`onMediaTokens.ts`, `defineTheme.ts`, and all three catalog template sources.
Existing production behavior was retained; no component or stylesheet changed.

- **05:** New Rust suite `media_theme_closure` contains
  `media_children_preserve_the_ambient_theme_and_sibling_in_all_theme_modes`.
  Its six cases assert one unchanged named Theme, the requested local media
  marker, retained Text/ghost Button and ambient sibling, and only the ambient
  forced `data-theme` attribute (none for System). This is SSR markup coverage,
  not CSS inheritance proof. Existing executable browser suite `media_theme`
  already asserts side-specific text/button ink, border widths, shared radius,
  and opposite forced ambient schemes. It now checks child primary-token
  inheritance and button scheme under both emulated reader preferences, plus
  the ambient sibling's unmodified scheme/border/radius/theme name and document
  theme attribute. This verifies the stylesheet-backed equivalent only;
  upstream's structured onDark/onLight token/component authoring is still absent.
- **06–08:** Existing `media_theme` browser assertions cover named headings,
  media scheme/foreground, each action's variant, the Media Overlay icon/Live
  badge/image, and wrapper transparency. Added assertions verify the loaded
  offline images' names and cover fit, caller-owned gradient, light scrim color
  and positioning, and actual first Text color and inherited child tokens in
  both reader preferences. These are behavioral/style assertions, **not** a
  raster comparison or evidence of pinned visual parity.

Executed: direct `rustfmt --edition 2024 tests/media_theme_closure.rs`,
`node --check tests/media_theme.browser.mjs`, and `git diff --check`.
No Cargo, Chrome, background service, device check, or spoken-output check was
run. Coordinator must execute Rust suites `media_theme_closure` and
`media_theme`, and browser suite `media_theme` against the built showcase.

**BLOCKED (pinned appearance 06–08):** Requires reproducible reference captures
of the three pinned upstream templates, recording viewport/DPR, font assets,
ambient theme, media state and image assets, plus an executable raster comparison
against the port at the same settings. No such reference captures/comparison
were available; creating a DOM-only substitute would not close appearance.
**BLOCKED (05 authoring API):** Requires the Theme owner's structured
onDark/onLight token/component override API and CSS generation, or explicit
approval that the documented stylesheet-backed equivalent satisfies the intended
contract. Current behavior tests do not establish that missing authoring API.
Parent closure remains with the coordinator.

### Integration repair

The coordinator's integration run failed in
`media_children_preserve_the_ambient_theme_and_sibling_in_all_theme_modes`
because constructing reactive component props in `rsx!` before `render_element`
entered a Dioxus runtime. The fixture now builds that tree inside
`VirtualDom::new_with_props`, rebuilds it, and calls `dioxus_ssr::render`, matching
the existing Theme tests. All six mode combinations and assertions are retained;
production code is unchanged. Direct rustfmt and whitespace checks were run;
Cargo and browser execution remain deferred to the coordinator. The integration
failure is not claimed resolved by an executed Rust test here.

### Browser selector repair (integration checkpoint `6145c84f`)

The coordinator reported both focused Rust suites passing, then a browser failure
in `caller-owned gradient and light scrim retain loaded offline image backdrops`.
The assertion read each MediaTheme's immediate parent, Section's inner padding
box. Section applies caller styles to its outer `.astryx-section-wrapper` instead.
The test now selects that closest wrapper for both examples, retaining the exact
gradient, absolute positioning, scrim color, offsets and loaded-image assertions.
No production code or expected values changed. Rechecked the pinned upstream
MediaTheme and Image Overlay sources and current Section two-box rendering.

Executed for this repair: `node --check tests/media_theme.browser.mjs`, evidence
JSON parsing, and `git diff --check`. Cargo and Chrome were not run; the
coordinator must rerun `media_theme` browser verification. The reported Rust
passes are coordinator results, not local execution. Appearance and authoring
API prerequisites listed above remain blocked.

## Blocked / separately owned

- **03 (image pixels):** Core MediaTheme is not supposed to sample CSS background images. Upstream's separate `useImageMode` samples a caller-provided image URL, then the caller can pass the resulting side as an explicit mode. There is no Rust port of that hook in this baseline. Adding it would need `src/hooks/use_image_mode.rs`, `src/hooks/mod.rs`, and `src/lib.rs` (all outside this assignment). The MediaTheme fallback for CSS images stays in place; no hook was moved into the theme module.
- **05 (theme generation):** The stylesheet-backed equivalent does not provide the upstream `defineTheme({ onDark, onLight })` authoring and CSS generation API. The general Theme builder remains separate; this queue did not add a parallel runtime CSS generator to MediaTheme.
