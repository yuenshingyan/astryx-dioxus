# AvatarGroupOverflow checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `AvatarGroup/AvatarGroupOverflow.tsx` (Git blob `9268d3582e43211e43ef1a39435f717aee1cce1d`), the component spec, and all three catalog templates and their source examples.

### Verification only

Saved work already implements all eight assigned items. No component, CSS, or showcase changes were needed.

| Items | Pinned source comparison |
| --- | --- |
| 01 | No separate size or shape prop; inherits [AvatarGroup](avatar-group-port.md) size, shape, and overlap. Short counts use the avatar's outer dimensions, and wider circular indicators grow into pills. |
| 02 | Required `count` drives the generated name, independent of the visible children. Negative counts clamp to zero. As upstream, callers should keep custom text consistent with the count. The Rust-only localized `label` override and any caller `aria-labelledby` must also describe that same count; the component cannot infer a number from arbitrary localized content. |
| 03 | Static indicators are named, non-action spans. `on_click` selects a native button with hover and focus-visible styles, and the existing interactive AvatarGroup example opens a member list. |
| 04–05 | The inline examples show three sliced avatars with the computed `+2`, and three avatars with `12+` and count 12. |
| 06–08 | The catalog examples show Team members (`12+`), Reviewers (`+2`), and the combined three-avatar `+5` and two-avatar `12+` rows. |

`tests/avatar_group_overflow.rs` now checks the static marker/tab-stop contract and a custom-text button's native type, inherited size/shape, and count-derived name. `tests/avatar_group_overflow.browser.mjs` now checks all six rows across the five examples, their overlap and height, and desktop Tab, Enter, Space, focus outline, hover paint, and accessibility-tree names. Source comparison and static checks do not establish rendered parity. At the previous checkpoint, Rust checks passed and Chrome covered count clamping, pill growth, custom names, and Enter activation; the expanded Rust and browser tests await the coordinator. Cross-browser shape/size, rendered comparison against upstream, touch behavior, and manual assistive technology remain open. The checklist stays open.

### Closure assignment AvatarGroupOverflow-closure-01

Re-read the pinned `AvatarGroupOverflow.tsx` (blob
`9268d3582e43211e43ef1a39435f717aee1cce1d`),
`docs/specs/components/AvatarGroup/AvatarGroupOverflow.spec.md`, and
`AvatarGroupOverflow.doc.mjs`. Reviewed saved Git tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md`;
that tip changes only the Stack Toast verification target, not this component.
Production behavior already exists; no component, CSS, or showcase edits were needed.

Added focused SSR assertions in `tests/avatar_group_overflow.rs`:

- `static_overflow_inherits_each_group_shape_and_numeric_size` checks circle,
  rounded, and square inheritance at 64px, negative 16px overlap, default `+5`,
  and absence of tab stops and roving markers.
- `consistent_localized_label_is_independent_of_short_custom_text` checks a
  count-consistent caller label with `12+` content. Localized `label` and
  `aria-labelledby` content remain caller-owned; arbitrary localized prose
  cannot be validated against the numeric count by this component. A caller
  must not supply a contradictory label.
- `caller_slice_computes_default_hidden_count_and_preserves_order` checks
  three visible members from five, omission of the hidden names, and `+2`
  after the third avatar with accessible name `2 more`.

The existing executable browser suite `avatar_group_overflow` asserts actual
inline showcase membership/order and `+2`, wide-count growth at fixed height,
static versus native button semantics, Tab skipping, Enter/Space callbacks,
focus outline, hover paint, and accessibility-tree names. These are behavioral
and geometry assertions, **not raster comparisons**. Existing Rust tests also
check that custom content does not replace the generated count name and that
caller `aria-label` is ignored.

### Closure assignment AvatarGroupOverflow-closure-05

Reviewed AGENTS.md, both group port notes, recovery notes, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verifier changes).
Re-read the pinned component, component docs/spec, and all three catalog `.doc.mjs`
and `.tsx` pairs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The existing implementation and showcase already provide requirements 05–08;
production code is unchanged.

Added `tests/avatar_group_overflow_closure.rs`, importing the actual showcase
rather than duplicating its examples. Its test
`assigned_showcase_rows_preserve_members_visible_text_and_numeric_count_names`
asserts six rows in order, the catalog headings, three/three/three/three/three/two
visible members in pinned order, large size, default `+2`/`+5`, custom `12+`
with the unchanged numeric name `12 more`, static image semantics, and no roving
marker/tab stop. Existing executable browser suite `avatar_group_overflow`
asserts these same six row labels, members, text and names, plus 52px height
and 12px overlap. Neither test is an image comparison.

Local validation: standalone rustfmt and browser JavaScript syntax checks;
JSON parsing and `git diff --check`. Cargo, browser assertions, Chrome, services,
manual device checks, and spoken-output checks were not run. The coordinator
must run the declared Rust/browser suites. Pinned appearance remains BLOCKED
for all four assigned example requirements: supply reproducible upstream
reference captures from the pin, including viewport, DPR, theme, fonts and state,
and run a real port/reference image comparison. No captures or visual comparison
are fabricated by this contribution; parent closure remains with the coordinator.

### Blocked

Pinned appearance closure is BLOCKED: no reproducible pinned upstream rendered
reference captures for AvatarGroupOverflow are present (the Avatar fixture
folder contains portrait assets only). Prerequisite: provide captures from an
executed upstream build at the pin, with viewport, DPR, theme, fonts, and state
metadata, and permit the coordinator to capture the corresponding port states
and run an actual image comparison. Neither DOM assertions nor a screenshot of
the port compared to itself establishes parity. No visual comparison test is
claimed complete. Cargo and Chrome execution are intentionally deferred to the
coordinator; this assignment did not run either, start a service, or perform
manual device or spoken-output checks. Local checks passed: standalone
`rustfmt --edition 2024 --check tests/avatar_group_overflow.rs`, `node --check`
on the existing overflow browser suite, JSON parsing of the evidence file,
and `git diff --check`. These do not execute the Rust or browser assertions.

```sh
SHOWCASE_URL=http://127.0.0.1:8140 node tests/avatar_group_overflow.browser.mjs
```
