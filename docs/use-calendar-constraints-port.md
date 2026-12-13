# useCalendarConstraints

Compared with Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `Calendar/hooks/useCalendarConstraints.ts` (`67b37963eaa15863a8a9b6ffa70869f58ade14e2`), its test (`8cbe432fcfb98dfc8c3933c54e8ac50de3032f3e`), and `Calendar/useCalendarConstraints.doc.mjs` (`20974d40eda68e1e161d1918c3da2d4b85c3829e`). Also reviewed the PlainDate utilities and Calendar's range activation handler.

## Implemented

- **01–02:** `UseCalendarConstraintsOptions` combines optional inclusive ISO bounds, `PlainDate` anchor, inclusive day counts, and custom predicates. Span rules are inactive without an anchor. Every predicate must allow the candidate; cells outside the configured bounds or span skip the predicates entirely.
- **03:** Spans use Gregorian civil days in either direction, independent of elapsed time and daylight saving. The minimum span never disables the anchor itself; bounds, the maximum span, or a predicate still can. The caller owns activation: after checking `is_date_disabled`, a picker with a minimum above one must reject activating the anchor again as a range end. For example, clear the in-progress anchor on that activation, as upstream Calendar does. Set `range_anchor` only while choosing the second endpoint and clear it when the range completes or is cancelled.
- **04:** `CalendarConstraints` returns parsed `min_date` and `max_date` (or `None`) and exposes `is_date_disabled`. Malformed `YYYY-MM-DD` bounds and invalid anchors return an error; invalid candidate dates are disabled. The hook is stateless and uses no UI styles or Dioxus context. Each predicate receives a fresh native JavaScript `Date` in the local time zone on Wasm. On native Rust the argument offers the same four civil-date getters (`get_full_year`, `get_month`, `get_date`, `get_day`), without a JavaScript instant or time zone. The native equivalent doesn't model browser time-zone anomalies such as a locally skipped date.
- **05:** In a bespoke scheduling grid or range picker, combine a recurring closure (e.g. `|date: CalendarConstraintDate| date.get_day() != 1.0` for Mondays) with a separate rule that checks local year, zero-based month, and day against a set of holidays, blackout dates, or sold-out days. Fetch availability outside the hook and close over the already loaded data. These checks run synchronously per candidate, not as asynchronous booking validation. The predicate checks the candidate endpoint only; validating every day inside a completed stay is a separate caller policy.

## Verification only

- The existing `Calendar` and internal `RangeCalendar` behavior was left unchanged. The hook reuses their Gregorian arithmetic. There is no named inline example in the hook's English API page. The pinned tree does contain a Calendar-family **useCalendarConstraints — Hotel Booking Range** template (`packages/cli/assets/templates/blocks/components/Calendar/useCalendarConstraintsHookUsage.doc.mjs`, blob `15c51ecaf813a11dbd96cc2388b72b4852c8b6ea`) with `exampleFor: 'useCalendarConstraints'`, despite the hook checklist wording. That template is listed under Calendar and is outside this hook-only assignment; the checklist remains open and unchanged.
- `tests/use_calendar_constraints.rs` covers returned bounds, inclusive edges, anchor-inactive spans, spans in both directions across leap day, the minimum's anchor exception, predicate composition and short-circuit order, civil weekday and date fields, and invalid input. The hook has no DOM or layout behavior. Scoped formatting, `git diff --check`, and JavaScript syntax passed. A Node smoke check in UTC and America/Los_Angeles verified the adapter returns independent native Dates with local date fields and preserves years below 100. Native Rust tests and the end-to-end Wasm build were not run here; browser-side Rust-to-JavaScript binding verification remains open. No hook-specific visual comparison is needed.

## Closure evidence: useCalendarConstraints-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding tests. Re-read the pinned upstream
hook, its tests, and API documentation at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing implementation
already satisfies requirements 01–04; production code is unchanged.

- Existing executable Rust suite `use_calendar_constraints` retains its inclusive
  bounds, leap-day bidirectional span matrix, anchor exception, predicate order,
  and invalid-input assertions.
- New Rust suite `use_calendar_constraints_closure` asserts independent optional
  bounds, clearing the anchor without losing bounds/predicates, the minimum-only
  anchor exception, and synchronous re-evaluation against current caller data.
  The hook deliberately leaves rejection of a second anchor activation to the
  caller; these tests do not claim to test a public range picker.
- `tests/use_calendar_constraints_closure.browser.mjs` is Node-executable and
  tests the actual production JavaScript adapter, not a DOM fixture or Wasm
  binding. `adapter_returns_native_dates_with_local_civil_fields` compares native
  Date fields across leap day, DST transitions, and year 42;
  `adapter_allocates_independent_mutable_dates_for_each_predicate` checks mutation
  isolation. Both passed under `TZ=UTC` and `TZ=America/Los_Angeles` with
  `node --test tests/use_calendar_constraints_closure.browser.mjs`.
- Scoped `rustfmt --edition 2024 --check` and `git diff --check` passed. Cargo,
  Chrome, and all shared suites were not run, per assignment. Native Rust test
  execution and end-to-end Wasm binding verification remain coordinator-owned.
  This stateless hook has no appearance to capture; no visual, manual-device,
  or spoken-output verification is claimed. Parent closure is unchanged.

## Closure evidence: useCalendarConstraints-closure-05

Reviewed `AGENTS.md`, the port notes, `docs/queue-recovery.md`, and the saved
hook notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending tests.
The pinned upstream hook, tests, and API documentation were re-read and their
Git blob hashes verified. The Hotel Booking template source was also read and
verified as blob `72677b3fe5d0ef36fabd773b60bc49dc9ebf4f16`; its metadata hash is
recorded above. The API page has no named inline examples, but the literal claim
that there are no associated templates is contradicted by that metadata.
This assignment verifies the documented hook patterns, not Calendar's separately
owned template rendering or picker interaction. Production code is unchanged.

In executable Rust suite `use_calendar_constraints_closure`:

- `scheduling_rules_combine_recurring_closures_with_exact_unavailable_dates`
  asserts all five June 2026 Mondays are disabled, alongside distinct loaded
  holiday, blackout, and sold-out dates. Neighboring open dates remain enabled;
  the same day number in another month or year does not match an unavailable date.
- `bespoke_range_availability_combines_season_span_and_weekly_closures` uses the
  pinned template's June 5–25 season, closed Mondays, and eight-day inclusive
  span (seven nights). It asserts unrestricted eligible starts before anchoring,
  the exact span edge and rejection beyond it, retained closures and bounds,
  and restored season availability after clearing the anchor. An enabled endpoint
  beyond a closed Monday explicitly demonstrates that interior-date validation
  remains caller-owned. This is a hook contract test, not a rendered range picker.
- Existing `every_cell_check_runs_predicates_synchronously_against_current_caller_data`
  asserts immediate availability changes from caller-owned loaded data and one
  predicate invocation per check; no network work is introduced in predicates.

The existing Node-executable adapter suite `use_calendar_constraints_closure`
passed in UTC and America/Los_Angeles: native local civil fields (including DST
and year 42) and independently mutable Date instances are compared explicitly.
It does not execute the Rust/Wasm binding. Scoped rustfmt and `git diff --check`
passed. Cargo, Chrome, shared checks, and Rust test execution were not run per
assignment; the coordinator owns those runs. There is no hook appearance or DOM
to capture, and no visual parity, manual-device, or spoken-output claim is made.
Checklist and parent closure remain unchanged.

## Blocked

- None for the assigned hook. Native Rust cannot supply a JavaScript object; the native civil-date fallback is documented above.
