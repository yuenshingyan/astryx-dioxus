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

## Bounded icon-factory follow-up

`ThemeName::with_icon_factories` adds an optional table of pure `IconFactory`
function pointers to the existing Theme definition. Matching nearest-provider
artwork precedes global/builtin icons, explicit empty output remains empty, and
same-name provider identities are isolated. Factory requests use the resolved
size with variant None. The method validates keys and retains ThemeName's
Send/Sync/Debug/Eq contracts. It does not implement node/closure-valued entries,
root registry synchronization, inherited theme definitions, variants or slots.
No Theme parent/detail closure is credited by the row-status work. See the
[row-status scope and verification limits](use-table-row-status-port.md).

## Explicit registry and root-artwork follow-up

The theme-owned `register_theme`, `get_registered_theme` and
`get_registered_themes` APIs now support explicit, server-safe named definitions
and detached snapshots. `useIcon`/named `Icon` consult the registered document-root
definition only without a provider, through the existing shared root-name store.
Registration does not automatically register builders/providers, update the DOM,
mutate mounted provider identity or notify renderers. Provider-to-registry
registration remains explicit. Root attribute synchronization is implemented
separately below. Broader registry/Theme gates remain open. See the
[useIcon scope](use-icon-port.md); no Theme checkbox is advanced here.

## Bounded root lifecycle

The root `Theme` now synchronizes `data-astryx-theme` and `data-theme` on `<html>`.
System mode removes `data-theme`. Nested providers leave `<html>` unchanged.
Updates clean up the previous synchronization, and removal deletes the synchronized
attributes rather than restoring host values. This preserves upstream's lack of
arbitration between independent root providers.

At the pinned revision, `motionKnobs.ts` exposes only tempo and character and
always resolves reduced motion to `system`. No new motion setting is added.
Root synchronization clears stale `data-astryx-reduced-motion` marks and the
`--_astryx-reduced-motion` inline property, including on cleanup. Wrapper motion
marks remain absent for public settings.

`examples/theme_root.rs` covers mounting, root name/mode changes, nested providers,
and removal. `tests/theme_root_sync.browser.mjs` checks that lifecycle against the
compiled Rust component, including outside-provider name observation, remounting,
and unrelated host attribute/style preservation. This does not implement root
stylesheet defaults, automatic registry registration, runtime stylesheet injection,
reader-text-size synchronization, or full Theme migration.

## Assignment coverage

- Implemented: runtime and ahead-of-time token declarations (Theme:02, 04), CSS motion tokens (Theme:03), Ocean (Theme:05), Apply (Theme:06), Nested (Theme:07), Distinct (Theme:08), and state-driven Switch Themes (Theme:09). The Distinct example reuses the existing shared card content and scheme switch.
- Implemented: [`ThemeName::use_theme`](use-theme-port.md) resolves pinned default tokens and runtime overrides for the effective scheme. The SVG chart uses concrete data-visualization colors. `ThemeName::use_theme_name` reads the active provider name or falls back to the document root (Theme:10–11; see [useThemeName](use-theme-name-port.md)).
- Verification-only: existing forced and default System wrapper behavior (Theme:01), built-in stylesheet themes, and syntax scope behavior were retained. The browser test supplies the page scheme and checks host override, preference changes, and the nested System reset. It also checks layout neutrality, static and runtime inheritance, isolation, state-driven selection, fixed radius, and the SVG and name readouts. Rust cases cover static vs. runtime output, declaration validation, forced-mode token and name resolution, and motion tempo, easing and precedence.
- Blocked/shared integration: `assets/styles/theme/tokens.css` needs a root `color-scheme: light dark` default for reader preference without host configuration. Named Rust type re-exports belong in `src/lib.rs`. The upstream `astryx theme build` JS/TypeScript artifact pipeline is not part of this Rust project; `token_css()` covers token CSS only. Root attribute synchronization now has the bounded lifecycle above. Portal token/style inheritance, generated component rules, and motion behavior beyond the emitted CSS tokens remain open.
- Focused verification: `theme` and `theme_closure` Rust tests, the root lifecycle browser test, and both existing Theme browser suites passed during the root-lifecycle follow-up. Full pinned visual comparison of all six named examples, narrow layouts, device/AT checks, hydration, and broader consuming-component motion verification remain open. Historical queue handoffs below retain their original verification limits.

