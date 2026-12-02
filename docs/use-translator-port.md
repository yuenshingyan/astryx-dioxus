# useTranslator checkpoint

Source: Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [`useTranslator.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/i18n/useTranslator.ts), its hook doc, `InternationalizationContext.ts`, `InternationalizationProvider.tsx`, `resolve.ts`, and the English fallback modules. The Rust table is a sorted projection of all 680 `defaultMessage` entries in the pinned `packages/core/locales/en.json`; the full table was compared with that source.

## Recovered behavior

- `use_translator()` takes no arguments. Its copyable handle identifies the nearest provider scope, reads current settings on every call, and can be reused in render, handlers, effects, and ordinary functions that run during the component's lifetime. The hook has no rendered output, CSS, or visual variants. Keys, locales, and argument contents are open-ended.
- `Translator::translate(key, values)` checks provider overrides, provider catalogs, and finally shipped English. Missing keys return themselves. `None` returns the unformatted pattern. The recovered formatter accepts named string, number, and Date (Unix milliseconds) arguments. Browser builds use `Intl` for numbers, plural categories, and standard date/time styles in the active locale, including for English fallback patterns. Malformed patterns and unsupported formats return the raw pattern rather than throwing.
- `UseTranslatorExamples` is registered and mounted in `examples/showcase.rs`. It adapts the upstream page-announcement example and compares render, effect, and handler behavior during a live language switch.

## Verification

- `tests/use_translator.rs`: `resolves_overrides_catalogs_and_english_in_the_nearest_scope` asserts exact and parent lookup, provider isolation, shipped English, and missing keys. `formats_shipped_numbers_nested_plurals_and_caller_values` asserts number formatting, nested plurals, offsets, ordinal and string selection, escaping, and verbatim patterns.
- `tests/use_translator.browser.mjs`: checks that a handle captured on mount compares equal to the current handle before and after the locale switch; compares catalog output with browser `Intl` number/date results and checks French plural selection; compares the English avatar overflow pattern with French number formatting. It also checks that the same captured handle works through an ordinary helper in an effect and click handler. `role="status"` and text assertions test the DOM, not spoken output. No visual comparison applies to the hook itself.
- The historical coordinator run passed both SSR tests at the saved checkpoint. Its browser run did not exercise translation because the fixture was not mounted. Cargo and Chrome were not run for this recovery; the coordinator owns the suite runs.

## Remaining blocker

Native builds still use English number/plural rules and leave date/time patterns unformatted. General FormatJS constructs such as arbitrary number/date skeletons are not implemented. Completing native active-locale and Date formatting and broader ICU parity requires approval to add an ICU MessageFormat runtime with locale data and permission to update the currently out-of-scope dependency manifests/lockfiles.
