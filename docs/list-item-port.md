# Static ListItem checkpoint

`src/list/list_item.rs` composes Item on a native `li` and inherits density, edge treatment, marker style, and dividers from List. Circle, disc, and decimal markers are decorative. Dividers appear between rows, not after the last row. The row adds no tab stop; controls in its slots remain caller-owned.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `List/ListItem.tsx` (`e21993d1e4c317d28a66700cf8b786db10e154c7`) and its spec (`7cf5a2551e2134f8a77383ed06f54c734f00571b`). The List showcase uses ListItem for all five named patterns. List now provides bleed corner handoff at eligible Card and Dialog boundaries; see [the List port](list-port.md) for the geometry and verification status.

At the static checkpoint, all five standard Rust checks and four Chrome suites passed. SSR verified inherited settings and slot markup; Chrome verified native list-item semantics, spacious flush geometry, divider placement, and marker styling. Published visual parity and manual assistive technology were not verified.

## Numbered-marker follow-up

Decimal markers now use the body font size and line height, keep the digits and period together, and use the row's logical inline inset before a long counter pushes its label inward. This ports the ordinary counter hang from `ListItem.tsx`, not the shared counter column or Markdown's outside-marker rules. `tests/list_item.browser.mjs` adds a focused LTR/RTL probe for the marker width with and without the inset. It has not been run against a live showcase.

## Named examples

`examples/showcase/list_item.rs` adds the four ListItem recipes from the pinned `packages/cli/assets/templates/blocks/components/ListItem/` directory, separately from the existing List recipes:

- **ListItem:11** — `ListItemBasicItem`, **List Item — Basic**: Account settings with three label/description rows.
- **ListItem:12** — `ListItemShowcase`, **ListItem**: Settings with leading icons, descriptions, and trailing badges.
- **ListItem:13** — `ListItemWithMedia`, **List Item — Media**: Team rows with small avatars, an invite icon, and status badges.
- **ListItem:14** — `ListItemWithMetadata`, **List Item — Metadata**: Compact Inbox with leading status icons and trailing count badge and date text.

The three interactive upstream recipes are shown as static content examples. They don't simulate activation, selected styling, or disabled styling while Item lacks those contracts.

## Existing behavior and verification only

- **ListItem:01, :04, :05 (static), :07 (unkeyed)**: Existing Item alignment and List density/edge inheritance, string truncation and caller-owned rich text, static native list rows, and immediate unkeyed updates without reorder handles were retained. No ListItem-specific size or color enum was added.
- `tests/list_item.rs` covers alignment forwarding and default semantics, inherited List settings, string clamp attributes, rich content without default clamp attributes, and a caller-owned slot control. `tests/list_item.browser.mjs` adds geometry checks for both slots in all three alignments, observed string overflow and rich wrapping, and content checks for the four named recipes. The existing divider and LTR/RTL counter probes remain in place.
- The recovery passed the CSS bundle check, Rust formatting, the WASM examples build, both `list_item` Rust tests, and `tests/list_item.browser.mjs` in Chrome. The browser suite checked the contents of all four recipes. The Basic recipe is verified as a label/description collection. The remaining recipes still lack the interactive states noted above. Manual screen-reader checks and visual comparison with the pinned examples remain open. Device checks for swipe are deferred until the swipe runtime exists.

