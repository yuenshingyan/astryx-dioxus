# Heading port checkpoint

**Not marked complete:** Heading-specific implementation and evidence are present,
including the integrated shared Tooltip lifecycle and private demand-loaded
presentation subset. See [presentation verification](tooltip-presentation.md).
No full public Tooltip/Layer port, independently executed upstream appearance
comparison, or full accessibility conformance is claimed.

## Authority and ownership

Source pin: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Cached files were independently checked using Git blob SHA1 against the pinned
`tree.json`, not assumed equivalent to the published catalog.

| Source | Verified blob |
| --- | --- |
| `Heading/Heading.tsx` | `de84c5ad97c8c38ea6377dffed8569d76a5be6f3` |
| `Heading/Heading.test.tsx` | `6f7e32bec2e69afe85ad6bf8a0e4e235b71f8ef4` |
| `Text/Heading.doc.mjs` | `df602a522d83e580004a0ef9778105cd3dd43e47` |
| `Text/text.stylex.ts` | `392fa2ada66c179564cbea02878676b981d138d0` |
| `theme/tokens.stylex.ts` | `ec6ecd40da08501602ad730274d028d79640a1c9` |
| `docs/specs/components/Heading/Heading.spec.md` | `db61bd93786a6554c34db04e4d67444e27e71441` |
| `HeadingShowcase.tsx` | `74398a7fc87acf962528968fad86c0479e2a69ad` |
| `HeadingPageLayout.tsx` | `efcb765c37485e8806f1e9bad9d9360bfddba5c5` |
| `HeadingCardGrid.tsx` | `2038cdf1a2979c30ce6ab39f17c5ada59c46cf93` |
| `HeadingTruncation.tsx` | `1c49489730507e9bee333511eb5e703bd9e8017b` |
| `TextHeadingLevels.tsx` | `cf785c212168099d4ba5fdc1cbf7a43a22cfe714` |

Also verified the pinned neutral theme, reset, theme generator/types, Heading
storybook and theming/public-API architecture records. Heading owns its native
root, level/type, target metadata and composition. It consumes the **exact** Text
measurement/color implementation from `3daab94fa35d9f042b5aac3eeee3bbdb7ed0bfda`
(ancestor `cb9472a272eb9d319a353f3860357a0a307d7704`), existing shared typography
classes and Tooltip bridge. No copied measurement, Tooltip, shared observer,
color policy or new dependency. The file is `src/heading/heading.rs`; `component`
is the Rust module alias already used by other component owners to avoid module
inception, not a moved ownership boundary.

## Complete prop inventory / adapters

| Source | Rust / default |
| --- | --- |
| required `level` | `HeadingLevel::{One,Two,Three,Four,Five,Six}`; `TryFrom<u8>` rejects outside 1–6 |
| required `children` | rich Dioxus `Element`, caller-owned |
| `type` | `heading_type: Option<HeadingType>` unset; `DISPLAY_1/2/3`, validated open `new` |
| `weight` | `Option<TextWeight>` unset; explicit normal/medium/semibold/bold beats display/level |
| `accessibilityLevel` | `accessibility_level: Option<HeadingLevel>` unset; differing value only adds `aria-level` |
| `color` | `TextColor::PRIMARY`; custom names keep primary baseline |
| `display` | `TextDisplay::Block` |
| `maxLines` | `max_lines: u32 = 0`; no JS negative/fractional/NaN values |
| `hasTruncateTooltip` | existing shared convention `has_truncate_tooltip: bool = true`, plus `truncate_tooltip_placement: Option<LayerPlacement>` unset/above; false wins |
| `wordBreak` | `word_break: Option<WordBreak>`; break-all for one line, break-word for multiline; ignored without truncation |
| `textWrap` | `text_wrap: Option<TextWrap>` unset; wrap/nowrap/balance/pretty |
| `justify` | `TextJustify::Start`; no alignment declaration for start, logical center/end otherwise |
| `hasCapsize` | `has_capsize: bool = false`; shared cap-height trim, block display wins over multiline clamp |
| `hasStrikethrough` | `has_strikethrough: bool = false` |
| `className` | `class: String` empty; appended |
| `style`, `xstyle` | native inline `style: String` empty and consumer CSS/classes instead of StyleX values; dynamic clamp appended last |
| `ref` | chained `onmounted: EventHandler<MountedEvent>` reaches same native root, not React attach/detach callback |
| HTML/ARIA/data props | `GlobalAttributes` spread; caller `aria-level` wins over derived value without duplicate SSR attributes |
| DOM events | explicit Dioxus mouse/pointer/capture/focus/key/touch, clipboard/composition/drag/form/select/scroll/wheel, animation/transition, toggle/load/error/media callbacks |

