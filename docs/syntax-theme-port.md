# SyntaxTheme port notes

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/theme/SyntaxTheme.doc.mjs`, `theme/syntax/{SyntaxTheme.tsx,defineSyntaxTheme.ts,presets.ts}`, the Theme syntax-token resolution, and the four `packages/cli/assets/templates/blocks/components/SyntaxTheme/` templates and their `.doc.mjs` files.

## Implemented

- **SyntaxTheme:01:** `ThemeName::with_syntax` supplies theme-wide defaults for the existing stylesheet-backed `Theme`; no regional wrapper is created. `SyntaxTheme` overrides the inherited variables for a region. Code Block's existing `CodeBlockOptions::syntax_theme` is the single-block shorthand; it already wraps only that block in `SyntaxTheme`.
- **SyntaxTheme:02:** `SyntaxThemePreset` includes the ten documented palettes: One Dark Pro (`oneDarkPro`), Dracula (`dracula`), Monokai (`monokai`), Nord (`nord`), Tokyo Night (`tokyoNight`), Catppuccin Mocha (`catppuccinMocha`), GitHub Light (`githubLight`), GitHub Dark (`githubDark`), Solarized Light (`solarizedLight`), and One Light (`oneLight`). The colors come from the pinned preset table. The upstream attributions are Binaryify, Zeno Rocha, Wimer Hazenberg / VS Code, Arctic Ice Studio / Sven Greb, enkia, Catppuccin contributors, GitHub Primer, Ethan Schoonover, and GitHub / Atom, respectively (MIT per upstream; GitHub Light and Dark share the Primer attribution).
- **SyntaxTheme:03–04:** `SyntaxThemeDefinition::new` is the Rust constructor for a custom palette. The existing `SyntaxTokenValue` supports fixed color data or a `LightDark` pair resolved by CSS. The fourteen roles, in constructor order, are keyword, string, comment, number, function, type, variable, operator, constant, tag, attribute, property, punctuation, and background. `token` looks up the authored value by semantic name. The five existing diff overrides remain optional. `SyntaxColor::new` checks declaration boundaries; the browser determines if an accepted expression is a valid CSS color.
- **SyntaxTheme:05–08:** The named compact, dark, and light demos now use `CodeBlockWithLanguage` with the pinned source samples. The hook example paints `const` inside an accessible SVG in GitHub Light. `SyntaxThemeDefinition::use_current` subscribes to the nearest regional provider and returns `None` outside a region. It exposes authored token values; paired tokens format as CSS `light-dark()` for DOM/SVG rendering, rather than providing the upstream hook's programmatic mode-resolved values for non-CSS consumers.

## Verification only

- **SyntaxTheme:09:** The pinned English documentation says the tokens were validated against 11 community themes but lists ten presets. This assignment follows the ten names in that documentation and does not infer an eleventh preset. A source comparison confirmed all 140 color values for those ten presets.
- `tests/syntax_theme.rs` covers all ten preset names and representative colors, the mapping of all fourteen roles to CSS, mixed fixed/paired values, nearest-provider lookup and absence outside it, nested diff defaults, and invalid declaration boundaries. `tests/theme.rs` checks that theme-wide syntax is written only on the configured scope without a regional wrapper.
- `tests/syntax_theme.browser.mjs` checks named Code Block preset paint, the SVG keyword's accessible name and fill, and computed precedence for theme-wide, regional, per-block, and sibling code before and after a Light/Dark switch. Rust and browser suites were not run in the queue worktree. Manual comparison with the published catalog for compact sizing, spacing, and dark/light appearance remains open.

## Blocked / outside assigned paths

- The Rust APIs above are reachable through existing exports. Additional standalone exports named `define_theme`, `define_syntax_theme`, and `use_syntax_theme` would require `src/lib.rs`, outside the assignment. The general upstream `defineTheme` builder, CLI output, and root/portal synchronization are not part of this syntax slice.
- Consolidating the expanded preset attributions in the shared notice would require `THIRD_PARTY_NOTICES.md`, outside the assignment; the pinned attributions are recorded above.
