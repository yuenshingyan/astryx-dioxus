# RadioIndicator port

`RadioIndicator` is the decorative visual for a caller-owned selection, not a form control. Both states retain the circle; checked adds a dot unless the caller supplies replacement content. The root owns `aria-hidden` and the reflected size and state, and forwards native attributes, styles, and callbacks. Keep role, name, focus behavior, and focusable content on the owner, not in the hidden subtree.

## Pinned authority and inventory

Compared Git blob hashes against the complete Meta Astryx tree at `476a3153417dbf75c565f7df05b0784e94ddd59e`. There is no standalone RadioIndicator spec, doc, or CLI template, and no Indicator-family CLI template. The RadioList and RadioListItem templates are examples of owning controls, not additional RadioIndicator variants. The authoritative examples are the three inline family recipes and the checked `md` snippet in the TSX.

- `packages/core/src/Indicator/`: `RadioIndicator.tsx` (`eb6bc709`), `Indicator.doc.mjs` (`baeea1c0`), `Indicator.test.tsx` (`bf7bb29a`), `RadioIndicator.circle.source-build.test.mjs` (`5fe4d257`), `types.ts` (`17ae1ae6`), `indicator.markers.stylex.ts` (`9fa548da`), `indicatorRegistry.ts` (`7bffb620`), `indicatorRegistry.test.tsx` (`96d3e7f2`), and `useIndicator.ts` (`bed35a07`). The family spec `docs/specs/components/Indicator/Indicator.spec.md` (`6eb48ff4`), chiefly FR3–FR6 and AR2, covers RadioIndicator.
- Shared dependencies: `utils/isRenderable.ts` (`2238a00a`), `mergeProps.ts` (`3750bb89`), `themeProps.ts` (`b93fb205`), `BaseProps.ts` (`02db0724`), `theme/tokens.stylex.ts` (`ec6ecd40`), `theme/defineTheme.ts` (`61452e61`), and `hooks/useIndicatorFocusRing.tsx` (`fbc2fb0a`). Checked the owning `RadioListItem` (`5a012a65`) and `DropdownMenuRadioItem` (`0820105b`) to distinguish host behavior from the decorative primitive.

## Audit and remaining evidence

- **State and chrome:** The enum requires checked or unchecked with no partial state. SSR verifies a persistent empty unchecked span and the canonical checked dot. The circle and dot both use literal `50%`, as in the source, not `--radius-full`. The checked-medium source example now renders in the showcase and is covered by SSR.
- **Geometry and paint:** Source and port CSS agree on the 20/8px and 24/10px geometry, semantic border/fill/dot tokens, visual-only disabled opacity (`0.5`), and disabled border/unchecked fill (FR5). PR #241's focused Chrome suite confirmed the small circle/dot width, default medium circle, explicit checked-medium circle/dot geometry at `--radius-full: 0px`, and enabled/disabled opacity. It verified that a marked, hovered showcase ancestor tints the enabled unchecked fill and border, the enabled checked border, and the disabled checked fill without tinting its muted border; removal of the marker restores the baseline. The pinned primitive has no separate `:active` paint; the pressed layer belongs to RadioListItem. The current Rust RadioListItem mounts the indicator directly and sets the hover marker on enabled rows; its stylesheet owns both press paint and the keyboard focus outline. The synthetic scoped-hover check is separate from that host. A matched raster comparison of Rust and pinned upstream in light/dark, enabled/disabled, and rest/hover remains open; the supplied source/spec files are not rendered upstream captures.
- **Replacement (04):** The additive RSX `children` slot uses the pin's shallow rule at the Dioxus boundary. Omission, an absent `Option` value, and empty text leave the mark in place. Dioxus does not accept raw boolean children; use `children: is_busy.then(|| rsx! { Spinner {} })` so false maps to `None` before RSX wrapping. A bare RSX `if` block can wrap its omitted branch in a fragment; elements, components and retained fragments take the children path without looking at what they render. An iterable that Dioxus has already lowered to a placeholder cannot be distinguished from an absent slot; for intentional blanking use the existing `replacement: rsx! {}` API. Accepted children win over the legacy `replacement`; if children are absent, that API retains its explicit-empty behavior. SSR assertions cover these two paths separately.
- **Decoration (05):** SSR verifies protected `aria-hidden` and no component-generated role, input or tab stop. The prior focused Chrome run confirmed scoped hover, a `0s` transition duration with reduced motion, and distinct computed dot/fill colors under forced-color emulation. The expanded browser script uses the existing native RadioList rather than a synthetic focusable indicator. It checks Tab/Shift+Tab, ArrowRight, host-owned computed focus outlines (including in forced colors), dot synchronization, and the host radio entries in Chrome's accessibility tree.
- **Restyle an indicator (the common path):** The Rust recipe uses scoped author CSS on the canonical `astryx-radio-indicator` and `astryx-radio-indicator-dot` targets (FR6), not a registry replacement. The pinned family recipe uses a 2px radio border and 2px dot radius; its checked+disabled override is on the checkbox, which the Rust example adapts to demonstrate radio state selectors. PR #241's Chrome suite confirmed the 2px borders, 2px dot radius, and disabled checked fill matching the muted token and differing from the enabled checked fill.
- **Replace an indicator with your own component (08):** The pin installs `defineTheme({name: 'brand', indicators: {checkbox: BrandCheckbox}})`. Its `BrandCheckbox` uses a single hidden root, tokenized border/radius/foreground, and shallow `isRenderable(children)` ahead of the selected star. The RadioIndicator showcase links to the existing Rust token-styled BrandCheckbox, where callers pass `None` for a non-renderable scalar and pass the spinner as an element when pending. This demonstrates the custom checkbox directly, not a third radio state or a theme-installed replacement.
- **Use radio visuals for single selection (09):** The pin installs `defineTheme({name: 'brand', indicators: {check: RadioIndicator}})`. Hosts resolve by name and mount the result for every option; the unchecked circle is visible because the host does not conditionally mount only on selection. The Rust showcase links to real native radios to show both visual states; the CheckboxIndicator showcase also shows direct side-by-side check and radio composition. Neither is a theme override. Replacing the component behind `radio` is yet another opt-in (`indicators.radio`), distinct from restyling the two CSS targets (06).

