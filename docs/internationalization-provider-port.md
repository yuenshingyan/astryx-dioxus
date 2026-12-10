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
