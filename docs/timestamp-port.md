# Timestamp

Compared against [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Timestamp): `Timestamp.tsx`, `formatInstant.ts`, `formatRelativeTime.ts`, `tooltipEntries.ts`, `TimestampHoverCard.tsx`, and all seven [Timestamp templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Timestamp).

## Implementation

- `Timestamp` preserves the two-field `TimestampProps` API, the UTC rendering of existing machine formats, and the semantic `<time>` with a UTC `datetime`. It now supports default `Auto` and the expanded format enum.
- `TimestampWithOptions` adds ISO strings alongside Unix seconds, the typography overrides, zone selection, auto threshold, live switching, and detail entries. Date-only or offsetless ISO input is interpreted as UTC to preserve a stable instant; supply an offset for local wall times. Values outside Gregorian years 1–9999 or invalid input render nothing.
- SSR and the initial client render do not read the clock. `relative`, `relative_short`, and `auto` start with the pinned source's UTC-labeled `date_time` placeholder; a client effect then selects the effective format. The browser bridge uses the provider locale, resolves arbitrary named zones with `Intl`, and warns once per unknown ID before falling back to the viewer zone. Absolute formats never call `Date.now()`.
- Details use the existing HoverCard hook, anchored to the persistent `<time>` node. The trigger is focusable only when details are available and controls the card only while it is open. The default relative card has a single copyable full date and time in the viewer zone, like the relative accessible name. Configured rows honor inherited, viewer, and explicit zones. A viewer row beside a pinned timestamp can show its zone even when it is the only row. Copy buttons write the formatted row value, not the label, and only copyable rows get a button. The description list reserves a shared action column only if at least one row is copyable. Live and copy-reset timers are released on unmount.

## Remaining requirements and verification

### Verification-only

- **Timestamp:01–05:** The existing format and typography options, input and threshold handling, and tooltip/zone/live defaults were retained. Added SSR regression cases for the placeholder, typography, configured absolute cards, and tooltip opt-out.
- **Timestamp:11–17:** All seven named showcase examples were already present and their source was compared with the pinned templates. Colors uses `accent`, not metadata-only `active`. No example rewrite was needed. Rendered and visual comparisons remain pending.
- `node tests/timestamp.browser.mjs --formatter-only` passed: no absolute clock reads, threshold and relative output, live refresh/cleanup, named and viewer zones, unknown-zone warning deduplication, and configured row values. Rust formatting and whitespace checks passed. Rust compilation/tests, browser interaction and hydration, CSS bundling, and the shared checks were not run in this queue. The added browser assertions cover focus, the open-card relationship, clipboard value, and read-only rows once run by the coordinator.

### Timestamp-closure-01: option-contract coverage

- Reviewed `AGENTS.md`, these notes, and `docs/queue-recovery.md`. The requested saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast queue verification; it contains no Timestamp patch to recover.
- Re-read upstream `Timestamp.tsx`, `formatInstant.ts`, and `formatRelativeTime.ts` at the full pinned revision above. The assigned formats, typography forwarding, ISO/Unix inputs, and inclusive auto threshold already exist; production code was not changed.
- **Timestamp:01:** `all_timestamp_formats_render_the_expected_text_and_effective_format` checks all twelve format variants' SSR text, effective format, native datetime, and omitted-format equality with Auto. `verifyFormatter` in `timestamp.browser` now compares every format's effective format and text after the clock is available.
- **Timestamp:02:** `timestamp_forwards_every_text_type_and_defaults_to_supporting_secondary` checks all nine types on the Text wrapper, plus supporting/secondary defaults.
- **Timestamp:03:** `timestamp_forwards_every_size_color_and_weight_override` checks all 11 sizes × 6 colors × 4 weights on the wrapper, retaining the time content. These are prop/DOM contract assertions, not appearance comparisons.
- **Timestamp:04:** `unix_seconds_and_offset_iso_inputs_name_the_same_instant` compares numeric and three equivalent ISO renderings, and rejects malformed inputs. `auto_threshold_defaults_to_seven_days_and_accepts_an_override` asserts the generated props' Auto/604800 defaults and a 3600 override. `verifyFormatter` asserts relative at equality and date_time one second outside, both past and future, for 604800, 3600, and zero thresholds; it also checks the formatter fixture's default separately.
- Ran `node tests/timestamp.browser.mjs --formatter-only`, direct `rustfmt --edition 2024 tests/timestamp_closure.rs`, and `git diff --check`: passed. Cargo and Chrome were not run, as instructed. The coordinator must run Rust suites `timestamp` and `timestamp_closure` and the full browser suite `timestamp`.
- This assignment adds no pinned-appearance claim, reference captures, manual-device claim, or spoken-output claim. Visual parity remains unverified; it requires reproducible upstream reference captures and an executable pixel comparison before visual closure.

### Timestamp-closure-01: integration focus repair

- Reviewed the failure log for checkpoint `0350d9c9e2da164363fd2b8d7905fcef35ddd7fd`: Rust suites `timestamp` (4 tests) and `timestamp_closure` (5 tests) passed, as did the Node formatter checks. The full browser suite timed out waiting for the relative focus card.
- `withTarget` creates a tab without activating it. The Timestamp suite now calls `Page.bringToFront` and waits for `document.hasFocus()` before native focus interaction, matching other interactive suites. Explicit active-element assertions precede both relative and configured card-open assertions; no card assertions were removed or retried. Production code is unchanged.
- Repair checks: `node --check tests/timestamp.browser.mjs`, `node tests/timestamp.browser.mjs --formatter-only`, JSON parsing of the evidence file, and `git diff --check` passed. Cargo and Chrome were not run, per instruction. Full browser verification of the focus repair remains for the coordinator; no checkpoint was merged.

### Blocked

- **Timestamp:06:** Native SSR still uses English/Gregorian UTC for localized output, including explicit non-UTC zones. Browser `Intl` resolves named and viewer zones after hydration; native SSR lacks an IANA/locale formatter. Work requires approval for formatter dependencies in `Cargo.toml` and `Cargo.lock` (outside this assignment).
- **Timestamp:08:** There is no provider calendar in the Rust i18n API. Wiring it requires changes to `src/i18n/internationalization_provider.rs`, `src/i18n/internationalization_context.rs`, and `src/i18n/mod.rs` (outside this assignment), plus native formatter support for non-Gregorian SSR.

### Other differences

- Offsetless ISO date-times are deliberately interpreted as UTC rather than upstream's host-local time, preserving the existing Rust input contract. The Rust details component mounts conditionally but is not a separate lazy-loaded chunk.