Dioxus's generated native event registry does not expose React capture-suffixed
convenience props, beforeinput, animationcancel or transition-start/run/cancel.
Exact React API parity is not claimed. Reserved generated class/style and
Heading theme/private measurement metadata cannot be replaced through the raw
attribute vector; use their typed props. Arbitrary custom names follow the shared
validated identifier policy rather than introducing a Heading-specific policy.

## Layout, tokens and target

`astryx-heading` reflects `data-level`, `data-color`, optional `data-type` and
`data-weight`. Any visual type preserves h1–h6 semantics; a custom type preserves
the level baseline until consumer CSS paints it. Explicit weight wins. New
Heading-only CSS fills missing level 1/2/5/6 tokens and all six baseline rules,
before existing Text display/weight classes. No shared CSS reorganization or
replacement of Text tokens. Root margin normalization mirrors upstream reset
locally, without adding a global reset. Heading family uses the heading token.

At 16px root the default scales are 24/20/17/14/12/10px with leading
1.3333/1.4/1.4118/1.4286/1.6667/1.6 and semibold weight. Existing neutral theme
h3/h4 bold overrides remain intact. Display scales retain shared 42/35/29px normal
weight defaults. Rem/token overrides and root-font scaling remain responsive;
there is no invented breakpoint, full theme compiler, or iOS Dynamic Type claim.

Unclamped tokens wrap with `break-word` (the existing private container override
can supply `anywhere`). Caller flex children still need `min-width:0`; ordinary
`overflow-wrap:anywhere` alone does not pass through. One-line truncation is block
with ellipsis; multiline uses the clamp box unless capsize forces block. Full rich
content remains in DOM. User style is preserved except the dynamic clamp wins.

## Shared Tooltip boundary and source gaps

Hooks run unconditionally; disabled tooltips pass zero lines to exact shared
measurement, install no measurement controller, and still clip by CSS. Mounted
chaining runs measurement, shared Tooltip registration, then caller. Source-owned
LayerPlacement supplies above/below/start/end. No native title, tab stop or eager
Tooltip layer/description is added by Heading.

The approved shared follow-up adds the description on first interest, keeps the
closed tooltip mounted, gates focus on the actual trigger, and uses completed
touch/pen click to toggle. Heading's browser suite verifies that dismissal closes
the tooltip without removing its description target, and checks logical placement
of the open tooltip in both directions. Heading does not duplicate this behavior.
See [presentation verification](tooltip-presentation.md) for separate module-loading,
native placement/fallback, body typography and exit/reduced-motion evidence and limits.

The source itself records a keyboard reachability gap: a plain truncated Heading
is not focusable, so sighted keyboard users cannot reveal the clipped text. Full
text remains accessible in the DOM. No extra tab stop is silently invented.
Capsize can remove multiline clipping by design. Caller outline overrides can
produce an illogical document hierarchy; callers own content/outline choices.

## Original patterns and offline evidence

`examples/showcase/heading.rs` implements all four Heading templates plus Text's
HeadingLevels pattern, shared by the showcase and isolated `heading_patterns`
preview. The pinned `HeadingCardGrid.tsx` renders a single fixed-width card with
an unclamped title and a two-line description. The preview retains that card for
source comparison and adds the responsive grid described in
`HeadingCardGrid.doc.mjs`: cards reflow to one column when narrow, with one-line
headings and two-line descriptions. Both use the existing Card and its approved
padding correction. The three other Heading templates have their pinned names as
accessible section labels. The original card and truncation frames keep their
300px wide layout when space allows and can shrink at narrow widths. Layout/Stack in the source comparisons are native div
adapters with the original spacing, not public Layout/Stack port claims.
Additional probes cover display types, custom themes, explicit weight, outline,
capsizing, wrap/decoration, placement, disabled measurement, native events,
reactive clamp and uncontrolled descendants.

`tests/fixtures/heading-source-reference.html` independently reconstructs the five
pinned patterns from StyleX/default tokens. The browser compares all 18 heading
roots in light/dark for text, native tag, root width/height, size/leading/weight,
family/color/display/wrap/ellipsis/clamp. Figtree is bundled locally and explicitly
set as the preview heading font. This is a **source-derived fixture**, not an
independently executed React/StyleX build, screenshot-perfect upstream proof, or
proof the live catalog equals the pin.

