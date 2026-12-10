# Calendar: single-month Gregorian checkpoint

`src/calendar/` renders a controlled single-date selection in a Sunday-first Gregorian grid. The caller supplies the initial visible date and can set inclusive minimum and maximum dates. Month buttons change the visible month without moving focus away from the button. One day in the visible month is tabbable. Arrows move focus without changing selection, including across month boundaries. Home/End move focus to the first/last enabled day in the rendered row without changing selection or paging to another month. PageUp/PageDown move by a month; Shift with either key moves by a year. Paging clamps to the target month's last day and leaves the current focus unchanged if the result is outside the configured bounds. Enter or Space activates the focused day through its native button.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Calendar/Calendar.tsx` (`610004213e14fd584121dbfcc607aa236f22e9f3`), its spec (`5a9f76da658e3887b4816d6408c4a1feed6dd29f`), and the showcase (`6fc15d4fa7e8782981050415bb249be76fa104b3`). The showcase retains the April 15, 2026 initial selection and adds bounds to exercise unavailable dates.

After integrating the earlier checkpoint with the split stylesheets, the CSS bundle check, all five Rust checks, and the Calendar, Date Input, and showcase-navigation Chrome suites passed. The Calendar suite checked the accessible grid name, weekday alignment, roving tab stop, Enter selection, RTL horizontal navigation, inclusive date bounds, and focus retention on month navigation. The keyboard follow-up passed the same checks, with Chrome coverage for cross-month RTL arrows, month and year paging, February clamping, and blocked destinations.

## Selection naming follow-up

The focused day button now includes “selected” in its accessible name when it matches the controlled `value` (upstream AR1). The gridcell still carries `aria-selected`, and unselected days keep their date-only names. This follows the existing English date-label path; localized date and selection labels are not ported. The existing bounded showcase already demonstrates changing selection. SSR tests cover selected and empty states; the browser suite now also checks the initial accessible name and that Enter transfers the selection suffix to the new date. Those browser assertions were not run in this follow-up.

**First-weekday blocker:** Upstream `weekStartsOn` accepts a Sunday-based index or a three-letter weekday name and controls weekday headers, date placement, and the week used for Home/End. Adding a defaulted Rust prop would still add a field to the exported `CalendarProps`, breaking existing struct literals and exhaustive destructuring. No existing Calendar prop carries this setting, and a new wrapper/provider would require approval. The header and grid remain Sunday-first.

## Weekday headers and row navigation

The English header now shows `Sun` through `Sat`, with full weekday names retained for assistive technology (the English portion of upstream DD1). Home/End use the rendered row to find the first/last enabled day, skipping both empty cells and dates outside the bounds. This matches the row behavior in upstream `useGridFocus.ts`, including logical order in RTL. The Calendar source, spec, English API docs, showcase, and supporting focus/layout sources were checked against the pinned tree's blob IDs. The focused Calendar SSR suite covers the header order and names; the existing browser suite contains the new row cases but was not run for this follow-up.

## Calendar-only follow-up

Compared the component, Calendar hooks, API docs, and named templates against the pinned `476a3153417dbf75c565f7df05b0784e94ddd59e` tree and checked their blob hashes. The saved `Calendar — Single` example and the `RangeCalendar` used by Date Range Input were already in this worktree. `RangeCalendar` is an internal picker with selection owned by Date Range Input; it is not the public Calendar range mode and was left unchanged.

### Implemented

- **Calendar:03 (automatic opening):** Omitting `default_focused_date` opens on the controlled selection, else on the client's local today. Neither path changes the selected value. Both clamp the opening focus to inclusive bounds. When today is needed, SSR and the first hydration render leave the calendar busy without guessing a date. Explicit `default_focused_date` still seeds internal navigation, and the `CalendarProps` field remains a `String`.
- **Calendar:04 (outside days default):** Adjacent-month dates fill the six-row grid. They use their own date labels and ISO values, cannot receive roving focus or selection, and are dimmed. Cells beyond supported ISO years `0001`–`9999` remain empty. The grid still hides week numbers by default.

### Verification only

- **Calendar:01–02, 05, 08 (existing subset):** Single selection, one visible month, controlled empty selection and the change callback, English Sunday-first headers and Home/End row behavior, and inclusive min/max already existed.
- **Calendar:12 — Calendar:** The existing controlled April 15, 2026 showcase uses automatic opening now. It retains the extra min/max bounds used by the browser regression suite.
- **Calendar:13 — Single:** The existing January 15, 2026 showcase ports `CalendarSingle.tsx` (blob `3d852e47c58b2b4af9b42120f2aa2ec4a0d71aa6`). Upstream supplies January 1 without a focus-change handler, so the example uses `default_focused_date` while keeping internal paging. Browser assertions now exercise its summary update.

