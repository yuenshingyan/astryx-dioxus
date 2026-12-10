# InternationalizationProvider checkpoint

Audited against [the provider implementation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/i18n/InternationalizationProvider.tsx), its docs, spec, resolver, direction and calendar helpers, tests, and five CLI templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The provider is nonvisual; it owns neither the DOM `lang`/`dir` nor application locale state.

## Implemented here

- **03, 09, 16 (direction only), 18.** Optional `dir` is explicit or derived through `Intl.Locale.getTextInfo()` (including the older `.textInfo` form) on Wasm. Native Rust has no `Intl.Locale`; its limited fallback covers common RTL languages and explicit RTL scripts. Set an explicit direction for exact parity on hosts that differ. `InternationalizationProviderProps::get_locale_direction` returns the value for both the provider's `dir` and the DOM wrapper's `dir` (using `as_str()`). `LTR`/`RTL` on the same props type can force a direction. `use_direction()` on the props type reads the nearest provider, or LTR outside a provider. The showcase pairs `VStack` direction with the provider and draws the sparkline from ambient context, not from a DOM query. Pagination mirrors the order of its existing controls, not chevrons (see blockers).
- **04–06 (provider and consumer resolver only).** `calendar` accepts the existing `CalendarSystem` type and validates the documented 16 IDs. Unsupported IDs warn in debug builds and become Gregorian. The context preserves a valid request even if the current runtime cannot display it. The `InternationalizationProviderProps::use_calendar_system` consumer resolver applies explicit component selection before context and does not consult locale or its `ca` keyword. Gregorian-aligned calendars return without Temporal. The Wasm resolver probes the existing host Temporal bridge for other calendars; without support it returns Gregorian and warns once per calendar in debug builds. Native Rust has no Temporal host. This selection does not rewrite stored dates.
- **08, 11, 14–15 (catalog/switching patterns).** The showcase imports `src/i18n/locales/fr_fr.rs`, a compact Rust projection of all 365 `defaultMessage` values in the pinned Astryx `packages/core/locales/fr-FR.json`, and switches EN ↔ FR live. The existing typed local Portuguese Pagination catalog remains a separate example; regional lookup falls back to `pt` and changing back to English preserves the current page. The sparse override example switches locale and changes one DateInput placeholder without replacing its other messages. The shipped and override examples use DateInput (not Selector) to exercise a real context consumer.

## Verification-only behavior already present

- **01–02.** A required open-ended locale tag, optional string catalogs and sparse per-locale overrides, exact-to-parent lookup before per-component English, live catalog selection, and isolated nested provider scopes were already implemented. The Rust `MessagesByLocale` type accepts the compact generated shape and compatible local string maps. No ICU formatting or rich JSON adapter was added here; the separately saved `useTranslator` work is not duplicated.
- **07 (strings/no variants).** Date inputs and Timestamp already read localized strings; configured PowerSearch resolves caller-provided i18n keys. The provider has no size or color controls. This does not establish complete translation coverage in those components.

## Blocked outside assigned paths

- **08, 10, 14, 15 (Selector fidelity):** `src/selector/component.rs` uses a caller/default placeholder and doesn't consume `@astryx.selector.placeholder`. The DateInput examples above are alternatives, not Selector parity.
- **16 (chevron fidelity):** `src/pagination/component.rs` renders text-only Previous/Next buttons; there are no directional chevrons to verify. No chevron was added just for the demo.
- **05–07, 12–13, 17 (alternate calendar date display and named examples):** the following consumers must take the resolved calendar and preserve Gregorian ISO values through formatting, selection, parsing, and keyboard navigation. The date showcase examples are intentionally omitted until the real components support them.
  - Calendar: `src/calendar/component.rs`, `src/calendar/calendar_focus.js`, `src/calendar/range_calendar.rs`, `src/calendar/range_calendar.js`.
  - DateInput: `src/date_input/component.rs`, `src/date_input/typed_date.rs`, `src/date_input/locale.js`.
  - DateRangeInput and DateTimeInput: `src/date_range_input/component.rs`, `src/date_time_input/component.rs`, `src/date_time_input/native_display.js`.
  - Timestamp: `src/timestamp/component.rs`, `src/timestamp/timestamp.js`. PowerSearch: `src/power_search/date_zone.rs`, `src/power_search/date_zone.js`, `src/power_search/date_editor.rs`.
  - Schedule has no implementation in this checkout. Native server-side Temporal/polyfill support is not available with the current host; implementing a native runtime adapter requires an approved integration outside this queue.