## Verification

Run from project root with `CARGO_INCREMENTAL=0`; shared Cargo target is practical:

```sh
cargo fmt --check
cargo check --locked --lib --no-default-features
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --example showcase --target wasm32-unknown-unknown
cargo check --locked --example heading_patterns --target wasm32-unknown-unknown
```

Serve only your own preview on 8086 (`dx serve --example heading_patterns --web
--port 8086 --open false`) and serialize isolated CDP targets:

```sh
python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/heading.browser.mjs
node tests/heading.contrast.mjs
```

Focused SSR: levels/validation, built-in/custom type/color baselines, weight,
outline overrides across all 36 native/outline level pairs, raw caller precedence,
clamp/inline style precedence, shared layout treatments, all placements, rich
content and native passthrough. The typed and caller-provided `aria-level` now
share one Dioxus attribute slot: removing the caller value restores the typed
value on the same native root instead of deleting it after the update. The
mutation regression covers switching in both directions and clearing the
attribute when the typed level matches the native level. Neither SSR nor these
mutations verify assistive-technology speech.

Prior Chromium evidence: source-derived appearance above; neutral/custom theme
paint, AX native heading role/levels, no eager layer/title/tabstop, native mounted/
click/wheel/copy/animation/transition/drag handlers, stable native root and uncontrolled input/focus
across clamp changes, one/multiline overflow, first hover full text, logical end
placement LTR/RTL, disabled zero width reads/no controller, 320px ordinary reflow
and root-font scaling.

Contrast audit intentionally exits 1: **28/180 conditional active-text failures**,
all using retained disabled ink. Heading's color alone never makes it inactive;
no inactive exemption is claimed. Core default levels/display types on page and
surface in light/dark are modeled. Custom/inherit paint, arbitrary overrides and
image backdrops are unmodeled. Source palette is preserved, not certified.

### Verification-only for the Heading queue

- **01, 02, 04–10:** Re-read the pinned Heading, shared Text styles and tokens.
  The component already implements these props. Added SSR cases for all named
  weights, colors and wrap modes, and browser cases for physical alignment in
  LTR/RTL and all four explicit tooltip placements. Multiline clamp intentionally
  uses a `-webkit-box` unless Capsize overrides it, as in the pinned source.
- **11:** Required children and wrapping already exist. The browser cases now
  cover ordinary flow, a caller flex row (including why `min-width: 0` is needed),
  and actual propagation through Banner. The caller's `overflow-wrap: anywhere`
  alone does not propagate to Heading.
- **12–15:** The four examples already render. The browser cases now check their
  names and the grid's narrow/wide layout, no horizontal scrolling, and actual
  overflow of its one-line headings and two-line descriptions. The 18-root
  comparison still uses the original layouts at desktop width.

Only formatting, JavaScript syntax and diff whitespace were checked for this
queue. New SSR and Chromium assertions are pending coordinator execution;
prior evidence above is not evidence that the new assertions passed.

### Heading-closure-01 (agent-02)

Reviewed `AGENTS.md`, this checkpoint, `docs/queue-recovery.md`, and saved Git
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That result changes only the
Stack Toast verifier routing/tests; it contains no Heading implementation to
recover. Re-downloaded the pinned Heading, Text styles, and typography tokens;
their Git blob hashes match the authority table above.

Requirements **Heading:01, Heading:02, Heading:04** already exist. No component
or stylesheet changes were necessary. The example-only `HeadingClosureProbes`
provides 150 actual prop combinations: six levels × (unset, three display types,
open `closure-hero`) × (unset, four weights).

- Rust suite `heading_closure`, test
  `all_levels_types_and_weights_preserve_native_semantics_and_override_metadata`,
  checks every combination's native opening/closing tag, level class, type and
  weight metadata/classes, no synthetic role/outline, and the custom type's
  absence from the closed built-in display class map. Existing `heading` tests
  also verify invalid levels and custom-name validation.
- Browser suite `heading_closure` uses the coordinator's showcase (`SHOWCASE_URL`)
  or isolated `heading_patterns` preview (`HEADING_URL`, default
  `http://127.0.0.1:8086`) and existing CDP helper. It
  checks 150 tag/type/weight/text records against independent reference records,
  then compares **every decoded RGBA channel** of four 1920×1600 paired PNG
  captures (light/dark × default/caller theme). Each reference cell must contain
  painted text. The same bundled Figtree, 16px root, device scale 1, fixed grid,
  font readiness and two animation frames make capture conditions reproducible.
  No screenshots or baselines are learned from port output.
