# Icon checklist comparison

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Icon.tsx`, `IconSize.stylex.ts`, `globalIconRegistry.tsx`, `defaultIcons.tsx`, `useIcon.ts`, and the six `Icon/` catalog templates. The saved Icon work in `222bc1c` is the basis for the artwork and showcase.

## Implementation

- **Icon:03–04:** The same `icon` prop now accepts SVG artwork, a semantic name, or a registered key. Named icons select registered artwork first, then one of the 29 pinned fallback glyphs. Unknown keys and renderers returning `VNode::empty()` produce no icon wrapper.
- **Icon:02,07 (partial):** Color names resolve through the shared icon tokens; raw CSS colors are still accepted. `IconEntry::register_factories` can register synchronous function pointers process-wide at bootstrap. This does not change the UI-thread semantics of `register_icons`, which accepts Dioxus nodes and `Rc` renderers. `get_extended_icon` still resolves at `md`; named `Icon` passes the resolved slot size. The current registry never passes a variant.
- **Icon:08:** On web, `svg_ref` reports the actual descendant SVG or `None` if absent/detached. Lookup follows updates to Icon's own props and resolved glyph, not an independently redrawn child component. Native renderers do not supply a DOM handle. The existing direct-artwork wrapper stays in place; `xstyle` declarations compose between the base styles and inline `style`, and `class` joins the base class.
- **Icon:09–13:** `examples/showcase/icon.rs` contains `IconNonSemanticColors`, `IconSemanticColors`, `IconShowcase`, `IconSizes`, and `IconStatusIcons`. The palette arrangement is present but its exact theme paint is blocked below.

## Current bounded row-status follow-up

`ThemeName::with_icon_factories` now supplies nearest-provider pure factories to
the shared named resolver; it preserves ThemeName Send/Sync and terminal empty
outputs without adding variants or a separate Icon-owned provider. Seven named
CSS icon paints needed by row status now match existing pinned token defaults.
The remaining hue/info palette, complete Theme registry/variant/slot contracts
and independent palette/paint gates are not closed here. Exact pinned SVG trees
and provider identity tests are distinct from independent paint acceptance.
Earlier assignment-only blockers below retain their historical context; see
[row-status completion scope](use-table-row-status-port.md).

## Registered-root artwork follow-up

Named Icon and raw `use_icon` now share provider/explicitly registered document-root
lookup before global/default artwork. The existing IconSource enum is re-exported;
no component prop breaks. Direct artwork creates no root subscription; named/direct
transitions retain hook order. Callback/unscoped use_icon construction stays hook-free
at its caller, with call-site rather than eventual-placement semantics. Full root
synchronization, node/closure Theme entries, variants, slots and independent paint
remain open. See [useIcon verification](use-icon-port.md); no Icon detail closes here.

## Verification-only items

- **Icon:01,06:** Kept the existing size precedence and decorative/named wrapper semantics. The SSR tests cover contextual sizes, explicit overrides, absent/empty and meaningful labels, and a named parent without a duplicate icon name.
- `tests/icon.rs` also covers semantic names, namespaced lookups, suppression, cross-thread bootstrap, and style composition. `tests/icon.browser.mjs` adds computed wrapper/SVG sizes at 16px and 20px roots and checks the five example arrangements. Browser/AT parity and live SVG-ref mount, replacement, no-SVG, and detach checks remain unverified.
- Focused `rustfmt --check`, `node --check tests/icon.browser.mjs`, `git diff --check`, and a static comparison of the 29 semantic names and SVG paths against the pinned source passed. No Rust build or tests, browser, or stylesheet regeneration was run in this worktree.

## Icon-closure-01 follow-up

Reviewed the current tree and the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (including this port note), plus
`docs/queue-recovery.md`. Re-read the pinned `Icon.tsx`, `Icon.doc.mjs`,
`IconSize.stylex.ts`, `IconDefaultSizeContext.ts`, and fallback SVG source.
No production changes were needed for the assigned API behaviors.

- `tests/icon_closure.rs`: `every_documented_color_selects_its_icon_token_and_default_inherits`
  checks each of the 20 named colors against its expected CSS token declaration
  (including the secondary/tertiary alias), and omitted color against `inherit`.
  This verifies token routing, not theme paint. Compatibility fallbacks are
  asserted as current behavior, not claimed as upstream palette equivalents.
- `svg_component_artwork_and_named_artwork_share_size_precedence` renders an
  actual caller SVG component and semantic artwork under a Small owner. It
  checks the ordered Small/ExtraSmall/Small/Large/Medium results, component SVG
  markers, and all four rem dimensions. Existing `tests/icon.rs` additionally
  checks the nearest nested provider, registered namespaced artwork, no wrapper
  for unknown namespaced keys, and all 29 documented semantic names.
- `tests/icon_closure.browser.mjs` captures a fixed 48px white frame containing
  each actual `IconSizes` search glyph and independently replays the pinned
  `svgProps` + `defaultIcons.search` SVG in a shadow root without port CSS.
  For all four sizes at 16px and 20px roots it asserts wrapper/SVG dimensions,
  nonblank reference paint, equal image dimensions and **every RGBA channel**.
  Captures are reproduced at runtime with `Page.captureScreenshot`; this is a
  source-derived fallback-artwork comparison with controlled inherited paint,
  not a published-site or theme-palette comparison.

Local checks: direct `rustfmt --edition 2024 --check tests/icon_closure.rs`,
`node --check` for both Icon browser suites, and `git diff --check`.
Cargo and Chrome were not run, as requested; executable suites are declared in
`docs/closure-evidence/Icon-closure-01.json` for the coordinator. No manual
hardware or spoken-output checks are claimed.

**BLOCKED for Icon:02 theme-paint fidelity:** the current shared token sheet
still lacks `--color-icon-info` and the ten `--color-icon-{blue,red,green,gray,cyan,teal,yellow,orange,pink,purple}`
entries, so fallback CSS colors do not prove the pinned palette. Prerequisite:
the coordinator must integrate the pinned Core/Neutral icon palette into
`assets/styles/theme/tokens.css` (saved Core/Neutral work is noted in `222bc1c`),
regenerate the shared bundle, and provide or authorize reproducible pinned
Core/Neutral palette captures for an actual paint comparison. The token sheet
and generated bundle are outside this assignment's allowed changes. Neither
DOM counts nor CSS token-string assertions close that visual gap.

## Icon-closure-05 follow-up

Reviewed `AGENTS.md`, this note, recovery notes, and the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before changing tests. Re-read the
pinned upstream `Icon.tsx`, `globalIconRegistry.tsx`, `useIcon.ts`, and `index.ts`
at `476a3153417dbf75c565f7df05b0784e94ddd59e` via raw GitHub sources.
Production Icon code is unchanged.

- **Icon:06:** `named_and_direct_icons_apply_the_label_contract_to_the_exposed_root`
  tests omitted, empty, and meaningful labels for both source modes, asserting
  root hiding versus a single named image and no root hiding for that image.
  `interactive_parents_name_the_control_without_naming_the_decorative_icon`
  checks button, link, and IconButton names occur once, with hidden Icon roots
  and no image role. These are rendered accessibility attributes, not spoken-output
  or manual assistive-technology evidence.
- **Icon:08:** `direct_artwork_composes_base_styles_before_xstyle_and_inline_style`
  asserts base dimensions, class composition, and ordered base/xstyle/style
  declarations. Existing `named_icons_compose_size_color_class_and_caller_styles`
  covers named artwork. The live `icon_closure` browser suite now uses
  `IconRefContract` in the showcase to assert the callback marks the actual SVG
  (not the wrapper), handles named-to-direct replacement, reports null for a
  text glyph and unmount, and composes computed size/color/opacity/class.
  This suite also retains its independent pinned-search **RGBA pixel comparison**;
  ref assertions and DOM checks do not themselves claim appearance parity.
- **Icon:07 (partial):** existing `bootstrap_factories_can_make_artwork_on_another_thread`
  asserts a bootstrap factory renders on another thread at explicit `lg`, while
  `get_extended_icon` reads `md` inside a Small owner. Existing
  `named_icons_render_registered_glyphs_and_omit_unknown_or_empty_entries`
  verifies selected synchronous renderers can suppress artwork without fallback.
- **BLOCKED Icon:05 and the theme/variant portion of Icon:07:** the current Icon
  has no variant prop or theme registry; `IconRequest.variant` always receives
  `None`. No inactive prop, finite artwork-name enum, or substitute Icon-owned
  Theme provider was added. Prerequisite: authorize edits to upstream theme
  owners `src/theme/component.rs`, `src/theme/mod.rs` and public exports in
  `src/lib.rs`, and approve the Rust application-extensible variant API (Rust
  has no TypeScript module augmentation). Integration must store each inherited
  entry's defining-theme variant list and gate requests against both active
  and defining lists, with scoped overrides before bootstrap/global defaults.
  Those paths and that API decision are outside this assignment's authority.

Local verification: direct rustfmt on the two changed Rust files, Node syntax
checks for `icon_closure.browser.mjs` and `icon.browser.mjs`, and
`git diff --check`. Cargo, Chrome, executable Rust/browser suites, device tests,
and spoken-output checks were not run. Suites are declared for the coordinator
in `docs/closure-evidence/Icon-closure-05.json`; parent closure remains open.

## Icon-closure-09 follow-up

Reviewed `AGENTS.md`, the recovery notes, saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
current implementation and all four assigned pinned catalog templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, plus `Icon.tsx`,
`IconSize.stylex.ts`, and `defaultIcons.tsx`. The recipes already match their
source props; production and showcase code are unchanged.

- `icon_closure::assigned_showcase_recipes_preserve_palette_roles_glyphs_and_size_order`
  now renders the **actual** showcase module. It asserts the ordered ten hue
  token declarations/captions/search glyphs, eight semantic role declarations
  and captions with ordered artwork, single primary/md search showcase, and
  xsm/sm/md/lg size order/captions/search glyphs. Token assertions do not prove paint.
- `tests/fixtures/icon-closure/` stores the four unchanged upstream templates,
  fallback SVG source, size source, and revision/SHA-256 manifest. The browser
  suite checks the hashes before using the offline reference.
- `icon_closure` browser retains its four-size comparison at 16px and 20px roots
  and extends it to the single showcase, ten hue glyphs and eight semantic
  glyphs. The independent SVG reference is expanded from pinned source (including
  solid paths/fill rules and the menu's 2px stroke), isolated from port CSS by a
  shadow root, and captured at runtime with `Page.captureScreenshot`. Each pair
  must have matching dimensions, nonblank reference paint and every RGBA channel
  equal. Both sides use controlled `rgb(12, 34, 56)` paint: this is an artwork/size
  comparison, **not palette parity or a full-layout comparison**.

Local checks: direct rustfmt formatting/check, Node syntax check, offline SVG
expansion checks for eight glyphs, pinned fixture hashes, and `git diff --check`.
Cargo and Chrome were not run; declared Rust/browser suites await coordinator
execution. No device checks or spoken-output claims. Evidence is in
`docs/closure-evidence/Icon-closure-09.json`; parent closure remains open.

**BLOCKED: Icon:09–10 palette paint (and Icon:11 primary theme-paint comparison)**
requires coordinator integration of pinned Core/Neutral shared icon tokens in
`assets/styles/theme/tokens.css`, regeneration of `assets/astryx.css`, and supplied
or authorized reproducible pinned theme-paint reference captures with actual
comparisons. The ten hue icon tokens are still missing. Neither allowed component
CSS edits nor a locally invented palette is an acceptable substitute for the
shared theme owner. The saved palette integration is noted in `222bc1c`; review it
rather than repeating that work. Token/bundle paths are outside this assignment.

## Icon-closure-13 follow-up

Read the project instructions, recovery notes, saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the saved status-row/theme work
in `222bc1c` before repeating any implementation. Re-read upstream
`IconStatusIcons.tsx`, `useIconHookUsage.tsx`, `useIcon.ts`, and `Icon.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **Icon:13:** the current showcase already renders the pinned four rows; no
  production change was necessary. New Rust test
  `status_indicator_recipe_preserves_order_labels_colors_and_small_decorative_glyphs`
  renders the actual showcase and asserts ordered success/warning/error/info
  artwork, exact labels, success/warning/error/accent color declarations, four
  Small sizes, 3/2 stack gaps and decorative accessibility attributes.
  `icon.browser` now asserts the ordered row text, column/row directions,
  12px/8px gaps, centered alignment, 16px glyph boxes, hidden unnamed icons,
  and computed color routing to the four shared tokens.
