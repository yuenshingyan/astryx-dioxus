# useIcon port notes

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Icon/useIcon.ts`, `Icon/useIcon.doc.mjs`, `Icon/Icon.doc.mjs`, `Icon/defaultIcons.tsx`, `Icon/globalIconRegistry.tsx`, `theme/useTheme.ts`, `theme/themeRegistry.ts`, and the `Icon/useIconHookUsage` template. Also inspected the saved Icon and Theme changes in `222bc1cc`.

## Current bounded row-status follow-up

Provider-local pure function-pointer artwork is now supported through
`ThemeName::with_icon_factories` and the existing nearest Theme context. `Icon`
and `use_icon` share that lookup before global/default artwork; explicit empty
output remains final. Same-name nesting/live replacement and medium versus xsm
requests have focused coverage. This does not add root theme registration,
node/closure-valued entries, inherited variants or component slots, and does not
close useIcon's own requirements. Earlier assignment history below is preserved;
its provider-only blocker is superseded by this bounded repair. See the
[row-status scope](use-table-row-status-port.md).

## Implementation

- `src/icon/use_icon.rs` exposes `use_icon(name: &str) -> Element` using the same named resolver as `Icon`, without the component's wrapper. It always requests medium artwork with no variant, regardless of the surrounding icon size. Use `Icon { icon: name, ... }` for explicit sizing, color, or accessible labeling.
- The raw-glyph showcase sample pairs a decorative semantic success glyph with text and contrasts it with a standalone labeled `Icon`. It is not the upstream **useIcon — Status Row** example.

## Verification-only items

- **useIcon:01–02,03 (global/default),04:** The 29 built-in glyphs, open keys, global override precedence, medium-size requests, and terminal empty outputs reuse the existing icon registry and SVGs. No artwork or registration behavior was replaced.
- `tests/use_icon.rs` checks all 29 names, raw decorative SVG output, `richtext:bold` and arbitrary extension keys, missing keys, semantic overrides, intentional suppression of a built-in, and medium hook requests versus explicitly large labeled `Icon` requests.
- `tests/use_icon.browser.mjs` checks the raw SVG's computed `1em` dimensions and inherited paint under two text styles, and the standalone `Icon` size and labeling attributes. Visual comparison and screen-reader confirmation of the label versus the decorative glyph remain open.
- Focused rustfmt, Node syntax, and diff whitespace checks passed. No Rust build, Rust tests, browser run, or stylesheet regeneration was attempted.

## Blocked items

- **useIcon:03 (Theme and document root),05 (theme-aware pattern):** The current `ThemeName` has no icon entries, there is no registered theme lookup, and the current theme hook does not observe `html[data-astryx-theme]`. The saved work has provider-only icon overrides but no document-root fallback and predates the current Theme code. These changes belong in `src/theme/component.rs` (Theme definition), `src/theme/mod.rs` (internal exports), `src/theme/theme_registry.rs` (new named registry), and `src/theme/use_theme.rs` / `src/theme/use_theme.js` (root theme identity). These paths were not assigned and were not changed.
- **useIcon — Status Row** and its browser comparison of current-theme versus overridden success, warning, and error glyphs remain open until the Theme integration is available. Nested-provider precedence, root-name changes, and fallback from missing theme entries still need regression coverage.
