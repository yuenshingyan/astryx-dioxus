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

## Blocked by shared ownership

- **03, 10:** Gregorian remains the only calendar, and the trigger still renders Gregorian ISO endpoints. Do not interpret this as the documented fallback: there is no calendar prop, provider default, or development warning yet. Calendar month/day and keyboard navigation are currently Gregorian-only. The shared port needs `src/calendar/range_calendar.rs`, `src/calendar/range_calendar.js`, and a calendar model/formatter (proposed upstream-owned `src/utils/calendar_system.rs` registered by `src/utils/mod.rs`), plus calendar resolution in `src/i18n/internationalization_provider.rs`, `src/i18n/internationalization_context.rs`, and `src/i18n/mod.rs`. `src/lib.rs` would need the public calendar type export. Those files are outside this assignment. An SSR-compatible implementation decision is also needed for localized dates and Temporal (particularly keeping Chinese and Dangi on the same implementation in SSR and the browser). A browser-only or prop-only implementation would not satisfy these requirements.