- `icon_closure` browser extends its reproducible, hash-verified pinned SVG
  reference captures to all four status glyphs at Small size. It compares
  dimensions, nonblank paint and every RGBA channel. As with the existing
  comparisons, inherited paint is deliberately controlled: this verifies
  artwork/size, **not full-row layout or pinned theme paint**. No DOM assertion
  is presented as visual parity.
- **Icon:14 BLOCKED:** `use_icon` still explicitly resolves only global/fallback
  artwork; the current theme owner has no icon registry. The current showcase
  contains only `UseIconRawGlyph`, not the two scoped status rows. The saved
  `222bc1c` example depends on its `IconTheme`/`ThemeWithIcons` integration.
  Prerequisite: authorize and integrate the upstream-owned theme registry in
  `src/theme/component.rs`, `src/theme/mod.rs` and public exports in `src/lib.rs`
  (outside this assignment), then restore the saved example and verify scoped
  overrides without leaking to the current-theme row. A global registration or
  Icon-local substitute provider would not demonstrate this requirement.
- **Icon:13 pinned full appearance BLOCKED:** provide reproducible pinned
  full-row reference captures (theme/mode/font/viewport identified), or authorize
  their source-derived replay including the shared theme/typography/layout
  inputs. The current controlled-glyph captures cannot establish full-row parity.

Local checks passed: direct rustfmt formatting/check of `tests/icon_closure.rs`,
Node syntax checks for `icon.browser.mjs` and `icon_closure.browser.mjs`, and
`git diff --check`. Cargo, Chrome, executable Rust/browser suites and manual
hardware/AT checks were not run. Coordinator suites are declared in
`docs/closure-evidence/Icon-closure-13.json`; parent closure is unchanged.

## Blocked items

- **Icon:02,09 (paint):** `assets/styles/theme/tokens.css` owns the missing shared icon palette and info tokens. Core/Neutral additions are saved in `222bc1c`. Until integrated, the hue names retain their previous CSS named-color fallback and `info` falls back to the existing text-blue token. `assets/astryx.css` is the coordinator-generated bundle.
- **Icon:05,07 (theme registry),14:** Theme ownership requires `src/theme/component.rs` and `src/theme/mod.rs`; normalizing the public icon exports and exposing the theme-aware `use_icon` hook for the showcase requires `src/lib.rs`. Those integration paths are outside this assignment. The saved work includes a theme-scoped registry and the status-row example but not full defining-theme inheritance for variants. No stand-in example or inactive variant prop was added.