- The existing `src/lib.rs` re-exports the provider and its props, but not a public i18n module. This change uses the re-exported props type for the direction and calendar helpers; root-level hook/helper/type exports require `src/lib.rs`.

## Closure assignment 01 (requirements 01–04)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md`; this assignment does not repeat the saved implementation.
Re-read the pinned provider, provider docs, `getLocaleDirection.ts`, and
`utils/calendarSystem.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No production change was needed for these four requirements.

- `open_ended_locale_resolves_exact_then_parent_then_english_per_key` adds SSR
  assertions for exact pt-BR precedence, pt-PT → pt, stripping a Unicode extension,
  zh-Hant-TW → zh-Hant, and sw-KE → English, including missing-key fallback and
  absence of provider-owned DOM direction/language.
- `omitted_catalogs_and_absent_provider_both_use_english` independently checks
  both rendered sections for English Previous/Next labels.
- The existing browser suite now switches the local catalog PT → EN → PT while
  retaining page 3, checks the unoverridden picker label after switching override
  locale, and compares context-derived canvas direction and the caller's wrapper
  direction against the running browser's `Intl.Locale` direction on EN → AR → EN.
- Existing direction SSR tests cover explicit LTR/RTL and omitted direction;
  `retaining_calendar_request_does_not_require_temporal` asserts exact preservation
  of all 16 documented calendar IDs. Existing resolver tests distinguish preserved
  requests from native display fallback when Temporal is unavailable.

Verification here: direct rustfmt on the new Rust test, JavaScript syntax check,
JSON parse, and `git diff --check` only. Rust and browser suites are declared in
`docs/closure-evidence/InternationalizationProvider-closure-01.json` for coordinator
execution; neither Cargo nor Chrome was run. This nonvisual provider assignment
makes no pinned-appearance, device, or spoken-output claim. Parent closure and
unrelated consumer/calendar/visual blockers below remain with the coordinator.

## Tests and remaining checks

`tests/internationalization_provider.rs` covers override precedence, English fallback, nesting, DOM absence, native direction (default, derived, explicit, script), and the calendar resolver (native default, locale keyword ignored, component override, unsupported calendar, and missing Temporal). A colocated test checks that every valid identifier survives provider normalization without Temporal. `tests/internationalization_provider.browser.mjs` covers live catalog and override selection, the picker's accessible name, page state retained across locale changes, real layout mirroring, and LTR → RTL → LTR sparkline redraws on the same canvas (computed direction, latest-point pixel, and clearing of the previous side). The sparkline redraws in a direction-dependent effect instead of relying on the canvas mounting again. Rust/SSR and browser execution are left to the coordinator.

Open manual and visual checks: compare the layout and canvas with the pinned examples, confirm translated accessible names and announcements with a screen reader, check cross-engine `Intl.Locale`/SSR hydration, and verify real date controls with and without the appropriate Temporal runtime once their calendar wiring exists. Chevron visuals and the Persian/Japanese/Buddhist date examples cannot be checked yet.

## Closure assignment 05 (requirements 05–08)

Reviewed the saved provider/resolver/catalog/showcase at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the recovery notes before
adding tests. Re-read upstream `InternationalizationProvider.tsx`, its
`.doc.mjs`, `useCalendarSystem.ts`, `utils/calendarSystem.ts`, the shipped-locale
CLI template, and `locales/fr-FR.json` at the pinned commit. Existing provider
behavior was retained; no production code or showcase was changed.

- **05 (resolver only):** existing
  `native_calendar_resolution_never_uses_locale_default_or_keyword` asserts
  absent-provider/default Gregorian, fa-IR and Unicode ca independence, nested
  reset, and component precedence. New
  `all_calendar_ids_resolve_without_native_temporal_and_component_override_wins`
  covers every supported identifier and a Japanese component override inside
  every provider calendar. Neither test proves real date-control formatting,
  parsing, or emitted ISO values under alternate calendars.
- **06 (native resolver only):** that new test asserts all five aligned calendars
  survive without Temporal, and all eleven others render Gregorian. Existing
  `retaining_calendar_request_does_not_require_temporal` checks normalization
  preserves all sixteen requests. Warning emission/deduplication and actual
  browser Temporal/polyfill behavior are not asserted by these tests. Native
  server integration still has no Temporal adapter.
- **07 (partial):** new
  `shipped_french_catalog_reaches_date_input_text_and_accessible_name` checks
  the real DateInput's French placeholder and calendar-picker accessible name,
  and absence of their English defaults. Existing browser assertions exercise
  the same shipped catalog on EN → FR → EN. Calendar strings and alternate
  calendar wiring for the named consumers remain incomplete; Schedule is absent.
  The provider remains nonvisual with no size/color variants; no appearance,
  screen-reader speech, or manual device parity is claimed.
- **08:** existing showcase imports the generated `FR_FR` projection and supplies
  both `locale` and `messages`. New
  `shipped_french_catalog_matches_every_pinned_default_message` compares all 365
  imported key/value pairs against an independently fetched pinned catalog
  projection, not a hand-authored subset. Reproduction and source SHA-256 are in
  `tests/fixtures/internationalization-provider-closure/README.md`. This proves
  catalog content, not exact appearance or Selector parity of the upstream demo.

BLOCKED for full 05–07: authorization to edit the consumer files listed above
(and implement the missing upstream-owned Schedule), plus an approved native
Temporal/polyfill integration, is required. Current allowed paths cannot wire
these real components. Full 06 additionally needs executable browser fixtures
for missing/supported/unsupported Temporal and warning assertions, and the
native adapter. No dependency was added or approval assumed. Pinned visual
comparisons require reproducible upstream and port captures plus an actual
output-comparison test; none is claimed here.

Checks run locally: direct rustfmt on the changed Rust test, exact Python
comparison of all 365 catalog pairs, JavaScript syntax check of the existing
browser suite, JSON parsing, and `git diff --check`. Cargo, Chrome, services,
and the shared checks were not run per assignment instructions. Declared suites
in `docs/closure-evidence/InternationalizationProvider-closure-05.json` are for
coordinator execution; parent checklist closure remains with the coordinator.

## Closure assignment 09 (requirements 09–12)

Read `AGENTS.md`, these port notes, and `docs/queue-recovery.md`; inspected the
saved provider/showcase/notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
before adding verification. Re-fetched and read `InternationalizationProvider.tsx`
and its `.doc.mjs` from upstream at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. No production or showcase changes
were needed for the behavior that already exists.

- **09:** new SSR test
  `derived_direction_matches_provider_context_and_caller_dom_wrapper` asserts
  EN, AR-SA and FA-IR wrapper direction equals the descendant context value,
  checks the caller-owned language, and counts exactly one DOM direction
  attribute (the provider adds none). Existing executable browser suite
  `internationalization_provider.browser` checks Pagination control bounding-box
  order reverses under RTL, page 3 survives, and the context canvas direction and
  wrapper direction equal host `Intl.Locale` through EN → AR → EN. These are
  behavior checks, not pinned visual parity.
- **10 — BLOCKED:** `src/selector/component.rs` still renders its literal/caller
  placeholder, never translating `@astryx.selector.placeholder`. Authorization
  to edit that consumer is required to support the pinned sparse locale-keyed
  Selector override. Existing DateInput override tests are not proof of this
  requirement; passing the text directly as a Selector prop would bypass it.
- **11:** new SSR test
  `typed_unshipped_local_catalog_falls_back_per_key_without_leaking_scope`
  supplies an explicitly typed `MessagesByLocale` local Swahili map, asserts
  sw-KE → sw next-label lookup, missing-key English Previous fallback, and
  English labels outside the provider without catalog leakage. Existing
  `internationalization_provider.browser` tests the typed local Portuguese
  showcase PT → EN → PT while keeping page 3. No shipped catalog is imported
  by either local example.
- **12 — BLOCKED:** `src/calendar/component.rs` is explicitly Gregorian, uses
  Gregorian month/grid arithmetic, and never consumes the calendar resolver.
  Authorization to edit the Calendar implementation and its navigation helpers
  (including `src/calendar/calendar_focus.js`) is required, together with an
  approved browser Temporal/polyfill fixture for Persian date conversion.
  A resolver-only Gregorian fallback assertion cannot establish Persian display
  or Gregorian ISO selection/storage. No fake Persian example was added.

No pinned-appearance claim is made: reproducible pinned upstream and port
captures plus an executable output comparison are still required for that
claim. No device checks or spoken-output checks were performed. Local checks:
standalone rustfmt, JavaScript syntax, evidence JSON parse, and diff whitespace.
Cargo, Chrome, background services, and shared suites were not run, per task
instructions; the JSON declares executable suites for coordinator execution.
Parent closure remains with the coordinator.

## Closure assignment 17 (requirements 17–18)

Read `AGENTS.md`, these notes and `docs/queue-recovery.md`; reviewed the saved
showcase and port notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before
adding verification. Fetched and read the pinned provider, provider docs,
`useDirection.ts`, `InternationalizationProvider04Calendar.tsx` and
`useDirectionHookUsage.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production code and showcase were left unchanged.