- `tests/fixtures/heading-closure/reference.html` independently resolves the
  pinned level/display/weight defaults. Its shadow root excludes production
  CSS. The caller-theme comparison changes level/display tokens and all four
  numeric weight tokens, and paints an open custom type. Explicit weights must
  still beat type/level defaults; native tags must remain unchanged. This is a
  source-derived reference capture, **not** an independently executed upstream
  React/StyleX capture or blanket visual-fidelity claim.

Local verification: standalone rustfmt checks, Node syntax check, JSON parsing,
upstream blob hashes, and diff whitespace only. Cargo and browser execution
were deliberately not run per assignment; both Rust suites (`heading`,
`heading_closure`) and browser suites (`heading`, `heading_closure`) are declared
for coordinator execution. No manual device, screen-reader speech, or passed
raster result is claimed. Parent closure remains with the coordinator.

### Heading-closure-01 routing repair

The coordinator's integration checkpoint `44ee52cc7ff35e369fd1f40912aa51e52e348f8d`
reported both focused Rust suites and browser `heading` passing. Browser
`heading_closure` timed out waiting for its matrix because the verifier serves
`showcase` with `SHOWCASE_URL`, while the suite read only `HEADING_URL` and
navigated to the unrelated default port. The matrix is already mounted in both
previews; no production change was needed.

The suite now prioritizes the coordinator's `SHOWCASE_URL`, retaining the isolated
preview fallback. The actual capture grid uses a div rather than main, excluding
showcase-only global main margin, padding and maximum-width from the raster.
Reference shadow-root markup and exact pixel assertions remain unchanged.
Local checks: Node syntax, an offline mocked-CDP execution of all four capture
paths (including URL selection and actual-grid element assertions), JSON parsing,
and diff whitespace. Mocked execution does not validate pixels or browser paint.
Cargo and Chrome were not run; coordinator re-execution is required for the
repaired browser comparison and shared suites.

### Heading-closure-05 (agent-02)

Scope: **Heading:05–08** only. Reviewed `AGENTS.md`, the saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (unrelated Stack Toast verifier
routing), and recovery notes before editing. Re-read cached pinned Heading,
Text styles and token source; Git blob hashes match the authority table and the
cached pin tree. Existing implementation already provides these treatments;
**no production Rust or CSS changes** were necessary.

- Existing executable Rust suite `heading` asserts default primary/block,
  all six color names, open custom-color primary fallback, and four wrap modes.
- Extended executable Rust suite `heading_closure` adds
  `display_and_word_break_precedence_cover_unclamped_single_and_multiline`
  (36 prop combinations, exact layout-class selection, Capsize flag,
  single/multiline defaults and both word-break overrides) and
  `justify_default_and_explicit_start_do_not_override_inherited_alignment`
  (default/start omission and selected center/end classes).
- `HeadingClosureProbes` now mounts 30 actual treatment prop cases alongside
  the existing 150 level/type/weight cases in both previews. Browser suite
  `heading_closure` compares paired 1920×1600 PNG captures for these 30 cases
  in light/dark: eight colors (including inherited ink, unknown custom-name
  baseline, and caller-painted custom name), six display/Capsize treatments,
  six logical alignment/direction pairs, four wraps, and six word-break cases.
  Reference declarations are independently transcribed from the pinned source
  in `presentTreatments`, rendered in a shadow root without production CSS.
  Every decoded RGBA channel must match; every reference cell must paint text.
  These are reproducible source-derived reference captures, not an independently
  executed upstream React/StyleX build or a DOM-only visual-parity claim.
  Figtree readiness, device scale 1, 16px root, fixed cell sizes, explicit
  direction/parent ink, and two animation frames control capture conditions.
  Multiline uses the source's clamp box; Capsize forces block even over it.

Local checks: standalone rustfmt checks on changed Rust files, Node syntax
checks for `heading_closure.browser.mjs` and `heading.browser.mjs`, evidence
JSON parsing, upstream Git blob/tree comparison, and `git diff --check`.
Cargo and Chrome were not run, as requested. The coordinator must execute the
listed Rust/browser suites; no passed raster result, manual device check, or
spoken output is claimed. Evidence: `closure-evidence/Heading-closure-05.json`.
Parent closure remains with the coordinator.

### Heading-closure-05 narrow-preview repair

