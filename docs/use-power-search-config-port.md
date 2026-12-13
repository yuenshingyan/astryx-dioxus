# `usePowerSearchConfig` port

## Current saved-work recovery

Direct source inspection corrected the static review: the typed hook and generator
were not already present; only the legacy table helpers existed. Recovery adds the
typed definitions, borrowed row projection, pure generator, memoized hook and
selected existing date-type exports under the same pinned PowerSearch owner.
Legacy `for_table`, its four scalar-enum operators and its callback-based filtering
API remain intact. The named Directory now actually invokes the hook and its
`apply_filters`, while the other legacy/configured examples remain.

All saved operator/default, row identity/order, removal, inverse-predicate and
memo/SSR assertions remain. The two keyboard selections are supplemented by a
separate trusted native-pointer selection with fresh unobscured geometry and an
explicit trusted-event assertion. Foreground/root readiness and resolved local
input mutation avoid the earlier setup and optional-chain failures. The current
PowerSearch controlled and actual-recipe suites and Table filtering regressions
are also declared checks. Results are recorded in `saved-contribution-recovery.json`.
The scalar enum subset, stricter Rust validation, independent appearance/device/
speech checks and parent review remain documented limits, not migration completion.

## Saved-source contract and historical checkpoints

Compared against `packages/core/src/PowerSearch/usePowerSearchConfig.ts`, its English doc and tests, and the `usePowerSearchConfigHookUsage` template at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implemented

- **01, 04–06:** The headless `use_power_search_config` hook takes typed `PowerSearchFieldDefinition`s and an optional name (`PowerSearchConfig` by default). Equal definitions and name reuse the same config; changed inputs rebuild it. The non-hook `create_power_search_config` exposes the same generator. Boolean clauses use value-less editors and test Rust booleans. Enum and enum-list definitions carry consumer-supplied choices. The two list types test intersection or its absence.
- **07:** The existing **usePowerSearchConfig — Filtered Directory Table** showcase now calls the hook, initializes field definitions once with `use_hook`, and passes the config to `PowerSearchWithConfig` and the matching rows to `Table`. Implement `PowerSearchRow` to project application-owned rows onto field keys; `apply_filters(filters, data)` borrows the matches in input order. The hook has no UI, styles, or variants of its own.

## Verification only / compatibility

- **02–04:** Reused the saved string, number, and date operator builders and predicates. Date comparisons use whole Unix seconds, with exclusive before/after and inclusive between. Relative endpoints share a single evaluation instant per filter invocation.
- **05:** The checklist's generated scalar enum exposes `is` and `is_not` only. The pinned implementation also offers `is_any_of` and `is_none_of` for scalar enums; the existing `PowerSearchConfiguredField::table_enum` retains those operators for callers already using them.
- **06:** Missing/incompatible fields and unknown/malformed clauses do not match, preserving the saved Rust helper's validation rather than JavaScript truthiness or pass-through behavior for unknown operators.
- `tests/use_power_search_config.rs` covers field order, canonical operators and defaults, labels and supplied choices, AND/empty-filter behavior, boolean/list predicates, invalid clauses, date boundaries, and memoization. `tests/use_power_search_config.browser.mjs` exercises the named directory's generated enum operator and value controls, resulting row identities and polite count, and filter removal.

## Blocked / open verification

- The checklist stays open; the coordinator must run the focused Rust and browser tests. No Cargo command, browser launch, manual device check, or spoken-output check was performed for closure-05. No standalone visual comparison applies: the hook renders no UI and has no visual variants. The composed Directory's appearance is not claimed as verified by its DOM tests.

## Closure-05 recovery and focused evidence

Local checks: direct `rustfmt --check` on changed Rust files, `node --check tests/use_power_search_config.browser.mjs`, closure-evidence JSON validation, and `git diff --check` passed. Cargo and browser runtime suites were not run, as requested.

- Reviewed the requested saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it contains the old table helpers, not the typed hook. `docs/queue-recovery.md` and the recorded closure-05 result (`6ae32a4d`) identify a terminated worker, not a verified contribution. Recovered the missing implementation and tests from `a1bd4a76`; retained the existing PowerSearch owner and compatibility helpers.
- Re-read the pinned hook, English doc, and `usePowerSearchConfigHookUsage.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Requirement 05's scalar operator subset is intentional; the additional upstream scalar membership operators remain available through the pre-existing `table_enum` helper.
- `scalar_enum_predicates_and_list_empty_set_semantics_preserve_borrowed_row_order` asserts scalar equality/inequality, both list predicates, empty-set behavior, row pointer identity/order, and unchanged caller values.
- `default_name_is_memoized_and_hook_adds_no_rendered_ui` compares SSR output with caller-only markup, asserts the default name, pointer reuse for the explicit default name, and preservation of an explicitly empty name. This is a headless rendering-contract assertion, not a visual-parity claim.
- `use_power_search_config` browser suite asserts the directory's initial rows and columns, scalar default/operator options, Active matches and polite count, removal restoring all rows, and the inverse predicate selecting Bob Dylan and Dana Scully. `use_power_search_config` and `use_power_search_config_closure` Rust suites are declared for coordinator execution; these runtime checks remain unrun locally.

## Closure-05 integration repair

The coordinator log for checkpoint `48e11b3b888040cdcffa6d52f603e7b2eea748e0` reports all nine focused Rust tests passing (`power_search`, `use_power_search_config`, and `use_power_search_config_closure`). The shared `power_search` browser suite then timed out waiting for focus alone to open the Books field menu; the hook browser suite had not yet run.

The repair changes only browser test setup: Books explicitly enters `Title`, and the Directory explicitly enters `Status` before each selection, using the existing input-event path. Both suites still require the matching option and `aria-expanded=true` before selection. The hook suite retains its exact operator/default, row identity, removal, inverse predicate, and polite count assertions. This tests the assigned generated-config/filtering composition without relying on focus-only empty-query browsing; it does not claim to verify that separate browsing behavior. No production code or visual evidence changed.

Local repair checks: `node --check` on both browser suites, evidence JSON validation, and `git diff --check`. Cargo and browser execution remain coordinator-owned; no Chrome, background service, manual device, or spoken-output check was run. Browser runtime success remains unverified.

### Second integration repair

Checkpoint `214dd405e18db626183df238fe76bc1df3ff6939` again passed all nine focused Rust tests, then timed out looking for Books' Value input under the first globally open popover. Both browser suites now scope their open `Filter editor` lookup to the corresponding Books/Directory section, rather than assuming the showcase has only one open popover. Selection uses CDP ArrowDown/Enter key events with an explicit `aria-selected=true` assertion before Enter. This avoids the synthetic `click()` path (whose `detail=0` is also handled by popover light dismissal), while retaining the expanded menu, exact operator options/default, filtered identities/counts, removal, inverse predicate and staged-sheet assertions. No production changes or visual-parity claims were added. Runtime success must still be confirmed by the coordinator; local checks are JavaScript syntax, JSON validity and diff whitespace only.