- **17 — BLOCKED:** the pinned template switches Gregorian/Japanese/Buddhist
  calendars around a shared ISO value (`2026-10-30`) used by Calendar and
  DateInput. Current `src/calendar/component.rs` uses Gregorian month/grid
  arithmetic and labels; `src/date_input/locale.js` explicitly formats and parses
  Gregorian dates. Neither consumes the provider's calendar resolver. Existing
  `all_calendar_ids_resolve_without_native_temporal_and_component_override_wins`
  verifies aligned calendar resolution and non-aligned native fallback only,
  not real alternate-calendar control output or shared-value interaction.
  Authorization to edit `src/calendar/` and `src/date_input/` (including
  formatting/parsing/navigation helpers) is required. Japanese and Buddhist
  need no Temporal dependency; broader non-aligned calendar verification needs
  approved supported/missing Temporal fixtures in browser and server hosts.
  No placeholder calendar demo or resolver-only fidelity claim was added.
- **18 (behavior):** the existing showcase reads ambient context in Sparkline
  and redraws the same canvas on EN → AR → EN. Existing browser assertions check
  host `Intl.Locale`, wrapper/computed/context direction, latest-point alpha and
  clearing of the opposite side. Added full bitmap comparisons asserting RTL
  differs from initial LTR and the LTR round trip restores the drawing (with the
  rasterization tolerance documented below). New SSR
  `ambient_direction_uses_nearest_provider_not_dom_direction` checks default LTR
  inside a DOM RTL wrapper, outer derived RTL, nested explicit LTR despite DOM
  RTL, and restored outer RTL scope. These tests verify behavior without
  modifying the implementation.

