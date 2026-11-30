# Theme

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/theme/{Theme.tsx,Theme.doc.mjs,defineTheme.ts,useTheme.ts,motionKnobs.ts,themeMotion.ts,tokens.stylex.ts}` and the six `packages/cli/assets/templates/blocks/components/Theme/` examples.

## Usage

`Theme` is a `display: contents` wrapper. Place it around the app tree to theme that tree, or around a region to theme just that subtree. Light and Dark force a scheme. The existing System default inherits the surrounding scheme, so `:root { color-scheme: light dark; }` follows the reader and a host's single-scheme root overrides it. As upstream, a System scope directly below a forcing Theme resets to the reader preference instead.

For a static production theme, upstream's `astryx theme build` produces a built theme object and CSS; load the CSS for first paint and SSR. In this port, an application can emit token CSS ahead of time with `ThemeName::token_css()`, load that CSS with the core CSS, and use `ThemeName::new` with the generated rule's name. For prototyping or state-driven themes, `ThemeName::define_theme` supplies custom properties on the provider at render time, including SSR. It does not inject a global stylesheet. Fixed strings work for properties such as radius and spacing; `[light, dark]` is emitted as `light-dark()` for properties that support it, such as color. Names are validated `--`-prefixed custom properties, not a fixed palette.

```rust
let ocean = ThemeName::define_theme(
    "ocean",
    [
        ("--color-accent", ["#0077B6", "#48CAE4"].into()),
        ("--color-background-surface", ["#F0F8FF", "#0A1628"].into()),
        ("--color-text-primary", ["#0A1317", "#FFFFFF"].into()),
        ("--radius-container", "16px".into()),
    ],
)?;
```

`ocean` is example data. `with_motion("expressive".parse()?, 1.17)` sets a character (`crisp`, `standard`, or `expressive`) and a continuous duration multiplier clamped to 0.75–1.5. The character sets entrance and move easing, not exit easing. Explicit tokens override generated tokens. `ThemeName::with_syntax` still writes a `SyntaxThemeDefinition` to the same scope; a closer `SyntaxTheme` or per-block override takes precedence. See [SyntaxTheme port notes](syntax-theme-port.md).

## Assignment coverage

- Implemented: runtime and ahead-of-time token declarations (Theme:02, 04), CSS motion tokens (Theme:03), Ocean (Theme:05), Apply (Theme:06), Nested (Theme:07), Distinct (Theme:08), and state-driven Switch Themes (Theme:09). The Distinct example reuses the existing shared card content and scheme switch.
- Implemented: `ThemeName::use_theme` selects a provider's literal token values for the effective scheme and renders them into SVG. `ThemeName::use_theme_name` reads the active provider name or falls back to the document root (Theme:10–11; see [useThemeName](use-theme-name-port.md)). The token hook does not evaluate CSS references, read stylesheet-only defaults, or fall back to the document root.
- Verification-only: existing forced and default System wrapper behavior (Theme:01), built-in stylesheet themes, and syntax scope behavior were retained. The browser test supplies the page scheme and checks host override, preference changes, and the nested System reset. It also checks layout neutrality, static and runtime inheritance, isolation, state-driven selection, fixed radius, and the SVG and name readouts. Rust cases cover static vs. runtime output, declaration validation, forced-mode token and name resolution, and motion tempo, easing and precedence.
- Blocked/shared integration: `assets/styles/theme/tokens.css` needs a root `color-scheme: light dark` default for reader preference without host configuration. Named Rust type re-exports belong in `src/lib.rs`. The upstream `astryx theme build` JS/TypeScript artifact pipeline is not part of this Rust project; `token_css()` covers token CSS only. Document-root/portal synchronization, generated component rules, and motion behavior beyond the emitted CSS tokens are not ported here.
- Open verification: coordinator still needs to run the focused Rust and browser tests. Visually compare all six named examples against the pinned templates in both schemes, including narrow layouts, keyboard operation of the switcher, and motion in a consuming component with reduced motion on and off. Only targeted Rust formatting, JS syntax checks, and whitespace checks were run in this queue.

## Media surface overrides

With a stylesheet-backed `ThemeName`, author the equivalent of `onDark` and `onLight` in the theme stylesheet. Scope the rules to the theme's `[data-astryx-theme="name"]` and match `.astryx-media-theme[data-astryx-media="dark"]` or `"light"`. Declare token overrides on those wrappers so children inherit them. Target component classes inside the matching surface for side-specific styling, or under the theme alone for styling shared with the ambient theme. Load the rules alongside the core stylesheet. If surfaces or themes nest, use appropriate scope limits for your component rules so that an outer surface rule does not also target controls in the nested one.

`MediaTheme` has no background of its own; the painted surface belongs to the caller. `ThemeMode::Dark` and `ThemeMode::System` still control the ambient scheme, independently of a local media surface. See `examples/showcase/media_theme.rs` for both sides and [the MediaTheme checkpoint](media-theme-port.md) for the separate image-sampling and theme-generation limits.
