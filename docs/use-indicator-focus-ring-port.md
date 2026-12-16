# useIndicatorFocusRing bounded port

Compared with Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`hooks/useIndicatorFocusRing.tsx`, its English doc, `utils/focusOutline.stylex.ts`,
and the shared focus tokens. CheckboxInput and RadioListItem are source consumers.
This entry covers the hook, not a replacement of those component ports.

## Recovery and ownership

The original task failed with exit 143. Its closure task failed with exit 1.
The saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` tree has no hook implementation.
The later commits `8223eaf1d` and `d43ed2e03` record failures, not implemented code.
Those records remain unchanged. Component-specific checkbox/radio CSS was not
misclassified as an existing public hook.

The new hook belongs to `src/hooks/use_indicator_focus_ring.rs`. Its platform
binding stays below that owner. The shared outline parts belong to
`src/utils/focus_outline.rs`, matching the upstream utility owner. All four parts
use existing `--focus-outline-*` tokens. No CSS cascade or component ownership
changed. No new crate was added. The existing `web-sys` dependency explicitly
enables `FocusEvent`, including for a no-default-features WASM library build.

## Rust binding

The caller creates a `MountedRef` with `use_hook(MountedRef::default)` and attaches
it with `use_merged_refs`. The ref wrapper contains only the indicator. The hook
receives that caller-owned ref and `UseIndicatorFocusRingOptions::default()`.
The only option is `is_disabled`, defaulting to false.

Bind `focus_props.on_focus` to the hidden-input owner's `onfocusin`. Bind
`focus_props.on_blur` to that owner's `onfocusout`. These bubbling Dioxus events
correspond to React's focus bindings. Do not bind them to the indicator or input.
Keep the hooks and target in the same mounted child scope, as required by the
existing merged-ref API.

The native event target's `:focus-visible` result gates painting. The wrapper's
first HTML element child receives four inline longhands. No ring prop is passed
to the indicator. Its own border radius shapes its outline. Blur clears the four
parts. Scope removal also clears the remembered target, even after the ref slot
is empty. Other inline styles, classes and layout remain caller-owned.

## Executed detail evidence

| ID | Observable assertions |
| --- | --- |
| `useIndicatorFocusRing:01` | Default options enable the ring. A focusable diagnostic input has positive `:focus-visible` and a delivered Rust callback but no ring when disabled. Live false/true options paint/skip without resetting its callback count. A real disabled input retains native disabling. |
| `useIndicatorFocusRing:02` | Only the first indicator child receives token-valued longhands. Owner/wrapper remain unpainted. Owner, wrapper and indicator rectangles do not change. The child is visible and nonzero-sized. Radio/custom children retain their own circular radius. Missing refs, empty wrappers and SVG children safely do nothing despite positive focus-visible prerequisites. |
| `useIndicatorFocusRing:03` | Compiled owner handlers receive native Tab, Space, radio arrows and fresh pointer entry. Keyboard focus paints, blur clears, pointer entry focuses and activates without a ring. Caller class/selection rerenders retain the outline. |
| `useIndicatorFocusRing:04` | Native hidden checkbox/radio inputs retain associated labels, radio behavior and AX names. A custom HTML indicator accepts no ring prop but receives the owner's outline. Token overrides change computed paint values. Unmount clears a retained detached target and remount starts a fresh owner. No visual mode option exists. |

The regular showcase and isolated `indicator_focus_ring` example both execute the
public Rust hook. Their test URLs are mandatory. Diagnostic controls are opt-in
and explicitly labelled as probes, not recommended control patterns.

Coordinator-local checks passed: 17 focused/related rendering tests, 87 library units,
22 doctests, two compiled desktop browser suites, strict focused native/WASM
Clippy, native/WASM no-default library checks, formatting, style consistency and
21 runner regressions. Planning checks are recorded separately in the receipt.
The isolated main-based candidate separately passed the same checks, with 80
main-based library units and 18 main-compatible planning regressions. See its
[publication receipt](prerequisite-implementation/useIndicatorFocusRing-publication.json).
The browser was `Chrome/159.0.8154.107`. Existing 75-second suite budgets remain.

Read-only review found no blocking implementation bug. It identified missing
pointer-activation and positive boundary-prerequisite assertions. Those assertions
were added. SSR now checks explicit label/input associations. Trusted focus events
are explicitly distinguished from physical input. All selected checks passed
after those changes. Static review is not independent runtime acceptance.

## Limits and remaining gates

- Native CDP input is not physical hardware. Some transitions use real DOM
  `focus()` calls. Fixture configuration uses programmatic `click()` calls.
  `isTrusted` alone does not distinguish these from keyboard-originated focus.
- AX names are not spoken output. No screen-reader, physical-device, cross-engine,
  hydration or independently executed upstream paint comparison is claimed.
- Like the source hook, this hook reads the current child at focus/blur time.
  It installs no mutation observer. Child replacement or replacement of its
  entire style attribute while already focused is not automatically repaired.
  Disabling an already-painted hook is not an automatic repaint operation.
- The Rust boundary rejects non-HTML event targets. The pinned source can fall
  through for such targets. The documented native checkbox/radio pattern uses
  HTML targets and is covered here. Broader equivalence is not claimed.
- Outline clearing uses empty longhands, like the source. It does not restore
  pre-existing inline outline declarations. Ref rebinding is not a verified
  additional lifecycle contract.
- Unrelated ButtonGroup half-gap and ProgressBar idle-layout failures remain
  unresolved and were not rerun in this task.

Four detail requirements are verified: **2,272 → 2,268 open**. The full migration
parent stays unchecked. An isolated candidate passed both exact-head full CI
events on their first attempts and verified main integration in
[PR #498](https://github.com/yuenshingyan/astryx-dioxus/pull/498):
**212 → 213/261 integrated**. [Publication proof](use-indicator-focus-ring-integration.json)
records head/tree/CI/ancestry. Full Rust tests, all-target Clippy and WASM passed
remotely. Those checks do not cover unrelated unpublished Layer/private research
work, which was excluded.