## Closure 04 focused evidence

Reviewed the saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` implementation and
`docs/queue-recovery.md` before making changes. The saved and current child-selection
implementations agree; no production change is needed for 04. Re-fetched
`RadioIndicator.tsx` and `utils/isRenderable.ts` from the pinned revision; their
Git blob hashes are `eb6bc709c7402694aaa1baec5eab80bc9c087d2b` and
`2238a00ac82d719ede5a18b59f15bc34fc5baa74`.

`tests/radio_indicator_closure.rs` adds per-case assertions in both selection states:
`shallow_empty_scalars_preserve_the_state_mark` counts the checked dot (one) and
unchecked dot (zero) for omitted/absent slots and static/dynamic empty strings;
`shallow_accepted_children_replace_the_mark_in_both_states` asserts no dot for an
empty component, retained fragment, empty element, element with a null descendant,
numeric zero (via Dioxus text interpolation), whitespace, and text, and checks
observable content where present. The integration compile failure from raw `{0}`
was repaired with `"{zero}"`; the existing `>0</span>` output assertion is retained.
Dioxus accepts interpolated numeric text, not an integer as a dynamic child.
`shallow_children_selection_precedes_legacy_replacement` checks that even an
empty-rendering component suppresses the legacy replacement, while an empty
scalar falls back to it. Boolean scalar cases explicitly exercise the documented
`None` normalization, not raw Rust booleans (which are not valid RSX children).

These focused tests and the existing `radio_indicator` suite are declared for the
coordinator; neither Cargo nor Chrome was run for this assignment. Direct rustfmt
and `git diff --check` were run. This is child-selection evidence only: no raster
comparison, pinned-appearance closure, manual device check, or spoken-output
verification is claimed.

## Closure-09 follow-up (agent-01)

Reviewed `AGENTS.md`, recovery notes, and the saved primitive, showcase and port
notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending tests.
Re-fetched `Indicator.doc.mjs`, `RadioIndicator.tsx`, and `useIndicator.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; their blob hashes match the inventory.
The named recipe installs `indicators: {check: RadioIndicator}`, not `radio`.
`useIndicator` resolves that name through the nearest theme. Production code and
showcase remain unchanged: neither native RadioList composition nor a CSS
restyle implements this recipe.

`direct_radio_composition_preserves_check_slot_inputs_in_every_state` in the
existing `radio_indicator_closure` Rust suite checks the compatibility already
present in the primitive: both selection states, both sizes, and both disabled
values. It compares default check SVG presence against selection, asserts a radio
circle in every case, counts zero/one dots, checks reflected size/state/disabled
attributes and protected hidden semantics, and excludes input/role/tab-stop/state
semantics. It does **not** test a theme resolver or claim installed replacement.
The existing `radio_indicator` Rust suite checks the showcase's explicit
no-theme-override caveat; the `radio_indicator` browser suite tests native radio
hosts, not a themed Selector.

**BLOCKED (RadioIndicator:09):** approval to expand the allowed edit scope to
`src/theme/component.rs` (registry input/context), `src/lib.rs` (public exports),
and `src/selector/with_options.rs` (resolve the check slot and mount it in both
states), plus the other production check-slot owners
`src/tab_list/tab_menu.rs` and `src/tokenizer/bottom_sheet.rs` for the pin's
by-name replacement across hosts. The current Selector still constructs its
inline check icon only when selected. A private registry under `src/indicator/`
cannot change those owners or install the named recipe through the actual theme.
No disconnected registry or placeholder implementation was added.

