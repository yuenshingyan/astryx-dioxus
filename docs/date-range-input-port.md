# DateRangeInput: Gregorian calendar picker

Source review: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, including `DateRangeInput/DateRangeInput.tsx` (blob `2f219186e165500e35270b867a73639a7825b613`), its English doc, the three template docs and implementations, `hooks/useInputStatusIcon.tsx`, `i18n/useCalendarSystem.ts`, and `utils/calendarSystem.ts`.

## Implemented in this pass

- **01:** Tooltip status now uses the matching severity glyph and accessible name on a focusable button, with the shared tooltip presentation and a description on the range trigger. Detached status keeps its glyph in the detached message rather than duplicating it in the control.
- **06, 08:** The calendar glyph is also a toggle, without adding a sequential tab stop. Preset/sidebar sizing and divider behavior follow the source's wrapping layout; the shared Popover supplies the viewport cap and scrolling.
- **09:** The existing controlled optimistic transition and spinner now announce loading through the shared announcer. The tooltip bridge for the disabled reason no longer redeclares the runtime constant already provided by the concatenated controller.
- **04, 11:** Required speech follows form optionality. Native button attributes and listeners target the main trigger; the component keeps its owned button type and state semantics. Click and mounted listeners supplied via the raw attribute builder are composed with internal handlers, with internal behavior first. Locked activation does not call the caller's click listener. Container styling targets Field (and is ignored in horizontal-label forms and input groups), and control styling targets the box.

## Existing behavior; verification only

- **01–02, 04–09:** The existing controlled picker already has the three sizes, status severities and placements, field options, month counts and week-start adapters. It accepts exported Gregorian ISO `DateRange` or `None` and emits `None` on clear. It has no typed entry or uncontrolled API. Draft dates and presets share endpoint and inclusive-span checks. A repeated start commits one day when allowed or cancels the draft otherwise. New limits do not rewrite caller-owned values.
- **12–14:** All three named patterns were already present and match the source template structure: dual-month picker with presets, analytics/report presets, and error/warning/success validation. Fixed example dates keep the inclusive spans and make the showcase reproducible. A separate collapsed example exercises constraints, caller click handling, controlled async rollback, and disabled/status explanations.
- The new SSR and browser assertions are pending coordinator execution. Rust compilation, rendering, keyboard/dismissal, responsive geometry, tooltip interactions, and source visual parity are not verified here. No browser, background service, Rust build, or CSS bundle regeneration was run in this task. The checklist remains open.

## Closure follow-up: DateRangeInput-closure-09

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before editing. That commit changes only Stack Toast's
verification target; it contains no DateRangeInput recovery patch to reapply.
Re-read the pinned DateRangeInput implementation and
`DateRangeInputShowcase.doc.mjs`/`.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e` via raw GitHub source.

No production, showcase, or CSS changes were needed for 09/11. Existing browser
suite `date_range_input` already gates async completion on `on_change` having
reported the same Gregorian range, observes optimistic text while pending and
controlled rollback on completion, and verifies that caller `prevent_default`
cannot stop opening (both typed and raw click handlers run). Its mounted-listener
output verifies the trigger reference path. Extended it with explicit pending
spinner/clear/focus/aria-disabled assertions, blocked calendar-icon activation,
and real pointer-hover tooltip checks separately from focus checks.

New SSR suite `date_range_input_closure` adds
`loading_keeps_the_trigger_focusable_and_replaces_clear_with_spinner` and
`container_and_control_styles_do_not_leak_to_the_native_trigger`. Existing suite
`date_range_input` also checks trigger base attributes and owned button semantics.
These are executable suites declared for coordinator execution, not test-pass
claims. Only `node --check tests/date_range_input.browser.mjs`, standalone
`rustfmt --check tests/date_range_input_closure.rs`, and `git diff --check` were
run locally; Cargo and Chrome were deliberately not run.

**10 remains BLOCKED:** this component has no calendar resolver or formatter;
Gregorian ISO text alone is not the documented Temporal fallback. The prerequisite
is coordinator-approved shared Calendar/i18n/calendar-system work in the files
listed below, including a shared SSR/client implementation policy for
Chinese/Dangi and a development warning when Temporal is absent. A component-only
prop or browser-only formatter would misrepresent support.

