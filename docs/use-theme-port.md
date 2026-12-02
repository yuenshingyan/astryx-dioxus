# useTheme

Pinned source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/theme/{useTheme.ts,useTheme.doc.mjs,tokens.ts,tokenReferences.ts}`,
and the CLI `Theme/useThemeHookUsage.tsx` example. The `useTheme` queue record
at `f8e2af30` has exit code 143 and no saved patch. Its tree already contains
Theme's scoped hook; this follow-up retains nearest-provider selection and the
existing forced/System scheme rules.

`ThemeName::use_theme()` needs no arguments. It returns the nearest provider's
open name, or `default` with no provider, and reports only Light or Dark. Until
browser scheme resolution (including SSR), System uses Light. A nested System
scope under a forced provider resolves against system preference, not that
provider's forced mode. The existing `Option` return type is retained, but now
contains a theme even without a provider. For identity only, use the distinct
[`use_theme_name()`](use-theme-name-port.md) contract instead.

`token("--color-data-categorical-blue")` and `tokens()` use the same map. The
map starts with pinned Astryx core, syntax and data defaults, then applies the
active Rust theme's motion and explicit token declarations. It selects mode
branches, follows `var()` references and fallbacks, and evaluates supported
sRGB `color-mix()` calls. Rust retains `None` for an unknown token. The map
keeps its identity across unrelated renders and is replaced when the effective
mode or theme changes.

For ordinary styling, prefer CSS custom properties such as
`color: var(--color-text-primary)` (or StyleX tokens in upstream Astryx). The
browser can then apply the local cascade, including `MediaTheme` surface
styles and external stylesheet overrides. The hook reads ambient Theme mode
and Rust theme definitions, not the computed CSS at the consumer's element.
A stylesheet-only `ThemeName` contributes its name and scheme but no
programmatic overrides. The hook does not replay upstream `defineTheme`
generation (such as generated status roles or local build-time tokens) or
read registered JS/built themes. Supply precomputed overrides in the Rust
definition if a programmatic consumer needs them.

Outside Dioxus components, use the same server-safe resolver with an explicit
mode, equivalent to upstream `resolveThemeTokens(theme, {mode})`:

```rust
use astryx_dioxus::{ResolvedThemeMode, resolve_theme_tokens};

let tokens = resolve_theme_tokens(None, ResolvedThemeMode::Dark);
let text_color = tokens.get("--color-text-primary");
```

Pass `Some(&theme)` to include a Rust theme's overrides, or `None` for the
pinned defaults. The standalone function does not resolve System mode or
consult the CSS cascade.

For a series, read `--color-data-categorical-blue` and pass the resulting
string to SVG `fill`, canvas `fillStyle`, a Vega color range, a D3 scale, or a
map/chart layer's paint configuration. Use a series token rather than the UI
accent. The showcase uses categorical blue and mode-sensitive data neutral in
actual SVG attributes.

## Reproduction

- `use_theme_closure` (Rust) compares both full defaults maps via sorted
  key/value fingerprints. Regenerate the expected fingerprints with
  `node tests/fixtures/use-theme-closure/capture-defaults.mjs /path/to/astryx`,
  using an upstream checkout containing the pinned Git object. A re-rendering
  probe also checks override precedence, CSS reference and color resolution,
  and the map identity transitions. The standalone test compares the full
  light-mode map with the hook inside a dark `MediaTheme` under a light
  provider, and checks branch selection, reference resolution, and defaults
  with no theme outside the component.
- `use_theme_closure` (browser) checks the cascade boundary: ordinary text
  styled with `var(--color-text-primary)` follows a local stylesheet override
  while the chart's hook-resolved SVG text fill stays unchanged. This is a
  computed-style behavior check, not a visual parity comparison. The suite
  also tests default/provider mode readouts and compares every RGBA channel
  of the live SVG bars against independently
  rasterized reference bars, in light and dark. It also passes the live colors
  to Canvas 2D `fillStyle` and compares the swatches with reference pixels.
  The offline reference combines
  the pinned example's bar geometry and third-bar opacity with the pinned
  data-viz palette. It is not a comparison of the original accent-colored card,
  card layout, or glyphs. `theme` (browser) separately checks the chart's label,
  concrete fill attributes, and host and nested System scheme behavior.

The coordinator runs the Cargo and browser suites; neither was run here.
