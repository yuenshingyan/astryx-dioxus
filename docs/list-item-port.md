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

## Blocked implementation

- **ListItem:02–03, :05 (interactive), :06**, and the interactive/example states in **:12–14**: The pinned spec (FR1, AR2) and `Item/Item.tsx` place disabled focusability and activation cancellation, selected state (`aria-current`, not `aria-selected` for a listitem), invisible native actions, and nested-control delegation in Item. The prerequisite is `src/item/component.rs`; it must keep caller-owned slot controls independent of the row action and use the existing `src/utils/safe_url.rs`, `src/link/compute_target_and_rel.rs`, and `src/hooks/use_clickable_container.rs` for shared URL, `_blank`, and delegation rules. Do not implement a separate ListItem-only action surface.
- **ListItem:07 (keyed)**: The List-side identity adapter can live in `src/list/`, but there is no shared motion handle or reorder API. Prerequisite paths are `src/motion/animated_layout.rs`, `src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/reorderable/create_reorderable.rs`, `src/reorderable/mod.rs`, and `src/lib.rs`; see [List port](list-port.md). Swipe action identity also needs the Swipe host below.
- **ListItem:08–10**: Modern attachment and deprecated precedence are Item-owned (`src/item/component.rs`), distinct from the Swipe-owned runtime upstream. An owner-preserving port needs a Swipe module (new `src/swipe/mod.rs`, `src/swipe/create_swipe.rs`, `src/swipe/swipe_host.rs`, and `src/swipe/swipe_actions_layer.rs` for the deprecated path), with registration/export in `src/lib.rs`. ListItem can then attach its item key and forward both APIs. Touch/pen/trackpad input, clipping and dismissal during gestures, removal hold, and alternate-action verification remain open; there is no ListItem-local substitute.