**12 remains BLOCKED for pinned appearance:** the existing `date_range_input`
browser suite asserts a button trigger, two month grids and the two named presets,
but those DOM/layout assertions do not establish visual parity. No reproducible
pinned upstream closed/open captures and matching Rust captures are available in
this assignment. Prerequisite: coordinator-provided reference captures (or an
approved reproducible pinned upstream render harness), fixed clock/locale/theme,
viewport/font settings, and permission for coordinator browser capture, followed
by an actual raster comparison. No visual comparison, manual device check, or
spoken-output check is claimed. Parent closure remains with the coordinator.

### Integration compile repair

The coordinator's focused run failed with E0277 because the panic-only
`on_change` test callback inferred the never type (`!`), which does not implement
Dioxus `SpawnIfAsync`. The semicolon-only closure repair still inferred `!` in the coordinator's
integration run. The callback now uses the named function `reject_rendered_change`,
whose omitted return type is unambiguously `()`, retaining the assertion that SSR
must not emit a change. Production code and assertions are unchanged. Standalone `rustfmt --check tests/date_range_input_closure.rs` and
`git diff --check` passed after this repair. Cargo and Chrome remain unrun here;
the coordinator must rerun the declared focused suites. Requirements 10 and the
pinned appearance portion of 12 retain the blockers above.

## Closure follow-up: DateRangeInput-closure-13

Reviewed `AGENTS.md`, this record, `docs/queue-recovery.md`, and the full saved
Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification
only; no DateRangeInput patch to recover). Re-read pinned
`packages/core/src/DateRangeInput/DateRangeInput.tsx` and both
`DateRangeInputWithPresets` and `DateRangeInputWithValidation` `.doc.mjs`/`.tsx`
templates from Meta Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production and showcase behavior already exist; neither was changed. Added
`validation_states_describe_the_range_and_only_error_is_invalid` to the existing
Rust `date_range_input_closure` suite: all three template statuses retain their
committed dates, message ID/description association and clear control; only error
sets `aria-invalid`. Added browser suite `date_range_input_closure`: selects all
four report presets, checks exact ordered labels, labeled action group, summary
and controlled trigger updates, dismissal, focus restoration, active preset on
reopening, and clear-to-empty. For each validation example it checks original
range/message/severity, error-only invalidity, resolved description IDs, and
retention of caller-owned status after clearing; all remain openable. Existing
executable suites `date_range_input` (Rust/browser) remain declared as regression
coverage. These assertions are pending coordinator execution, not pass claims.

**13/14 pinned appearance remains BLOCKED.** Required prerequisite: reproducible
upstream reference captures (or an approved pinned render harness) for these two
patterns, with fixed clock/timezone/locale/theme/viewport/fonts and matched Rust
captures, followed by an actual raster-comparison test. None is available here;
no DOM assertion is presented as visual parity. The previous claim that fixed
preset dates preserve upstream inclusive spans is too strong: at a June 30 clock,
upstream `daysAgo(7)` starts June 23 (eight inclusive days), whereas this showcase
uses June 24 (seven inclusive days); the same one-day difference applies to the
other windows. The tests explicitly verify the current fixed-window adaptation,
not exact upstream date output or layout. No production adjustment was made for
this verification-only assignment. Parent closure remains with the coordinator.

Local checks: `node --check tests/date_range_input_closure.browser.mjs`, standalone
`rustfmt --edition 2024 --check tests/date_range_input_closure.rs`, and
`git diff --check` passed. Cargo, Chrome, full shared checks, visual comparisons,
manual devices and spoken output were not run.

## Blocked by shared ownership

- **03, 10:** Gregorian remains the only calendar, and the trigger still renders Gregorian ISO endpoints. Do not interpret this as the documented fallback: there is no calendar prop, provider default, or development warning yet. Calendar month/day and keyboard navigation are currently Gregorian-only. The shared port needs `src/calendar/range_calendar.rs`, `src/calendar/range_calendar.js`, and a calendar model/formatter (proposed upstream-owned `src/utils/calendar_system.rs` registered by `src/utils/mod.rs`), plus calendar resolution in `src/i18n/internationalization_provider.rs`, `src/i18n/internationalization_context.rs`, and `src/i18n/mod.rs`. `src/lib.rs` would need the public calendar type export. Those files are outside this assignment. An SSR-compatible implementation decision is also needed for localized dates and Temporal (particularly keeping Chinese and Dangi on the same implementation in SSR and the browser). A browser-only or prop-only implementation would not satisfy these requirements.