## Closure assignment ListItem-closure-01

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and the recovery notes (`e0454060`, recovered from `6175572b`). The current
ListItem, Item, and existing focused ListItem tests are unchanged from that
baseline. Re-read the pinned `List/ListItem.tsx` and
`docs/specs/components/List/ListItem.spec.md` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`: FR1/AR2 delegate disabled and
selected semantics to Item, rather than defining another ListItem action model.

No production changes were needed for **:01** and **:04**.
`tests/list_item_closure.rs` adds these assertions:

- `list_item_inherits_each_density_and_edge_for_every_alignment`: all 36
  density/edge/alignment combinations, inherited row attributes and edge classes,
  and no independent size/color attributes.
- `standalone_list_item_defaults_have_no_state_or_optional_anatomy`: native `li`,
  center/balanced defaults, single-line string clamp, no description/slots/marker,
  and no default disabled/current/selected state or row action.
- `list_item_keeps_rich_clamping_and_slot_anatomy_caller_owned`: no automatic
  clamp on rich content, retained caller wrapping/two-line clamp, start avatar
  before the label/description and trailing badge/chevron/count/time after them.

Existing `list_item` Rust and browser suites additionally assert two string
clamps, rich label/description markup, both-slot alignment geometry, observed
ellipsis overflow, rich wrapping, actual Icon/Avatar/Badge showcase content,
and inherited compact/spacious/flush settings. These are behavioral/DOM checks,
**not pinned visual comparisons**. No reproducible pinned reference captures
with viewport, DPR, theme, fonts and state metadata, or runnable image comparison
for these rows, were found in the saved contribution. Appearance closure remains
blocked on those references and a real port/reference raster comparison.

**:02–03 remain blocked**: neither ListItem nor shared Item has `is_disabled`,
`is_selected`, or a row action API. Attribute passthrough cannot supply
focusable-disabled activation cancellation or controlled selected semantics.
Prerequisite: owner-preserving shared Item implementation in
`src/item/component.rs` (outside this assignment's allowed paths), followed by
ListItem forwarding and enabled/disabled/selected keyboard and pointer tests.
No ListItem-local substitute or passing state test is claimed.

For this assignment only `rustfmt --edition 2024 tests/list_item_closure.rs`,
`node --check tests/list_item.browser.mjs`, and `git diff --check` were run.
Cargo and Chrome were deliberately not run; executable suites `list_item`,
`list_item_closure`, and `list_item.browser.mjs` are declared for the coordinator.
No manual device or spoken-output verification is claimed.

## Closure assignment ListItem-closure-05

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes,
`e0454060`, and saved `6175572b`; `src/list/` and `src/item/` have no diff
from that saved baseline. No production changes were made. Re-read the pinned
ListItem source/spec (blob IDs above), and fetched Item/Item.tsx,
Swipe/createSwipe.ts and Swipe/swipeHost.ts directly at the same revision.
Their Git blob IDs are respectively `33a18f0c2710315510d38ea5edbbb9460bfbc4bc`,
`de727b39dcdd8b171f4cd1b708fe4c9490ad1691`, and
`506b544c923cfdf768a690843dd235b29d1c9702`.

- **:05**: `standalone_list_item_defaults_have_no_state_or_optional_anatomy`
  already asserts native static `li`, no anchor/button/tabindex. Invisible
  actions, target/rel and shared safe URL behavior remain blocked on Item's
  action API in `src/item/component.rs` (outside allowed paths). Existing
  Link helpers alone do not make ListItem a link.
- **:06**: Slot controls remain caller-owned, as asserted by
  `inherits_list_settings_and_keeps_actions_caller_owned`; this does not prove
  delegated surface activation. Item lacks `interactiveRef` and its precedence
  over onClick/href. Prerequisite: Item-owned delegation using the existing
  clickable-container hook, followed by ListItem forwarding and browser tests
  of surface activation, nested controls and one Tab stop.
- **:07**: Added
  `unkeyed_list_items_insert_reorder_and_remove_on_the_next_render_without_handles`:
  a live VirtualDom signal inserts/reorders/removes rows, checks ordered labels
  and row counts on the next render, and asserts no button, anchor, tabindex,
  identity attribute or inline animation. This is SSR update evidence only,
  not compositor timing evidence. Explicit item identity, motion and reorder
  integration remain blocked on the shared owners listed below; React/Dioxus
  reconciliation keys are not substitutes for itemKey.
- **:08**: No Swipe module or Item attachment exists. No passing swipe test is
  claimed. Prerequisite: the Swipe-owned createSwipe/host/layer runtime and
  public registration outside allowed paths, then Item attachment and keyed
  ListItem forwarding. Leading/trailing, reveal/commit, all three action
  variants, disabled entries, removal hold and callback identity require that
  runtime before meaningful interaction tests can be written.

Ran `rustfmt --edition 2024 tests/list_item_closure.rs`,
`node --check tests/list_item.browser.mjs`, and `git diff --check` only.
Cargo, Chrome, full checks, manual device and spoken-output checks were not run.
Coordinator suites: `list_item`, `list_item_closure`, `list_item.browser`.
These suites do not compare pixels: no reproducible pinned reference captures
or runnable raster comparison for these states were found. Visual parity is
not claimed; it requires original captures with viewport/DPR/theme/font/state
metadata and an actual output comparison.

### Integration compile repair

The coordinator reported E0425 in `list_item_closure` at checkpoint
`91f9cbdc02dc6b38875871fd6e94e3b50cbd60cf`. Added an explicit module-scope
import of `dioxus::dioxus_core::consume_context_from_scope`; the function is
exported by Dioxus core but not the Dioxus prelude. The unkeyed-update assertions
and production code are unchanged. Verified the export against locally installed
Dioxus sources; ran standalone rustfmt and `git diff --check`. Cargo and Chrome
remain unrun, as requested; coordinator must rerun the declared suites.

## Closure assignment ListItem-closure-09

Reviewed the saved baseline `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
recovery notes, and the recovered `e0454060` / saved `6175572b` contributions.
The current ListItem, shared Item, showcase and browser suite match the saved
baseline before this assignment. No production or example changes were needed
for the existing static content; no swipe implementation was found.