Formatting, JS syntax, local-date smoke checks (including leap day and a UTC/local date difference), and `git diff --check` passed. Rust build/SSR checks, browser verification, and regeneration of `assets/astryx.css` are coordinator-owned and were not run here. No checklist entries were changed.

### Blocked

- **Calendar:01–04, 08, 10–11, 14 (remaining):** Missing public configuration for range mode, two months, uncontrolled selection, controlled visible focus and `navigateTo()`, hiding outside dates, compact rows, ISO week numbers, custom date predicates, inclusive range spans and anchor cancellation. Adding fields to `CalendarProps` would break struct literals and exhaustive destructuring. An approved additive entry point would require exports in `src/lib.rs`, which is outside this assignment. The Constraints, Range and Two Months templates need these capabilities; Date Range Input is not a substitute.
- **Calendar:05 (remaining):** The public first-weekday choice still needs an approved compatible API. The grid remains Sunday-first.
- **Calendar:06–07:** The existing provider carries locale and messages, not calendar configuration. Provider inheritance needs work in `src/i18n/internationalization_provider.rs`, `src/i18n/internationalization_context.rs` and `src/i18n/mod.rs`. Alternate-calendar month/year math and naming still need a matching server/client engine or the documented Gregorian fallback. Any new Rust dependency would require approval and a change to `Cargo.toml` (and `Cargo.lock`).
- **Calendar:09, 15–17:** The Persian view needs explicit calendar selection plus the days and navigation hooks sharing `visibleCalendarMonths`. The Hotel Booking Range, Month Grid and Month Pager templates need the separately owned Calendar hooks and their exports in `src/lib.rs`; the Month Grid also needs the first-weekday choice. None was replaced with a showcase-only imitation.

## Calendar-closure-01 review

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before adding coverage. The saved and current `src/calendar/component.rs` are byte-identical (SHA-1 `5020dc63a8f6183c61aba13e8e9ca8ca8e4db0fd`). Re-fetched pinned `packages/core/src/Calendar/Calendar.tsx` and `Calendar.doc.mjs`; Git blob hashes are `610004213e14fd584121dbfcc607aa236f22e9f3` and `0a90586ea1b6dce2cc78991b3a657c74c9be07d9`. The source defaults and controlled/uncontrolled branches confirm the missing capabilities below. No production component or public API was changed.

Added `calendar_closure` SSR assertions for one grid with explicit controlled `None`, fixed six rows in four/five/six-week months, seven headers with no week-number column, and clamped opening focus without selecting the bound. The `calendar-controlled-empty` showcase fixture and `calendar_closure.browser` check that callbacks report ISO selection without accepting it, external value changes set/clear selection, and month navigation retains the caller-owned value. Existing `calendar` suites cover accepted changes, selected-date opening, client-local today clamping, outside days and keyboard navigation.

These assertions are behavioral, not appearance evidence. No reference raster or output comparison was added, and no visual parity, device checks or spoken output is claimed. JS syntax, standalone rustfmt and diff checks were run; Cargo and browser execution were deliberately deferred to the coordinator.

### Integration readiness repair

The coordinator's check at `8f82b4abb6888e27a4b7ba8a787f971a7f819712` passed both Rust suites and `calendar.browser`, but `calendar_closure.browser` threw at its first readiness poll: the fixture root was not yet mounted after `Page.navigate`. The initial expression now uses optional chaining on the root, so the existing polling helper can wait for the grid instead of throwing. Production code and all subsequent selection assertions are unchanged. Node syntax checking and a Node VM check of the actual readiness expression passed for an absent fixture, a fixture without a grid, and a mounted grid. `git diff --check` passed. Cargo and Chrome were not run; full browser verification remains coordinator-owned.

**Still BLOCKED (Calendar:01–04):** Public Calendar remains single-date/one-month only, with no uncontrolled default value, controlled visible focus/change callback, imperative handle, outside-day toggle, compact rows or ISO week-number option. `value: Option<String>` cannot distinguish omitted value from controlled empty. Completion requires approval of a compatible public configuration/selection/handle design (or approval to break existing `CalendarProps` literals), plus scope for any required public exports in `src/lib.rs`. The internal Date Range Input picker and independently configurable hooks do not implement these public Calendar contracts. The first-weekday API remains unchanged and still requires its separate approval. No requirement is marked fully closed by this review.
