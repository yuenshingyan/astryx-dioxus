# VStack port

`VStack` delegates to `Stack` with vertical direction and adds no wrapper, styles, or semantics. `v_align` takes precedence over `justify` on the main axis; `h_align` takes precedence over `align` on the cross axis. Sizing, logical padding, wrapping, overflow, native attributes and events, and caller-rendered roots pass through to Stack.

The port follows [Meta Astryx `476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Seven VStack source, test, and template blobs were verified against the pinned tree, including `VStack/VStack.tsx` (Git blob `026c3912cf2706dab6feecd84fc996e3557fcb40`). The named showcase patterns are **VStack — Basic** (`VStackBasic`) and **V Stack** (`VStackShowcase`). Basic uses native paragraphs with zero margins for the source body text (which defaults to `span` upstream) so the gap alone sets spacing. V Stack keeps the pinned Layout/Badge/Text composition and its three example gaps: 2, 4, and 6.

The pinned tree has no standalone VStack spec; the owning [Stack spec](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/docs/specs/components/Stack/Stack.spec.md) supplies FR1–FR5, FR7 and AR1. FR5 keeps the four sizing declarations physical (`width`, `height`, `max-width`, `min-height`); FR3 makes padding logical. VStack should not translate those sizes to `inline-size` or `block-size`. AR2's overflow naming is for StackItem, not for VStack.

## Existing behavior and verification

- **02–05:** The existing alignment types and alias precedence are unchanged. Omitting both cross-axis props leaves flex stretch in effect; omitting `wrap` leaves `nowrap` in effect without reflection.
- **06–13:** The existing `SpacingStep` enum represents the eleven numeric upstream steps; omission does not use the playground gap. Padding resolves edge over axis over all edges, including explicit zero.
- **14–17:** Stack owns physical dimensions, overflow, root rendering and event forwarding. Use a parent fill, scrollable `StackItem` when the VStack must shrink in a constrained stack. Native caller CSS (`class` and `style`) provides layout customization instead of consuming React StyleX values. `onmounted` is the native ref bridge; the family theme target is `astryx-stack` with `data-direction` and optional `data-gap` and `data-wrap`.
- **18:** The existing playground has three Cards with padding 3 at gap 2; the usage example has two Items at gap 2 and supplies labels required by the Rust Item API.

The coordinator's integration run passed all seven SSR tests, including every explicit and alias alignment value and all eleven spacing steps for each gap/padding prop. The browser run passed the named-template, Card inset, and Item gap checks before stopping at a computed-style comparison: it serialized `flex-end` as `flow-end`. The repaired browser test measures the links against the logical content end in LTR and RTL and the static StackItem against its parent's cross-axis end. It still covers default stretch, wrapped column placement, logical padding, alias precedence, sizing, nested flex scrolling, theme/caller CSS, mounted-root identity, and native keyboard link activation. The repaired browser suite awaits the coordinator's rerun. Published screenshot comparisons, other browsers, and manual assistive-technology checks remain open.

## Closure assignment VStack-closure-09

Requirements VStack:09–12 already exist; no production or showcase changes were
needed. The pinned `VStack.tsx` and `Stack.tsx` were downloaded again at
`476a3153417dbf75c565f7df05b0784e94ddd59e` and their Git blob hashes matched
`026c3912cf2706dab6feecd84fc996e3557fcb40` and
`c56d72759ad2f6f86102228e22c3123530b32894`, respectively. The upstream wrapper
forwards the padding props; Stack resolves edge over axis over uniform padding
with nullish coalescing, retaining explicit zero. Reviewed the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the Stack Toast browser-target repair)
and `docs/queue-recovery.md`; neither supplies additional VStack changes to recover.

The existing `v_stack` suite's
`gap_and_every_padding_prop_accept_the_full_spacing_scale` asserts the exact
spacing-token declaration and affected-edge count for every assigned prop and
all eleven values. The added `v_stack_closure` suite's
`assigned_padding_props_override_less_specific_values_at_every_spacing_step`
asserts all four resolved edge tokens and padding modifiers against conflicting
fallbacks for every value, including zero. It checks that inline edges affect
only their own edge, block padding affects both block edges, and block-start
wins over block padding without changing block-end.

Local checks: standalone `rustfmt --edition 2024 --check tests/v_stack_closure.rs`,
`git diff --check`, and `node --check tests/v_stack.browser.mjs` passed. Cargo
and browser execution are deliberately deferred to the coordinator. This is SSR
contract coverage, not a visual parity claim; no reference captures, visual
comparison, device checks, or spoken-output checks were performed for this
assignment. Parent closure remains with the coordinator.

## Closure assignment VStack-closure-13

Reviewed the saved VStack result `db0ab091` recorded at `f8e2af30` and the
recovery notes before extending tests. Re-downloaded the pinned VStack, Stack,
and StackItem sources; their Git blob hashes match `026c3912cf2706dab6feecd84fc996e3557fcb40`,
`c56d72759ad2f6f86102228e22c3123530b32894`, and
`adf09881d759ee485b76a2b90c5d0e3184b97a0e`. Existing production behavior is
unchanged.

- **13:** Extended `assigned_padding_props_override_less_specific_values_at_every_spacing_step`
  with explicit block-end overrides for all eleven steps in LTR and RTL. It
  asserts the four resolved tokens and modifiers, retaining zero and leaving
  other edges unchanged. The existing axis cases assert block padding overrides
  uniform padding. `v_stack.browser` compares actual physical insets in both
  directions, including block-end 0.5 over block 4 over uniform 3.
- **14:** Added `every_dimension_accepts_open_numeric_and_css_values_after_caller_style`:
  every dimension receives zero, fractional/large pixels, percentages, calc,
  a caller variable, and inherit; assertions check exact physical declarations
  after conflicting caller dimensions and preservation of unrelated color.
  The existing browser suite checks used dimensions and normal inline precedence.
  The `!important` limitation below remains BLOCKED; these tests do not close it.
- **15:** Added `scrolling_is_opt_in_and_does_not_add_flex_resets_or_semantics`:
  omission equals false, only true emits the scrollable modifier, and neither
  injects min-size resets or accessibility semantics. The existing browser
  suite asserts visible overflow by default, auto when enabled, the parent fill
  StackItem's zero min-height and 56px remaining height, and actual scrollTop 60.
- **16:** Existing `v_stack` SSR tests assert default div, child order and native
  nav/section roots without wrappers. The browser suite asserts direct link
  children of the native nav and individual static/end-aligned versus fill
  StackItem geometry. No VStack variants were introduced.

Local checks passed: standalone `rustfmt --edition 2024 --check tests/v_stack_closure.rs`,
`node --check tests/v_stack.browser.mjs`, and `git diff --check`. No Cargo or
browser execution was performed; declared suites `v_stack`, `v_stack_closure`,
and `v_stack.browser` await coordinator execution. These are functional and
layout assertions, not pinned appearance comparisons. No reference capture,
visual parity, manual device, or spoken-output claim is made. Parent closure
remains with the coordinator.

## Closure assignment VStack-closure-17

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, its saved VStack
port notes, and `docs/queue-recovery.md` before extending coverage. The saved
result already includes the required examples and native customization adapter;
no production or showcase code changed. Re-downloaded the pinned VStack, Stack,
VStack tests and both templates/metadata. All eight Git blob hashes matched the
pinned upstream tree. Also inspected pinned `Stack.doc.mjs`: family theme targets
reflect direction/gap/wrap, not color/elevation/type; the family playground has
three padding-3 Cards at gap 2. The family default is horizontal; this VStack
showcase intentionally uses its vertical specialization.

- **17:** `caller_customization_preserves_family_theme_reflections_for_every_wrap`
  asserts caller classes and inline layout declarations survive alongside the
  family target and direction/gap/all three wrap reflections, without invented
  variant attributes. Existing `v_stack.browser` waits for the actual mounted
  nav's marker, checks its identity/children, and applies a family-target caller
  rule yielding 10px row gap. It now also asserts inline CSS wins with 13px gap.
  React StyleX objects/className/ref are adapted to native CSS/class/onmounted;
  this is not literal React API compatibility.
- **18:** Existing `showcase_includes_pinned_card_playground_and_item_composition`
  checks three padding-3 Cards and two Items at gap 2. `v_stack.browser` measures
  actual sibling gaps (8px) and computed padding plus border (12px at every Card
  edge), in LTR and RTL. These are executable layout checks, awaiting coordinator
  execution, not new claims that the pending live checks passed.
- **19:** `named_templates_keep_source_content_and_gap_composition` asserts the
  Basic heading and two paragraphs in order with zero paragraph margins. Existing
  browser assertions compare every sibling's used separation to 12px; added
  assertions require zero vertical margins on all three children.
- **20:** The same SSR test asserts source gaps 2/4/6, ordered Badge labels and
  named headings. Browser checks retain 8/16/24px vertical separation and now
  assert the outer horizontal 40px gap, each caption-to-stack 8px separation,
  Text captions and Badge children. Metadata supplies no additional presets.

Local checks passed: `rustfmt --edition 2024 --check tests/v_stack.rs`,
`node --check tests/v_stack.browser.mjs`, and `git diff --check`. Cargo and Chrome
were not run, as instructed. Executable suites: `v_stack`, `v_stack.browser`.

**BLOCKED (pinned appearance):** no reproducible pinned VStack reference captures
are available in this worktree. Closure requires reference captures for Basic,
V Stack, Cards and Items with recorded viewport/theme/font/browser settings and
an executable pixel comparison against the Rust output, run by the coordinator
or a separately authorized capture task. DOM and geometry assertions here do
not prove visual parity. No manual device or spoken-output checks were performed.
Parent closure remains with the coordinator.

## Closure assignment VStack-closure-02

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before extending coverage. Downloaded the pinned
`VStack.tsx` and `Stack.tsx` again; their Git blob hashes match
`026c3912cf2706dab6feecd84fc996e3557fcb40` and
`c56d72759ad2f6f86102228e22c3123530b32894`. Upstream documents cross-axis
stretch by default and resolves `hAlign ?? align` / `vAlign ?? justify`.
The current Rust wrapper already implements those choices with `Option::or`;
production and showcase code are unchanged.

- **02–03:** Existing `explicit_axes_and_aliases_accept_every_documented_alignment`
  checks all four cross-axis and six main-axis modifier values, for explicit
  props and aliases, and rejects accidental modifiers on the other axis.
  Added `omitted_alignment_leaves_native_flex_defaults_without_axis_modifiers`
  compares omission with four explicit `None` props and asserts vertical direction
  with no alignment modifiers. The inspected flex CSS leaves native stretch in
  effect; the existing browser suite measures default children filling the width
  of the no-wrap column in LTR and RTL.
- **04:** Added
  `explicit_alignment_overrides_every_alias_without_changing_the_other_axis`.
  It compares rendered output with the explicit-only baseline for all 4 × 6
  explicit alignment combinations, all conflicting/same-valued aliases, each
  single-axis override with the other axis supplied only by its alias, and both
  overrides together. Both-overrides cases require exactly one modifier per axis.

Local checks passed: `rustfmt --edition 2024 --check tests/v_stack.rs`,
`node --check tests/v_stack.browser.mjs`, and `git diff --check`. Executable suites
are `v_stack` and `v_stack.browser`; Cargo and Chrome execution are deferred to
the coordinator as instructed. These are rendering-contract and existing layout
assertions, not pinned screenshot comparisons. No visual parity, manual device,
or spoken-output claim is made. Parent closure remains with the coordinator.

## Closure assignment VStack-closure-05

Reviewed `AGENTS.md`, the saved VStack tree/notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`.
Read the pinned VStack and Stack sources after matching their Git blob hashes
against the fetched `476a3153417dbf75c565f7df05b0784e94ddd59e` tree
(`026c3912cf2706dab6feecd84fc996e3557fcb40` and
`c56d72759ad2f6f86102228e22c3123530b32894`). Downloaded/read the owning
`Stack.doc.mjs`, hash `693dd96792823c2ee528696dc80d5a4123b9aef9`.
Existing behavior meets the assigned contract; production/showcase code is unchanged.

- **05:** `every_wrap_matches_vertical_stack_and_omission_has_no_reflection`
  compares all three wrap variants against vertical Stack output and asserts
  exactly one correct reflection for explicit values. Omission matches Stack's
  native default. Existing `v_stack.browser` compares computed nowrap/wrap/
  wrap-reverse and used column positions in LTR and RTL.
- **06:** `gap_and_every_padding_prop_accept_the_full_spacing_scale` asserts
  exact gap reflection and token for all eleven steps.
  `omitted_spacing_is_not_the_playground_gap_or_explicit_zero` asserts omitted
  spacing equals explicit None, emits no gap/padding declarations, and differs
  from explicit zero and gap 2. Upstream requires numeric JSX (`gap={2}`, not
  `gap="2"`); the Rust adaptation uses the closed `SpacingStep` enum, not strings.
  The metadata's playground gap 2 is sample content, not an API default.
- **07:** The same full-scale test asserts all four uniform-padding edge tokens
  and exactly four declarations for every step, including zero.
- **08:** The full-scale test asserts only two inline-edge declarations.
  `inline_padding_overrides_uniform_padding_at_every_spacing_step` additionally
  asserts both inline tokens override conflicting uniform padding while both
  block tokens remain unchanged, including zero, in LTR and RTL.

Executable suites: `v_stack` and `v_stack.browser`. Local standalone rustfmt,
Node syntax and diff checks are recorded in the assignment evidence. Cargo and
Chrome execution are deferred to the coordinator. These are rendering-contract
and layout tests, not visual parity evidence. No manual device or spoken-output
checks were performed. Parent closure remains with the coordinator.

**BLOCKED (pinned appearance only):** reproducible pinned VStack reference
captures are absent. Appearance closure requires captures with recorded
viewport/theme/font/browser settings and an executable pixel comparison against
Rust output; DOM/geometry assertions cannot substitute for that comparison.

## Blocked shared edge case

A matching inline dimension declared with `!important` still wins over a sizing prop. Shared [`src/stack/stack.rs`](../src/stack/stack.rs) appends size declarations after caller CSS; that covers ordinary declarations, but priority defeats source order. Replacing the caller's matching declaration regardless of priority would need a change in that shared owner, outside this assignment.

```sh
SHOWCASE_URL=http://127.0.0.1:8117 node tests/v_stack.browser.mjs
```