**Pinned appearance remains BLOCKED:** reproducible captures of the pinned
upstream and port plus an executable reference-output comparison are required.
The bitmap round-trip is a redraw regression check, not an upstream comparison.
The current sparkline insets its x endpoints by 4px whereas the pinned source
uses 0/width, and the pinned canvas has a border and radius absent in the port;
no exact appearance parity is asserted. No device or spoken-output checks were
performed. Parent closure remains with the coordinator.

Local checks: standalone rustfmt on the changed Rust suite, Node syntax check,
evidence JSON parsing and `git diff --check`. Cargo, Chrome, background services
and shared suites were not run per assignment; the evidence declares existing
executable suites for coordinator execution.

### Assignment 17 integration repair

The coordinator's check at `03e3fe1b4b7072f9c63bd4192b3168ce0d995b4a`
passed both declared Rust suites but failed the exact RGBA round-trip assertion.
The logged differences include edge alpha and unpremultiplied color rounding;
canvas readback can change raster backends, so byte identity is not a stable
contract. Production drawing remains unchanged. `assertSameCanvasDrawing` now
compares every pixel in both directions using premultiplied RGBA, a one-pixel
neighborhood and a maximum per-channel difference of 32/255. This allows local
antialiasing variation without averaging away a missing or displaced segment.
The existing latest-point, cleared-opposite-side, direction and identity checks
remain exact. This is still only a redraw regression check, not pinned parity.