Coordinator checkpoint `0f8d5d6fb714e40aeb00aaa764a1da3ae2d38a80` passed
both focused Rust suites (7 `heading`, 3 `heading_closure` tests). The existing
`heading` browser suite then failed its document-wide no-horizontal-scroll
assertion at 320px, before `heading_closure` ran. The newly added `nowrap`
treatment probe intentionally extends beyond its heading box, but its section
had no overflow containment.

The example-only treatment matrix now has `min-inline-size:0;overflow:hidden`.
This isolates intentional probe overflow rather than changing Heading behavior
or hiding overflow on the whole preview. The existing document/grid assertions
remain unchanged. A focused `heading` browser assertion additionally requires
`wrap-nowrap` to retain `textWrap=nowrap` and `scrollWidth>clientWidth`, while
its section has `overflowX=hidden` and fits inside the narrow viewport. Raster
comparisons still clone the actual headings into their fixed capture cells;
the section styling does not change reference or actual capture output.

Local repair checks: standalone rustfmt, Node syntax checks, evidence JSON
parsing, pinned upstream blob hashes, and diff whitespace. No Cargo, Chrome,
background service, manual device check or speech check was run. Coordinator
browser re-execution is still required; the reported Rust passes are from the
checkpoint, not a local rerun. No integration checkpoint was merged.

### Heading-closure-09 (agent-02)

Scope: **Heading:09–12** only. Reviewed `AGENTS.md`, recovery notes, and saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing (that result is
only Stack Toast verifier routing/tests). Downloaded Heading, shared Text styles,
and both HeadingCardGrid TSX/doc files from pin
`476a3153417dbf75c565f7df05b0784e94ddd59e`; verified their Git blob hashes
against the pinned tree. The grid doc blob is
`bc507d272da91219c816a93f2b0eb8cf445f310c`.

All assigned behavior already exists; **no production Rust/CSS changes**.
`children: Element` remains a required component argument (no default); the
existing rich-child tests and new independent-toggle test verify preservation,
not a compile-fail test for omitted children.

- Rust suite `heading`: new
  `decoration_flags_are_independent_and_zero_lines_is_unclamped` checks all four
  independent Capsize/strike pairs, rich children, absence of clamp classes and
  inline clamp at zero, and byte-equal omitted versus explicit defaults.
  Existing `native_levels_have_required_baseline_and_no_synthetic_semantics`,
  `clamp_and_shared_layout_precedence`, and
  `placement_disabled_tooltip_and_native_passthrough` retain default, positive
  clamp, placement metadata and passthrough coverage. Suite `heading_closure`
  already covers display/Capsize/line-limit precedence.
- Browser suite `heading` adds explicit-default equality, computed optical trim
  and a smaller trimmed box, independent strike decoration, zero/two-line clamp,
  and disabled-tooltip hover staying closed while the text still clips. Existing
  checks exercise default-above and all four explicit placements (logical sides
  in both directions), ordinary long tokens, caller `min-width:0`, Banner's
  supported private wrap propagation, and 3-column/1-column Card Grid reflow with
  actual heading/description overflow. Token checks now require no clamp. URL
  selection accepts the coordinator's `SHOWCASE_URL` before isolated `HEADING_URL`.
- Browser suite `heading_closure` adds paired reference/actual PNG captures for
  six decoration/clamp cases and the grid's six title/description nodes at
  controlled 218px and 268px text widths, in light/dark. `presentClosureSubset`
  independently transcribes pinned text styles into a shadow root; `comparePixels`
  rejects blank reference cells and compares every decoded RGBA channel. Fixed
  1920×1600 capture, scale 1, bundled Figtree, 16px root, font readiness and two
  frames make these reproducible. Optical trim support is explicitly required.
  Grid text captures test typography/ellipsis/clipping, not Card chrome or a
  pixel-identical upstream responsive layout: the pinned TSX has only one card;
  the responsive example follows its doc's description. These are source-derived
  reference captures, not an independently executed React/StyleX baseline.

Local checks passed: standalone rustfmt on changed Rust files, Node syntax for
both browser suites, evidence JSON parsing, pinned blob validation and diff
whitespace. Cargo, Chrome and background services were deliberately not run.
Coordinator execution of declared suites remains required; no raster pass,
manual device checks or spoken output is claimed. Evidence:
`closure-evidence/Heading-closure-09.json`. Parent closure stays with coordinator.

### Heading-closure-13 (agent-02)

