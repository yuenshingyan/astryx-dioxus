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

### Blocked

- **Timestamp:06:** Native SSR still uses English/Gregorian UTC for localized output, including explicit non-UTC zones. Browser `Intl` resolves named and viewer zones after hydration; native SSR lacks an IANA/locale formatter. Work requires approval for formatter dependencies in `Cargo.toml` and `Cargo.lock` (outside this assignment).
- **Timestamp:08:** There is no provider calendar in the Rust i18n API. Wiring it requires changes to `src/i18n/internationalization_provider.rs`, `src/i18n/internationalization_context.rs`, and `src/i18n/mod.rs` (outside this assignment), plus native formatter support for non-Gregorian SSR.

### Other differences

- Offsetless ISO date-times are deliberately interpreted as UTC rather than upstream's host-local time, preserving the existing Rust input contract. The Rust details component mounts conditionally but is not a separate lazy-loaded chunk.
