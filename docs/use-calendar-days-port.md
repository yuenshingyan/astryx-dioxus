# useCalendarDays

Compared with Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `Calendar/hooks/useCalendarDays.ts` (`9437e40c765aabdad0e473c3ee9f7d41653a65e8`), `Calendar/useCalendarDays.doc.mjs` (`795b3634f107115b4d2d10e63a8275a58a100501`), the calendar-system and PlainDate helpers, the weekday header resolver and generated CLDR table, and the Calendar-family Month Grid template.

## Implemented

- **01–02:** `UseCalendarDaysOptions::new(year, month)` requires calendar-relative numbers and a 1-based month ordinal. `week_starts_on` is `0` (Sunday), `1` (Monday), `2` (Tuesday), `3` (Wednesday), `4` (Thursday), `5` (Friday), or `6` (Saturday). The default grid contains six rows (42 cells); `has_variable_row_count: true` packs only the rows needed (Gregorian months need 4–6, the short Coptic or Ethiopic month 13 needs 1–2). Invalid week starts or month zero return an error; an ordinal past year-end is constrained to the last month.
- **03:** `CalendarSystem` accepts an identifier rather than defining a closed union. `gregory` (default), `iso8601`, `buddhist`, `roc`, and `japanese` need no Temporal. Buddhist year 2569 and ROC year 115 both select Gregorian year 2026; Japanese uses the Gregorian-aligned year, not the era year. Other identifiers need a host Temporal implementation that supports them. For example, with Temporal, Hebrew year 5784, month 13 starts on Gregorian `2024-09-04`; Coptic year 1739, month 13 has six days starting on `2023-09-06`, as does that year's corresponding short Ethiopic month. With no calendar support, the hook interprets the input as Gregorian and warns once per identifier and runtime in debug builds. The provider's calendar is not read.
- **04–05:** `days()` returns every cell in order with a Gregorian `PlainDate`, ISO date, `is_outside`, and the calendar-relative `day_number`. `weeks()` groups those same cells into rows of seven; `total_cells()` reports the flat length. Localized `day_names` start at the configured first weekday and don't affect the dates or their numbering. The pinned stand-alone CLDR names are used where available; otherwise browser Intl chooses abbreviated names if every name fits the source's four-grapheme budget, or the narrow names for the whole row. The hook returns data only. For a compact availability grid or mini calendar, use the headers as column headings and distinguish the filler days visually. Rendering, selection, keyboard handling, and semantics belong to the caller. Use `Calendar` for a date picker rather than treating the hook as one.
- **06 — Calendar-family Month Grid:** The December 2026 example uses the actual hook, a Sunday/Monday control, and a compact, captioned seven-column table. Filler days use the secondary text color and the table is noninteractive.

## Verification only

- **06:** The pinned hook doc has no named inline example. The pinned sources do contain associated template metadata: `packages/cli/assets/templates/blocks/components/Calendar/useCalendarDaysHookUsage.doc.mjs` (`ad867862a414f798b96a3ef8b59ed9f4969009fd`) names **useCalendarDays — Month Grid** and sets `exampleFor: 'useCalendarDays'`. Its source is `ea64469e289d9189a9b8db9ff2ad2a2bb2282f4a`. This differs from the checklist's no-associated-template wording; the checklist was left open and unchanged.
- Existing Calendar and RangeCalendar rendering, focus, and selection were inspected and left unchanged. The hook reuses their Gregorian month-length and first-weekday arithmetic.
- `tests/use_calendar_days.rs` exercises default and compact grids, all seven starts, real filler dates, leap days, row grouping, aligned calendar years, native fallback, locale-vs-numbering independence, and invalid options. A private layout test covers one- and two-row short-month padding. `tests/use_calendar_days.browser.mjs` covers the Week starts on control, table headings, row layout, filler color and semantics, plus the Intl and Temporal host adapters. Real alternate-calendar adapter checks run only when the test browser supports those calendars.
- Scoped formatting, JavaScript syntax, `git diff --check`, and direct Node adapter smoke checks passed; the smoke checks used Node Intl, missing Temporal, and a mock Temporal boundary. Rust tests/checks, browser tests, and CSS bundle verification were not run here. Manual comparison of the Month Grid against the upstream template (Typography, spacing, dark mode, and narrow layouts) and end-to-end Wasm checks with actual alternate calendars and debug warning counts remain open.

## Closure assignment useCalendarDays-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the commit itself changes Stack Toast verification, not this hook),
`docs/queue-recovery.md`, the current implementation, and the pinned upstream
hook, hook API doc, calendar-system helper and PlainDate helper. Requirements
01–04 already have implementation; no production behavior was changed.

Additional focused assertions:

- `provider_calendar_is_ignored_and_all_cells_keep_gregorian_fields` sets an
  explicit Buddhist provider calendar and a French locale with a Hebrew calendar
  extension. It asserts Gregorian defaults, French headers, six seven-cell rows,
  flat/grouped identity, and every cell's ISO/PlainDate/day number/outside flag.
