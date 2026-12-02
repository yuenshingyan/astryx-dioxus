# useIcon port notes

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Icon/useIcon.ts`, `Icon/useIcon.doc.mjs`, `Icon/Icon.doc.mjs`, `Icon/defaultIcons.tsx`, `Icon/globalIconRegistry.tsx`, `theme/useTheme.ts`, `theme/themeRegistry.ts`, and the `Icon/useIconHookUsage` template. Also inspected the saved Icon and Theme changes in `222bc1cc`.

## Implementation

- `src/icon/use_icon.rs` exposes `use_icon(name: &str) -> Element` using the same named resolver as `Icon`, without the component's wrapper. It always requests medium artwork with no variant, regardless of the surrounding icon size. Use `Icon { icon: name, ... }` for explicit sizing, color, or accessible labeling.
- The raw-glyph showcase sample pairs a decorative semantic success glyph with text and contrasts it with a standalone labeled `Icon`. It is not the upstream **useIcon — Status Row** example.

## Verification-only items

- **useIcon:01–02,03 (global/default),04:** The 29 built-in glyphs, open keys, global override precedence, medium-size requests, and terminal empty outputs reuse the existing icon registry and SVGs. No artwork or registration behavior was replaced.
- `tests/use_icon.rs` checks all 29 names, raw decorative SVG output, `richtext:bold` and arbitrary extension keys, missing keys, built-in success before registration and its registered replacement after registration, and warning suppression (same SSR output as `VNode::empty()`). It checks medium hook requests versus explicitly large labeled `Icon` requests.
- `tests/use_icon.browser.mjs` checks computed square size and inherited paint at 18px and 30px and checks a standalone `Icon`'s size and labeling attributes. It also replays `solidSvgProps` and `defaultIcons.success` from pinned `packages/core/src/Icon/defaultIcons.tsx` (blob `8bd4b70b6a505e3ace376cce5db8adc17477364b`). It captures that reference SVG in a stylesheet-isolated shadow root and the mounted showcase glyph in the same 40×40px frame, with identical inherited font size and color. It requires nonblank reference captures and exact RGBA equality at both sizes. This comparison covers the fallback success glyph, not the theme-overridden Status Row.
- Rust execution and browser capture/comparison are deferred to the coordinator. No physical device or screen-reader checks were performed.

## Blocked items

- **useIcon:03 (Theme and document root),05 (theme-aware pattern):** `ThemeName::use_theme_name()` now follows `html[data-astryx-theme]`, but it supplies only a name. `ThemeName` still has no icon entries, and there is no registry of theme definitions by name. Saved `222bc1cc` has provider-only icon overrides but no document-root fallback and predates the current Theme context. Completion requires approval to extend the allowed scope to `src/theme/component.rs` (theme definitions with icon entries), `src/theme/mod.rs` (module wiring), `src/theme/theme_registry.rs` (registry keyed by theme name), and `src/theme/use_theme.rs` (nearest definition, otherwise registered root definition), or for the coordinator to supply those Theme-owned APIs. No Theme paths were changed.
- **useIcon — Status Row** and its browser comparison of current-theme versus overridden success, warning, and error glyphs remain open until the Theme integration is available. Nested-provider precedence, root-name changes, and fallback from missing theme entries still need regression coverage.