Local repair checks: Node syntax check, synthetic comparator checks (identical
and edge-jittered output accepted; blank, mirrored, missing-segment and wrong-color
output rejected), evidence JSON parse and `git diff --check`. Cargo and Chrome
were not run; combined-suite execution remains with the coordinator. Requirement
17 and pinned appearance prerequisites above remain BLOCKED.

### Assignment 17 second integration repair

The check log for checkpoint `bbb688e2530912fd59a62fd21d0323bab780aa15`
again passed the Rust suites but rejected the canvas round trip near (141, 15).
The previous per-pixel coverage tolerance was still raster-backend-sensitive.
`assertSameCanvasDrawing` now compares stroke support bidirectionally: each
pixel with alpha at least 32 must have a pixel within one pixel in the other
bitmap with alpha at least 32 and RGB channels within 8. Coverage magnitudes
are deliberately not compared; the low-alpha fringe is ignored. The reference
must contain visible stroke pixels. This checks geometry and color, not identical
antialiasing or pinned upstream appearance. Endpoint alpha, opposite-side
clearing, canvas identity, direction and RTL bitmap-difference assertions remain.
No production code changed.

`assertCanvasComparatorRegressionCases` runs before the browser checks. It accepts
identical output and a one-pixel shift with coverage changed from 255 to 80;
it rejects blank output, a missing segment, a mirrored stroke, a two-pixel shift
and a wrong-color stroke. Local checks: these synthetic cases executed under
Node without importing the browser harness, Node syntax, evidence JSON parsing
and diff whitespace. Cargo, Chrome and shared suites were not run. Coordinator
browser execution is still required; no passing browser result is claimed.
Requirement 17 and pinned-appearance blockers remain unchanged.

## Closure assignment 13 (requirements 13–16)

Read `AGENTS.md`, these notes and `docs/queue-recovery.md`; reviewed the saved
showcase and notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before changing
anything. Fetched and read the pinned provider, its docs (including the shared
Japanese date example), and CLI templates 01–04 at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior and
showcase were retained.

- **13 — BLOCKED:** Calendar still uses Gregorian month/grid arithmetic and
  DateInput does not pass a calendar to formatting/parsing. Japanese resolver
  coverage is not evidence of Japanese date display or shared controlled ISO
  updates. Authorization to edit `src/calendar/` and `src/date_input/`, including
  their formatting, parsing and navigation helpers, is required. Japanese itself
  does not need a new Temporal dependency. No nonfunctional example was added.
- **14:** existing browser assertions check shipped French text and picker names
  on EN → FR → EN; added an assertion that the same input node survives the
  round trip. Existing catalog reference test compares all 365 pinned messages.
- **15:** new
  `single_key_override_preserves_shipped_catalog_and_other_locale_defaults`
  asserts exactly one override key, its rendered French placeholder, the
  unoverridden shipped French picker name, and unaffected English defaults.
  Existing browser checks exercise the showcase override EN → PT → EN.
  For both 14 and 15, DateInput demonstrates the provider contract, not the
  pinned Selector recipe: full recipe fidelity remains blocked on authorization
  to implement placeholder translation in `src/selector/component.rs`.
- **16 (partial):** extended the existing browser suite to assert the direction
  owner is the VStack/Stack root, advance page 3 → 4 while RTL, switch back to
  LTR, compare bounding-box order again, and preserve page 4. Provider/context
  direction SSR assertions already exist. **Chevron mirroring is BLOCKED**:
  `src/pagination/component.rs` has text-only controls; authorization to port
  directional icons in that consumer is required.

Evidence: `docs/closure-evidence/InternationalizationProvider-closure-13.json`.
Local checks passed: standalone rustfmt, Node syntax check, JSON parse and
`git diff --check`. Cargo, Chrome, background services and shared suites were
not run, as instructed; declared executable suites await coordinator execution.
No pinned visual parity, manual device or spoken-output claim is made. Visual
parity needs reproducible upstream/port captures and an actual output comparison,
not these DOM/geometry assertions. Parent closure stays with the coordinator.
