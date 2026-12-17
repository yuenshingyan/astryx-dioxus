# useContainerReveal bounded port

Published in [#504](https://github.com/yuenshingyan/astryx-dioxus/pull/504), merge
`fa55bde984473fa3de5e32f4a49def2640a4ac59`. Both first-attempt exact-head CI events,
unchanged head, checked/proposed/actual tree equality and fetched-main ancestry
were verified. [Integration proof](use-container-reveal-integration.json) records
the separate inventory advance **214 → 215**. Six details are checked; full
migration parent and independent evidence gates remain open.

Source: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`hooks/useContainerReveal.ts`, `hooks/containerReveal.stylex.ts`, English API,
source tests, and CLI `Hooks/useContainerRevealHookUsage.{tsx,doc.mjs}`.
All six cached files were byte-verified against pinned GitHub blob metadata.
See `prerequisite-implementation/useContainerReveal-acceptance.json` for hashes.
Saved closure/preparation results were blocked audits, not an implementation;
original outcomes and immutable queue archives remain unchanged.

## Ownership and API

- `src/hooks/use_container_reveal.rs` owns the hook's props/getters. Its original
  sibling stylesheet owner maps to `assets/styles/hooks/container_reveal.css`.
  The bundle adds this one file last; no existing cascade entry moves.
- `use_container_reveal(UseContainerRevealOptions)` returns `UseContainerReveal`.
  Call each render with live options. Getters return `ContainerRevealProps` whose
  optional `class` and `style` fields bind to a caller-owned HTML element.
- Container options use `Option<ContainerRevealState>` for natural/active/inactive
  and `Duration` for nonnegative, finite dwell timing. Zero needs no inline style.
  Content options preserve the independent inversion/layout flags and use
  `Option<ContentRevealVisibility>` for follow/shown/hidden.
- Enabled=false makes both getters empty, including when force/dwell options are
  supplied. Rust value getters replace React's memoized closures; there is no
  hover state, Dioxus reactive storage, browser eval, timer, listener, observer or
  subscription in the hook. Edit/delete operations remain caller-owned.
- Keep fixed layout in CSS and bind the returned optional style directly. During
  fixture development, formatting a new partial style string without the old
  custom property left its previous dwell declaration present in the DOM despite
  the Rust option becoming zero. The fixed fixture separates layout CSS from the
  optional style. Native tests prove zero/nonzero/disabled clearing with that
  supported binding; no renderer-internal fix is claimed.

## Verified bounded contract

SSR covers defaults, all three container states, twelve content combinations,
empty disabled props, zero/finite maximum Duration output, mounted/tabbable content
without hidden/inert semantics, the named three-row recipe and 500 flat rows.

Compiled Chrome suites cover:

- Fine-pointer rest/hover, reveal/conceal and both layout choices, actual flow
  collapse versus reservation, preserved caller overlay positioning, and visible
  fallback outside any container.
- Scoped nested hover/focus and dwell resets; no caller rerender on hover or
  focus; live enabled/state/visibility/dwell updates, including updates while
  continuously hovered and restoring dwell after zero.
- Native-disabled and aria-disabled hover guards with positive hover
  prerequisites, retained focus reveal for the aria-disabled container and the
  pinned forced-active override on a native-disabled host.
- Pointer dwell/sweep behavior in all four content modes; keyboard focus
  interrupting pending dwell; reduced motion retaining intent timing; normal
  motion retaining flow until the token-timed opacity exit finishes.
- Native Tab into still-mounted invisible content, Space activation, real mouse
  actions for all three files, six DOM/AX accessible command names, coarse
  primary-pointer emulation, and unmount/remount with new DOM nodes.

The named **useContainerReveal — Reveal-on-hover Row Actions** recipe retains
`report.pdf`, `budget.xlsx`, `notes.txt`, descriptions, Card/Stack/Text/Item/Button/
Icon composition and actual Pencil/Trash paths from the integrity-verified
Heroicons React 2.2.0 package. An output reports the caller's action instead of
performing application business operations.

## Source inventory correction

`useContainerReveal:06` previously said there were no associated templates.
Pinned CLI metadata explicitly has `exampleFor: 'useContainerReveal'` and the
named row-actions template. The unchecked current statement was corrected in a
separate commit before implementation/closure. Its ID, count and owner are
unchanged; original archives remain immutable. A hash-verified source metadata
fixture and the recorded prior unchecked commit audit this correction. The
closure gate retains exact original text for every uncorrected requirement.
This is not permission to rewrite already-checked text or waive other gates.

## Preserved source behavior and remaining gates

Conceal reads hover alone: focus does not undo conceal while a fine pointer still
hovers. Forced-active containers conceal inverted children even under coarse
primary pointers. Both behaviors follow the pinned declarations despite broader
wording in source comments, and both have native regression assertions. Do not
interpret ordinary coarse-pointer visibility as an unconditional override of
explicit forced visibility/state.

Desktop CDP focus, mouse/key dispatch and touch-media emulation are not physical
input/device or hybrid-pointer acceptance. AX inclusion is not speech. The
primary-pointer media declaration is verified; a real hybrid-device configuration
is not established. Native computed opacity, position, geometry and timing are
compared with pinned source declarations; no independently executed React paint,
cross-engine comparison or complete source appearance is claimed. Full-migration
parent remains unchecked even after supported detail closure and publication.
No identity/hydration, cross-copy state or full-device claim is made.

The specific TopNavMenu partial-merge authorization is not transferred here.
Its known Basic replay failure remains open. Unrelated ButtonGroup half-gap and
ProgressBar idle-layout failures remain unresolved and were not rerun. No new
suppression, dependency, assertion/tolerance/budget change, automatic retry,
queue dispatch or hold release is included.