No pinned-appearance claim is made. Such evidence additionally requires
reproducible rendered reference captures at the pin (fixed browser version,
viewport, device scale, theme and interaction state) and an executable comparison
against actual Rust output images. Those references are not supplied; the DOM
and computed-style assertions are not visual comparisons.

Standalone rustfmt, Node syntax checking of the existing browser suite, JSON
validation and `git diff --check` ran. Cargo and Chrome were intentionally not
run; the coordinator must execute the declared suites. No manual device or
spoken-output verification is claimed.

## Verification-only items

PR #241 (`5f3a872`) passed full CI and eleven integrated Chrome suites, including the previous version of `tests/radio_indicator.browser.mjs`. The new SSR assertions and real-host browser assertions were not run in this queue; the coordinator runs the Rust and Chrome checks. Manual AT is still needed to verify a single announcement of the native radio's name and applicable selected/disabled state. Forced-color raster visibility and comparison to rendered upstream remain open; neither CSS computation nor a Chrome accessibility tree substitutes for those checks.

## Blocked implementation items

- **05 publicly supported passthrough:** The pinned type excludes `role`, `tabIndex` and naming attributes, even though a React spread can still forward them. Rust's existing `GlobalAttributes` passthrough remains unchanged; narrowing a public API needs approval. Do not pass a role, tab stop or interactive child to the indicator.
- **06, 08, 09 theme-installed replacement:** Registry resolution belongs under `src/indicator/`, but the theme currently only provides stylesheet scoping and the theme/host changes are outside this assignment. Required files for the named recipe paths are `src/theme/component.rs` (theme registry input/context), `src/lib.rs` (public API exports), `src/checkbox_input/component.rs` (checkbox slot), `src/selector/with_options.rs` (resolve and mount the check slot in both states instead of the inline selected-only icon), and `src/radio_list/radio_list_item.rs` (whole radio replacement). Other existing slots would need the same wiring in `src/dropdown_menu/dropdown_menu_checkbox_item.rs`, `src/dropdown_menu/dropdown_menu_radio_item.rs`, `src/tab_list/tab_menu.rs`, and `src/tokenizer/bottom_sheet.rs`. No local registry was added that the production hosts cannot use.

## Closure-05 follow-up (agent-01)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before adding tests. Re-fetched the pinned
`RadioIndicator.tsx`, `Indicator.doc.mjs`, and `types.ts`; their Git blob hashes
match the inventory above. Production code, examples, and styles are unchanged.

Added `every_radio_state_is_decorative_and_disabled_is_only_visual` to test both
states, both sizes, and disabled/enabled roots: one protected hidden span, no
input, role, tab stop, semantic checked/disabled attributes, or emitted keyboard
attributes. `radio_visual_can_draw_where_the_default_unchecked_check_draws_nothing`
compares SSR output of the default unchecked check and radio: the radio retains
its circle without a dot. This is **not** a registry integration test.
`showcase_distinguishes_css_restyling_from_family_replacement` asserts the two
restyle selectors, the BrandCheckbox link, and the explicit no-theme-installation
caveats. These assertions protect recipe documentation, not runtime replacement.
The existing `radio_indicator` browser suite now also checks every standalone
circle for hidden-span semantics, `tabIndex === -1`, and absence of interactive
descendants. Existing computed hover/motion/forced-color and native-host keyboard
assertions remain in that executable suite.

Only standalone rustfmt, Node syntax checking, and `git diff --check` ran here;
Cargo and Chrome were intentionally not run. Coordinator execution is required
for all new SSR/browser assertions. No spoken output, device testing, raster
comparison, or additional visual parity is claimed.

Still **BLOCKED**, with prerequisites:

- **05:** Approval to narrow the existing public `GlobalAttributes` API (especially
  `role`/`tabindex`), followed by an implementation within an approved API scope.
  A real manual AT session must record the owner's name/state announcement.
  The coordinator must run the existing native-host keyboard/focus assertions.
- **05 appearance:** Reproducible rendered upstream reference captures at the pin
  (including forced-color raster, fixed Chrome version, viewport, device scale,
  theme and interaction state), plus an actual output-image comparison test.
  No such captures are supplied; DOM or computed-style assertions do not close
  this item, and no synthetic reference was substituted.
- **06/08:** Approval to edit the theme context/public exports and owning control
  files listed above. A private registry under `src/indicator/` alone cannot
  install `indicators.radio`, `indicators.check`, or `indicators.checkbox` in the
  real hosts. Family-level replacement and its installed BrandCheckbox recipe
  therefore remain unimplemented, not extra radio states. The pin's replacement
  recipe uses shallow `isRenderable`, not a nullish check; the linked Rust example
  uses explicit `Option<Element>` normalization and is only direct composition.

Integrator, against a separately started showcase:

```sh
SHOWCASE_URL=http://127.0.0.1:8121 node tests/radio_indicator.browser.mjs
```