- `unavailable_calendar_warns_once_per_identifier_in_development` uses an isolated
  child test process to assert actual fallback grid equality and exactly one
  diagnostic per unknown identifier in debug builds (zero in release builds).
- `short_month_row_counts_cover_every_week_start_and_fixed_mode` covers five- and
  six-day month layouts with all seven week starts, exact compact row counts,
  fixed 42-cell counts, inside-day numbering and outside boundaries. This is a
  Rust layout test, not a claim of native Temporal conversion.
- The executable Node host suite `use_calendar_days_closure.browser.mjs` compares
  bridge output against real Intl short/narrow names with a four-grapheme budget.
  It also verifies missing Temporal, rejected calendars, probe caching, late host
  replacement, calendar-relative month forwarding, Gregorian result fields and
  supported-host invalid-field errors using a mock only at the host boundary.
  The existing `use_calendar_days.browser.mjs` remains the actual browser suite;
  its real alternate-calendar checks are conditional on host support.

Ran: both Node host tests (passed), existing browser suite syntax check,
standalone rustfmt on the new Rust suite, and `git diff --check` (passed).
No Cargo, Chrome, server, manual device or spoken-output checks were run.
Coordinator execution is required for Rust and actual browser suites. These
requirements concern returned data, not pinned appearance; no visual parity is
claimed and the Month Grid appearance work remains outside this assignment.

### Integration assertion repair

The coordinator's Rust run exposed an incorrect year assertion in
`provider_calendar_is_ignored_and_all_cells_keep_gregorian_fields`: the fixed
December 2026 grid legitimately continues into January 2027. The test now checks
all 42 Gregorian date tuples explicitly by cell position (November 29–30,
December 1–31, January 1–9), and checks outside flags against the December cell
range. Production code is unchanged. Reviewed the pinned upstream hook and API
doc again: filler cells retain their actual Gregorian dates across year edges.
Standalone rustfmt and `git diff --check` passed for the repair; Cargo and Chrome
were not run, per assignment. Coordinator rerun is required.

## Closure assignment useCalendarDays-closure-05

Reviewed `AGENTS.md`, both calendar port notes, `docs/queue-recovery.md`, and
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier
changes only). Re-read the pinned hook and fetched its API doc and Month Grid
metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`; their Git blob IDs
match those listed above. Production behavior already exists and is unchanged.

- **05:** `defaults_to_sunday_first_and_six_rows_with_real_filler_dates` checks
  previous-year filler, January in-month and February filler date/ISO/number/flag
  tuples. `provider_calendar_is_ignored_and_all_cells_keep_gregorian_fields`
  checks every cell against explicit Gregorian tuples with French headers and
  an unrelated provider calendar. `provider_locale_controls_headers_but_not_numbering`
  checks Monday-first French headings with December day 1. Added
  `data_only_hook_leaves_rendering_and_picker_semantics_to_the_caller`: obtaining
  the data renders only caller-supplied output, with no table, button, grid role,
  tab stop or selected state inserted by the hook. The existing actual browser
  suite `use_calendar_days` asserts column scopes, caption, seven-cell rows,
  filler/in-month data and distinct text colors, absence of picker markup, and
  Sunday/Monday control round trips. These are data/DOM contracts, **not visual
  parity**. Selection, keyboard and accessible grid behavior remain caller-owned;
  use `Calendar` for a full picker.
- **06 — partially BLOCKED:** The pinned API doc has no `examples` field and
  documents compact availability grids / mini calendars. But the pinned template
  metadata explicitly names `useCalendarDays — Month Grid` and sets
  `exampleFor: 'useCalendarDays'`. Exact upstream `.doc.mjs` fixtures are retained
  in `tests/fixtures/use-calendar-days-closure/`. The executable Node test
  `pinned_docs_have_no_inline_examples_but_do_have_associated_template_metadata`
  verifies both Git blob hashes, imports the actual metadata, checks absence of
  hook inline examples, checks both use cases and the Calendar recommendation,
  and asserts the positive template association. It does not pretend the
  association is absent. **Prerequisite:** coordinator/requirement-owner approval
  to reconcile requirement 06's no-associated-template wording with the pinned
  source (or supply an authorized different reference). No template was removed
  and no checklist closure is claimed.

Ran `node --test tests/use_calendar_days_closure.browser.mjs` (all three tests
passed), existing browser suite syntax check, standalone rustfmt on the changed
Rust suite, and `git diff --check`. Cargo/Rust execution and actual browser checks
are deferred to the coordinator as requested. No Chrome, server, manual device,
spoken-output or appearance comparison checks were run. No pinned-appearance
claim is made by this assignment.

## Blocked

- **03–04, native host parity:** Native Rust has no JavaScript Temporal or Intl host. Nonaligned calendars use the documented Gregorian fallback. For locales outside the pinned weekday table, native uses English; matching the browser's additional Intl locale coverage in native SSR would require an approved locale data/formatting backend (e.g. dependencies in `Cargo.toml` and `Cargo.lock`, both outside the assigned paths). Applications hydrating native SSR should avoid using an alternate browser-only calendar or a browser-only weekday locale as first-render data unless they handle that mismatch.