## Theme-closure-01 verification handoff

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding tests. That saved tip changes queue
verification scripts, not Theme; its Theme implementation is already present.
Re-read upstream `Theme.tsx`, `Theme.doc.mjs`, `defineTheme.ts`,
`motionKnobs.ts`, and `themeMotion.ts` at the pinned revision above.
No production changes were necessary for the contracts exercised here.

- `tests/theme_closure.rs`: `system_is_default_and_only_forced_modes_emit_scheme_attributes`
  asserts the default enum, both forced attributes/schemes, and nested System
  resets under both forcing modes. Existing `theme` browser assertions check
  preference changes and host-root overrides with an explicitly configured root.
- `every_documented_token_family_accepts_custom_values_and_static_css_matches_runtime`
  asserts exact custom accent/surface/body/primary/secondary token tuples, fixed
  radius/spacing and an application-owned name. It compares generated static
  declarations with SSR runtime declarations, checks static rendering has no
  inline declarations, and renders identical children in both distributions.
  Existing `theme` Rust/browser suites check nearest-provider resolution and
  different theme objects around shared child content.
- `all_motion_characters_accept_continuous_tempo_and_preserve_exit_easing`
  checks all three characters across six tempos (including 0.89, 1.123 and 1.17),
  exact rounded durations, tempo metadata, entrance/move easing, unchanged exit
  easing and clamped out-of-range values.

Local checks: direct `rustfmt --edition 2024 tests/theme_closure.rs`,
`node --check tests/theme.browser.mjs`, and `git diff --check` passed.
Cargo and browser execution were intentionally not run; coordinator must run
`theme`, `theme_closure` Rust integration suites and the existing `theme` browser
suite. These are contract tests, not screenshot comparisons. No pinned visual
parity, manual device checks or spoken-output checks are claimed.

Remaining prerequisites for full assigned closure: a coordinator-owned change to
shared root CSS giving an unconfigured page `color-scheme: light dark`
(Theme:01); and approval of the Rust ahead-of-time `token_css()` adaptation in
place of the upstream `astryx theme build` built-object/component-CSS pipeline,
or provision of that pipeline (Theme:02). Root/portal synchronization remains
outside the current subtree-only provider contract. The allowed file scope
cannot resolve the shared root-CSS gap. Any visual-parity claim additionally
requires reproducible pinned-upstream captures and executable image comparisons;
none are supplied by this change.

## Media surface overrides

With a stylesheet-backed `ThemeName`, author the equivalent of `onDark` and `onLight` in the theme stylesheet. Scope the rules to the theme's `[data-astryx-theme="name"]` and match `.astryx-media-theme[data-astryx-media="dark"]` or `"light"`. Declare token overrides on those wrappers so children inherit them. Target component classes inside the matching surface for side-specific styling, or under the theme alone for styling shared with the ambient theme. Load the rules alongside the core stylesheet. If surfaces or themes nest, use appropriate scope limits for your component rules so that an outer surface rule does not also target controls in the nested one.

`MediaTheme` has no background of its own; the painted surface belongs to the caller. `ThemeMode::Dark` and `ThemeMode::System` still control the ambient scheme, independently of a local media surface. See `examples/showcase/media_theme.rs` for both sides and [the MediaTheme checkpoint](media-theme-port.md) for the separate image-sampling and theme-generation limits.

## Theme-closure-05 verification handoff

Reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md`; the saved commit changes verification scripts, not
Theme. Inspected current provider/showcase and pinned upstream implementation,
Usage docs and Apply/Nested/Distinct templates. Unmodified references and their
original paths are in `tests/fixtures/theme-closure/`. No production changes.

- `theme_closure` Rust: added
  `ocean_usage_emits_exact_pairs_and_one_fixed_radius_under_an_application_owned_name`
  (exact full CSS equality for all three pairs and fixed radius, using both
  ocean and an arbitrary name; a name-only ocean supplies no built-in tokens)
  and `showcase_renders_apply_nested_and_distinct_with_shared_child_content`
  (actual showcase SSR headings, two Distinct providers, repeated badge/copy).
- `theme_closure` browser: light → dark → light checks all Ocean colors and
  invariant radius, static Apply descendant token inheritance, nested Forest
  override with unchanged Warm sibling, and Distinct colors/radii plus equal
  shared text and action variants/states. Headings intentionally differ, as in
  upstream. Existing executable `theme` Rust/browser suites remain declared.

Local checks: direct rustfmt, Node syntax checks for both Theme browser suites,
and `git diff --check`. Cargo, Chrome and background services were not run, per
assignment; coordinator must execute the declared suites. These assertions do
not prove appearance parity. No device or spoken-output checks are claimed.

BLOCKED: pinned appearance requires reproducible upstream Apply/Nested/Distinct
captures in both schemes and an executable image comparison against port output
with matching renderer, viewport/DPR and fonts. No such captures were supplied
or produced. The simplified showcase also omits upstream Section/Stack and
Heading/Text composition; behavioral coverage is not template visual closure.
Parent closure remains coordinator-owned.

## Theme-closure-09 verification handoff

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue verifier
changes only), recovery notes, existing provider/hooks/showcase and tests, and
the pinned Switch Themes, Token Values and Active theme source/docs. Unmodified
copies of those six upstream files are now in `tests/fixtures/theme-closure/`.
The assigned behaviors already exist; production code is unchanged.

- `theme_closure` Rust adds
  `showcase_switcher_starts_with_warm_object_and_hooks_render_concrete_values`:
  actual showcase SSR has Warm/Forest options, only the Warm provider, 20px
  radius, Warm preview and Save changes; the chart contains two concrete blue
  fills, neutral and text fills plus its accessible label; Active theme renders
  harbor inside its provider, not the fallback.
- `theme_closure` browser extends existing checks with Warm → Forest → Warm in
  light → dark → light. It waits for provider identity and heading updates,
  asserts the selected value, exact text colors and 20px/8px radii, and preserves
  the action label. Each state also asserts all four concrete SVG fill values
  and the harbor readout despite a conflicting root name and sibling selection.
  Existing executable `theme` Rust/browser suites cover nearest-provider values,
  switcher state and scheme changes as well.

Local checks passed: direct `rustfmt --edition 2024 tests/theme_closure.rs`,
Node syntax checks for both Theme browser suites, JSON parsing and
`git diff --check`. Cargo, Chrome and services were not run, per assignment;
the coordinator must execute declared `theme` and `theme_closure` suites.
No manual-device or spoken-output results are claimed.

BLOCKED for pinned appearance of Theme:09–11: reproducible upstream captures of
all three templates in both schemes, with renderer/version, viewport/DPR, fonts
and capture recipe, plus an executable image comparison of matching port output
are missing. The current native select/simplified composition differs from the
upstream Selector/Section/Stack composition. The chart deliberately uses data
series/neutral tokens rather than upstream accent/muted tokens (see useTheme
notes); behavior assertions do not approve or conceal that appearance difference.
The separate `use_theme_closure` bar raster comparison covers the adapted bars,
not these complete pinned templates. No visual parity or parent closure claimed.

### Theme-closure-05 integration repair

The coordinator's integration log reports both Rust suites passing and the
existing `theme` browser suite passing. `theme_closure` failed when its helper
indexed `CSSStyleDeclaration` with `--color-text-primary`, yielding undefined
before the inheritance assertion. The helper now uses `getPropertyValue()` for
custom properties and retains indexed access for ordinary camel-case properties.
No production code or behavioral assertions changed.

Local repair checks passed: `node --check tests/theme_closure.browser.mjs`, a
Node VM probe executing the actual helper against a CSSStyleDeclaration-shaped
stub (exact custom-property value, ordinary color and radius assertions), and
`git diff --check`. This probe verifies accessor selection, not browser CSS
resolution. Cargo and Chrome were not run; coordinator must rerun the declared
suites. The pinned-appearance blocker above is unchanged.