Re-fetched upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/List/ListItem.tsx`, its component spec, `Item/Item.tsx`,
its spec, `Swipe/createSwipe.ts`, `Swipe/swipeHost.ts`, and
`packages/cli/assets/templates/blocks/components/ListItem/ListItemShowcase.tsx`.
The ListItem contract FR1 forwards both swipe APIs; Item owns the attachment
and deprecated precedence, and Swipe owns the runtime.

- **ListItem:09 — BLOCKED.** List already declares `overflow-inline: clip`,
  but neither Item nor ListItem accepts swipe configuration and there is no
  Swipe runtime. Clipping CSS alone does not verify a translated row. The
  prerequisite is an owner-preserving shared Swipe runtime and Item attachment
  in the paths below, outside this assignment's allowlist. Then ListItem can
  forward the configuration/key and test touch, pen, two-finger trackpad,
  mouse-drag/wheel exclusion, vertical scrolling, inline clipping, own-content
  tap dismissal without activation/press paint, outside press, scroll with
  focus outside, Escape, and keyboard/mouse access to each alternate action.
  No passing gesture, dismissal or alternate-action assertion is claimed.
- **ListItem:10 — BLOCKED.** Neither modern nor deprecated props exist in the
  Rust API. Upstream Item explicitly ignores both deprecated props whenever
  modern `swipe` is present, even if its host serves no row; the deprecated
  path defaults to reveal. Prerequisite: shared Item's modern attachment and
  deprecated layer/behavior support, then ListItem forwarding and executable
  default/explicit-behavior/coexistence tests. Adding inert props here would
  falsely promise compatibility and is not an implementation.
- **ListItem:12 — partial, closure BLOCKED.** Existing `ListItemShowcase`
  contains all four source labels/descriptions, leading icons and the two
  trailing badges. Extended `list_item.browser`'s `assert.deepEqual(patterns,
  ...)` to assert Settings header, every ordered label/description, SVG
  presence, badge text and blue/purple variants, and exact start/content/end
  slot order (including absent end slots). Existing
  `inherits_list_settings_and_keeps_actions_caller_owned` verifies static
  ListItem inheritance and independent slot-button markup. These are DOM/SSR
  assertions, not pinned appearance comparisons. The original showcase gives
  all four rows `onClick`; shared Item's invisible action/press support in
  `src/item/component.rs` is required before faithfully forwarding it here.
  Reproducible pinned reference captures with viewport, DPR, theme, fonts,
  state and capture recipe, plus a runnable actual port/reference raster
  comparison, are also required; none are supplied for this recipe. No visual
  parity, manual device or spoken-output verification is claimed.

Executable coordinator suites: `list_item`, `list_item_closure`, and
`list_item.browser`. Ran `node --check tests/list_item.browser.mjs`, JSON
parsing of the assignment evidence, and `git diff --check`. Cargo, Chrome,
full shared checks and browser comparisons were deliberately not run.
The evidence file records these partial assertions and exact blockers, not
parent closure.

## Closure assignment ListItem-closure-13

Reviewed the saved baseline `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and recovered `e0454060` / saved `6175572b`.
The current ListItem, shared Item and named recipes have no diff from that
baseline. No production or showcase changes were needed for static slots.
Re-fetched ListItem source/spec and both named recipes at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The recipe blob IDs are
`e23a77c8cf7f9324d13dbfde7c078d39c7c9c489` (Media) and
`372cd63402785d0e0070153bc299e275439fe9a5` (Metadata).

