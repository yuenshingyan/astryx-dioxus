# useOverlay assigned behavior verification

Assignment: `useOverlay-closure-01` (requirements 01–04 only).

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding tests. The saved tree already contains
`src/overlay/use_overlay.rs`; no production changes are needed for these four
requirements. The hook remains private and owned by Overlay, matching upstream
ownership. Tests enter through `Overlay`, which delegates to that same hook.
This does not claim the complete public upstream hook API is exported.

## Pinned source

Read these files from `meta/astryx` revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` via raw GitHub URLs:

- `packages/core/src/Overlay/useOverlay.tsx`
- `packages/core/src/Overlay/useOverlay.doc.mjs`
- `packages/core/src/Overlay/OverlayScrim.tsx`

The doc's current touch contract and hook implementation toggle both hover
aliases, including strips; some source comments still describe fill-only toggle.
The implementation and hook docs take precedence over those stale comments.
The Rust implementation additionally preserves keyboard-visible focus on
hover-none devices without allowing pointer focus to defeat the tap toggle.

## Executable evidence

- `tests/use_overlay_closure.rs`: `every_trigger_policy_respects_both_controlled_overrides`
  asserts all four policies across omitted/true/false control (12 combinations),
  reveal attributes, inert state, and absence of initial touch state.
  `omitted_options_select_always_and_dark` checks actual omitted defaults.
  `scrim_modes_select_background_and_only_colored_scrims_override_media_theme`
  checks dark/light/none paint selection and theme presence/absence.
- Existing `tests/overlay.rs` checks base ordering and automatic policy aliases.
- Extended existing `tests/overlay.browser.mjs` checks descendant focus (not just
  root focus) for hover, its alias, and focus-only; compares computed dark paint
  with `--color-overlay` and light paint with the upstream color-mix expression.
  Its existing assertions check transparent paint, actual hover/focus visibility,
  both aliases' native touch toggling, and controlled true/false defeating taps.
  These are behavioral/computed-style comparisons, **not visual parity evidence**.

Coordinator commands: `cargo test --locked --test use_overlay_closure --test overlay`
and `node tests/overlay.browser.mjs` against the built showcase using the existing
browser harness/`SHOWCASE_URL`. Cargo and Chrome were intentionally not run in
this assignment; the coordinator runs combined verification. `node --check` only
checks JavaScript syntax. No manual device or screen-reader checks were performed.

Pinned visual parity remains unverified: reproducible pinned reference captures
and an executable raster comparison are prerequisites before claiming appearance
closure. No screenshot or DOM assertion here is presented as a visual comparison.
Parent checklist closure remains with the coordinator.
