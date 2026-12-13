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

## Closure follow-up: SyntaxTheme-closure-01

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding coverage. The syntax implementation,
existing Rust/browser tests, and recovery notes are unchanged from that saved
baseline. No production implementation changes were needed for requirements
01–04. Re-read the four pinned source files listed above; upstream has twelve
preset exports, but this assignment explicitly requests the ten named in the
English documentation, not the two additional exports.

- `all_documented_preset_roles_match_the_pinned_upstream_table` in
  `tests/syntax_theme_closure.rs` asserts each preset's name, every role's authored
  color, and every rendered CSS declaration (140 values). The independent expected
  table was compared with the downloaded pinned `presets.ts` using Python: all
  140 entries match. This is a source-data comparison, not visual evidence.
- `every_role_preserves_fixed_and_paired_custom_data` asserts all fourteen roles
  accept both variants, preserve caller-owned `var()`/`oklch()` expressions and
  typed values, serialize pairs as `light-dark()`, and render supplied children.
- `tests/syntax_theme_closure.browser.mjs` uses the added custom-token showcase
  fixture. It asserts the role, child text, provider name, and computed inherited
  color of all 28 children through Light → Dark → Light. Every paired role changes
  and every fixed role stays fixed. The existing `syntax_theme` browser suite
  covers theme-wide/regional/single-block/sibling precedence in both schemes;
  the existing `theme` Rust suite asserts no regional wrapper for theme defaults.

Checks run here: direct `rustfmt --edition 2024` on the changed Rust files,
`node --check` on both syntax browser suites, `git diff --check`, and the pinned
140-value reference-table comparison. Cargo and browser execution are deliberately
unrun under the coordinator's instructions; no device or spoken-output checks
were performed.

**BLOCKED (pinned appearance evidence):** no reproducible upstream screenshot
captures or pixel-comparison baseline for these syntax fixtures were supplied.
Closure of appearance requires captures rendered from the pinned upstream source
with recorded scheme, viewport, font and browser settings, plus an executable
image comparison against matching Rust captures. Existing computed-color/DOM
assertions and the source-data comparison do not establish visual parity. Chrome
was not started, and this follow-up does not close parent visual verification.

## Closure follow-up: SyntaxTheme-closure-05

Reviewed `AGENTS.md`, the saved baseline at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, and all four
pinned template `.tsx` / `.doc.mjs` pairs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, plus upstream `SyntaxTheme.tsx`.
The assigned examples already exist; no production changes were needed.
The baseline-to-current showcase difference is the earlier closure-01 custom-token
fixture, unrelated to these four examples.

Extended the existing executable `syntax_theme.browser` suite with explicit
assertions for the four documentation headings, exact TSX source lines and
headers for each preset, compact 360px/100% sizing declarations and label,
and the hook consumer's GitHub Light ancestor, SVG dimensions, text coordinates,
LTR direction and 24px font. Existing assertions compare all three computed
backgrounds/keyword variables and the hook's `const`, authored fill and computed
fill. The existing Rust `syntax_theme` suite verifies the preset names/colors and
nearest-provider hook lookup without sibling leakage. These are behavioral and
source-contract assertions, **not image comparisons**.

Checks run: `node --check tests/syntax_theme.browser.mjs`, `git diff --check`,
and JSON parsing of the closure evidence. Cargo and browser execution are unrun
as instructed and are delegated to the coordinator. No manual device or spoken
output checks were performed.

**BLOCKED (SyntaxTheme:05–08 pinned appearance):** reproducible reference captures
of the four pinned upstream templates are absent. The prerequisite is actual
upstream captures with recorded viewport, scheme, browser, fonts and capture
procedure, and matching Rust captures compared by an executable image-comparison
test. No placeholder baseline or self-comparison was added. DOM, authored sizing
and computed-color checks do not close visual parity; parent closure remains
with the coordinator.

### Integration repair

The coordinator's integration log at `7e835b80` reports all five `syntax_theme`
Rust tests passing, then the browser source-content assertion failing because it
inserted extra newlines between `.astryx-code-block__source` spans. Inspection of
`src/code_block/component.rs` confirms each span already contains its original
line separator. The assertion now concatenates spans with an empty separator,
so the exact pinned source comparison retains whitespace rather than normalizing
or discarding it. No production code changed.

Repair checks: `node --check tests/syntax_theme.browser.mjs`, a Node assertion
using the test's actual extraction expression with newline-bearing source spans,
and `git diff --check`. Cargo and browser execution remain delegated to the
coordinator; no Chrome or background service was started. The missing upstream
image references and visual-comparison blocker above are unchanged.

## Closure follow-up: SyntaxTheme-closure-09

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, and the saved syntax notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before making changes. Re-read
`packages/core/src/theme/SyntaxTheme.doc.mjs` directly from upstream commit
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Both its English and dense usage
text say “validated against 11 community themes” but explicitly enumerate only
`oneDarkPro, dracula, monokai, nord, tokyoNight, catppuccinMocha, githubLight, githubDark, solarizedLight, oneLight`.
The validation count is not a preset inventory. No unnamed eleventh preset is
inferred, and the existing ten-variant `SyntaxThemePreset` requires no change.

Added `validation_count_does_not_infer_an_eleventh_documented_preset` to the
existing executable Rust suite `syntax_theme_closure`. It checks the notes retain
the 11-versus-ten qualification, compares the exact ten-name list with the pinned
English list, checks every name appears in the documented inventory, and uses an
exhaustive enum match without a wildcard so an extra variant requires review.
Existing `all_documented_preset_roles_match_the_pinned_upstream_table` compares
all fourteen colors for each of those ten presets. Production code is unchanged.

Checks: direct `rustfmt --edition 2024 --check`, JSON parsing, pinned upstream
English/dense list comparison, and `git diff --check`. Cargo and browser suites
are unrun as instructed and delegated to the coordinator. Requirement 09 is a
documentation/inventory contract, not pinned appearance; no visual parity,
manual device testing, or spoken-output claim is made. The earlier appearance
blockers are unchanged and parent closure remains with the coordinator.

## Blocked / outside assigned paths

- The Rust APIs above are reachable through existing exports. Additional standalone exports named `define_theme`, `define_syntax_theme`, and `use_syntax_theme` would require `src/lib.rs`, outside the assignment. The general upstream `defineTheme` builder, CLI output, and root/portal synchronization are not part of this syntax slice.
- Consolidating the expanded preset attributions in the shared notice would require `THIRD_PARTY_NOTICES.md`, outside the assignment; the pinned attributions are recorded above.