Scope: **Heading:13–15** only. Reviewed `AGENTS.md`, recovery notes and saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing. The saved
result changes only Stack Toast verifier routing/tests, not Heading. Downloaded
all three assigned TSX templates and their doc metadata from pin
`476a3153417dbf75c565f7df05b0784e94ddd59e`; their Git blob hashes match the
pinned tree and the TSX authority table above. Doc blobs are
`b6158ab58def390d46396b5350ba66db29890940` (PageLayout),
`14360617c3280593d0038e566dfb9ed6d13d4c97` (Showcase), and
`2fe1c767b5a94ccc84f7f9342b8948dd54ba6d00` (Truncation).

All assigned recipes already exist; **no production or example changes**.
Showcase metadata names the example **Heading**, with `isShowcase=true` and no
additional described recipe. No extra recipe is inferred from that metadata.

- Extended browser suite `heading`: `checkRecipes` asserts exact ordered native
  h1–h3 and associated supporting/body text, the timestamp's supporting type,
  block text display, and the activity list's two line breaks. It asserts six
  ordered h1–h6 showcase labels. Both full truncation strings remain in native
  h2 roots; single-line ellipsis must actually overflow horizontally and occupy
  one line, while the two-line clamp must hide content that becomes taller when
  unclamped. These assertions run at 1000px and 320px viewports. Existing section
  accessible-name assertions remain in place.
- Extended browser suite `heading_closure`: `presentRecipes` clones the three
  actual rendered recipes, including supporting text, spacing and truncation
  frame borders, into six fixed capture cells. Independent references come from
  `tests/fixtures/heading-source-reference.html` in a shadow root without
  production CSS. `comparePixels` rejects blank reference cells and requires
  equality of every decoded RGBA channel of paired 1920×1600 PNG captures.
  Comparisons cover light/dark and 300px/240px section widths. At 300px the
  truncation frame retains the pin's width; 240px tests the already documented
  responsive shrink adapter, not an upstream fixed-width mobile claim. Scale 1,
  bundled Figtree, a checked 16px root, font readiness and two animation frames
  control capture conditions. These are reproducible **source-derived reference
  captures**, not independently executed upstream React/StyleX screenshots.

Local checks: Node syntax for both changed browser suites, evidence JSON parsing,
upstream Git blob validation and diff whitespace. Cargo, Chrome, background
services, manual devices and spoken-output checks were not run. Existing Rust
suites `heading` and `heading_closure`, plus browser suites `heading` and
`heading_closure`, are declared for coordinator execution. No new assertion or
pixel comparison is claimed to have passed locally. Evidence:
`closure-evidence/Heading-closure-13.json`. Parent closure stays with coordinator.

### Heading-closure-13 capture repair

Coordinator checkpoint `80a6776c87681577ae50c034503adc5ed9687503`
passed the two focused Rust suites (8 `heading`, 3 `heading_closure` tests) and
browser `heading`; the newly added recipe raster comparison in browser
`heading_closure` failed at pixel (1, 6). Inspection found two capture-harness
issues: the showcase shell's global `section { margin-block: 2rem }` moves the
actual cloned recipe down while the shadow reference has no shell margin; and
the fixture's `:root` palette does not match anything inside a shadow root.

The capture now explicitly zeros only each cloned recipe section's outer margin
in both paths, asserts computed block margins are zero, and includes computed
heading/supporting-text colors in the paired metadata comparison. The fixture
palette now matches `:root, :host`, retaining standalone rendering while defining
its independent pinned colors inside the shadow reference. Recipe gaps, text,
borders and clipping remain unchanged. Exact RGBA comparison and nonblank-cell
assertions remain unchanged; no pixel tolerance or production change was added.

Local repair checks passed: Node syntax for both browser suites, an offline
mock-DOM exercise of both six-cell capture paths (margin invariant and color
metadata), evidence JSON parsing, pinned source/doc blob hashes and diff
whitespace. The mock is not a browser or paint test. Cargo, Chrome and services
were not run; coordinator execution of both declared browser/Rust suites is still
required. Checkpoint passes above are reported results, not local reruns. No
integration checkpoint was merged; parent closure remains with the coordinator.

### Blocked or outside the queue

An independent upstream React/StyleX rendering comparison has not been run; the
fixture is source-derived. Manual screen readers, real-device touch/pen,
Firefox/WebKit, Windows High Contrast, iOS Dynamic Type and full shared Tooltip
integration verification remain unrun. The pinned source's keyboard reachability
gap remains unchanged; the separate `accessibilityLevel` checklist row covers
only the verified outline attribute contract. No Heading implementation item is
blocked on an edit outside the assigned paths.