Extended `list_item.browser`'s `assert.deepEqual(patterns, ...)`:

- **ListItem:13**: Team header; all three ordered labels/descriptions;
  two small Avatars versus the invite row's small SVG Icon; Owner/purple and
  On call/blue trailing badges; exact start/content/end order and no invite
  end slot.
- **ListItem:14**: Inbox header; all three ordered labels/descriptions;
  compact density and small leading SVG Icons; trailing 3/blue count badge,
  Yesterday and Apr 12 text; exact start/content/end order.

Existing `list_item_keeps_rich_clamping_and_slot_anatomy_caller_owned` in
`list_item_closure` additionally asserts leading avatar markup before the
label/description and trailing badge/count/time markup after them. These are
static DOM/SSR contracts, not visual comparisons or interaction verification.

**Both requirements remain BLOCKED for full recipe closure.** Media's upstream
rows all have onClick; Metadata's first row is selected and actionable, second
is actionable, and third is disabled. Shared Item still lacks those APIs.
Prerequisite: owner-preserving action/press and selected/disabled support in
`src/item/component.rs` (outside allowed paths), then ListItem forwarding and
recipe interaction/state tests. No fake click handlers or local action model
were added. Pinned appearance also requires reproducible original captures
with viewport, DPR, theme, font, state and capture recipe metadata, plus a
runnable actual port/reference raster comparison. No such captures/comparison
were found for these recipes; the extended DOM assertions do not prove parity.

Ran `node --check tests/list_item.browser.mjs`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, full shared checks and visual comparisons
were not run, as instructed. Executable coordinator suites: `list_item`,
`list_item_closure`, and `list_item.browser`. No manual device checks or spoken
output are claimed; parent closure remains with the coordinator.

## Blocked implementation

- **ListItem:02–03, :05 (interactive), :06**, and the interactive/example states in **:12–14**: The pinned spec (FR1, AR2) and `Item/Item.tsx` place disabled focusability and activation cancellation, selected state (`aria-current`, not `aria-selected` for a listitem), invisible native actions, and nested-control delegation in Item. The prerequisite is `src/item/component.rs`; it must keep caller-owned slot controls independent of the row action and use the existing `src/utils/safe_url.rs`, `src/link/compute_target_and_rel.rs`, and `src/hooks/use_clickable_container.rs` for shared URL, `_blank`, and delegation rules. Do not implement a separate ListItem-only action surface.
- **ListItem:07 (keyed)**: The List-side identity adapter can live in `src/list/`, but there is no shared motion handle or reorder API. Prerequisite paths are `src/motion/animated_layout.rs`, `src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/reorderable/create_reorderable.rs`, `src/reorderable/mod.rs`, and `src/lib.rs`; see [List port](list-port.md). Swipe action identity also needs the Swipe host below.
- **ListItem:08–10**: Modern attachment and deprecated precedence are Item-owned (`src/item/component.rs`), distinct from the Swipe-owned runtime upstream. An owner-preserving port needs a Swipe module (new `src/swipe/mod.rs`, `src/swipe/create_swipe.rs`, `src/swipe/swipe_host.rs`, and `src/swipe/swipe_actions_layer.rs` for the deprecated path), with registration/export in `src/lib.rs`. ListItem can then attach its item key and forward both APIs. Touch/pen/trackpad input, clipping and dismissal during gestures, removal hold, and alternate-action verification remain open; there is no ListItem-local substitute.
