# useIcon port notes

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Icon/useIcon.ts`, `Icon/useIcon.doc.mjs`, `Icon/Icon.doc.mjs`, `Icon/defaultIcons.tsx`, `Icon/globalIconRegistry.tsx`, `theme/useTheme.ts`, `theme/themeRegistry.ts`, and the `Icon/useIconHookUsage` template. Also inspected the saved Icon and Theme changes in `222bc1cc`.

## Implementation

- `src/icon/use_icon.rs` exposes `use_icon(name: &str) -> Element` using the same named resolver as `Icon`, without the component's wrapper. It always requests medium artwork with no variant, regardless of the surrounding icon size. Use `Icon { icon: name, ... }` for explicit sizing, color, or accessible labeling.
- For custom status components, the upstream pattern is to call `useIcon('success')`, `useIcon('warning')`, or `useIcon('error')` next to visible status text, rather than importing fixed artwork for that semantic role. The nearest Theme can then change the glyph without changing the custom component. The Rust raw-glyph sample demonstrates the decorative fallback success glyph next to text and a standalone `Icon { icon: "success", size: IconSize::Large, color: "success", label: "Deployment succeeded" }`. It does not demonstrate Theme overrides or reproduce the upstream **useIcon — Status Row**.

## Verification-only items

- **useIcon:01–02,03 (global/default),04:** The 29 built-in glyphs, open keys, global override precedence, medium-size requests, and terminal empty outputs reuse the existing icon registry and SVGs. No artwork or registration behavior was replaced.
- `tests/use_icon.rs` checks all 29 names, raw decorative SVG output, `richtext:bold` and arbitrary extension keys, missing keys, built-in success before registration and its registered replacement after registration, and warning suppression (same SSR output as `VNode::empty()`). It checks medium hook requests versus explicitly large labeled `Icon` requests.
- `tests/use_icon.browser.mjs` checks computed square size and inherited paint at 18px and 30px and checks a standalone `Icon`'s size and labeling attributes. It also replays `solidSvgProps` and `defaultIcons.success` from pinned `packages/core/src/Icon/defaultIcons.tsx` (blob `8bd4b70b6a505e3ace376cce5db8adc17477364b`). It captures that reference SVG in a stylesheet-isolated shadow root and the mounted showcase glyph in the same 40×40px frame, with identical inherited font size and color. It requires nonblank reference captures and exact RGBA equality at both sizes. This comparison covers the fallback success glyph, not the theme-overridden Status Row.
- **useIcon:05 (explicit Icon):** The browser suite also asserts that the named `Icon` paints with the supplied success token rather than inherited text color; Chromium's accessibility tree ignores the raw SVG and exposes only the standalone icon as an image named “Deployment succeeded.” It compares a capture of the styled `Icon` wrapper against the same pinned success SVG at 24px with the controlled success color. This is a glyph comparison, not a full Status Row reference capture.
- Rust execution and browser assertions/comparisons are deferred to the coordinator. No physical device or screen-reader checks were performed.

## Blocked items

- **useIcon:05 (theme-aware pattern) is blocked:** `ThemeName` has no icon entries, and the hook resolves only global entries and defaults. Verifying the documented scoped pattern requires Theme-owned icon entries and an internal accessor for the nearest theme definition. The coordinator must supply these APIs or approve changes to `src/theme/component.rs`, `src/theme/mod.rs`, and `src/theme/use_theme.rs`. Saved `222bc1cc` has provider-only icon overrides but predates the current Theme context. No Theme paths were changed.
- **useIcon:03 (document-root fallback) separately requires** a Theme-owned registry of definitions by name (`src/theme/theme_registry.rs`) and a definition lookup from the root name when there is no provider. `ThemeName::use_theme_name()` follows `html[data-astryx-theme]`, but supplies only a name.
- **useIcon — Status Row** and its browser comparison of current-theme versus overridden success, warning, and error glyphs remain open until the Theme integration is available. Nested-provider precedence, root-name changes, and fallback from missing theme entries still need regression coverage.
