# List port

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/List/List.tsx`, `ListContext.tsx`, `ListItem.tsx`, `listLayoutUpdates.ts`, `listReorderContext.ts`, and the five recipes in `packages/cli/assets/templates/blocks/components/List/`.

## Implemented in this assignment

- **List:04–06**: List edge rules consume the nearest supported container's logical insets, without counting additional padding in intervening elements. A bleed row fills the list inline without cancelling the host's block padding. At a direct Card or rounded Dialog boundary the first and last rows take the remaining corner radius, except at the start when the List has a header. A nested Drawer, Popover, or automatically padded Layout region blocks the outer inset. Without a padding-sharing host, outset and bleed use padded geometry.
- **List:07 (theme)**: `--astryx-item-padding-inline` replaces the normal density or flush item inset. Outset uses that inset for its reach; bleed still respects the container's minimum content inset.
- **List:14–18**: `examples/showcase/list.rs` exposes **List — Basic**, **List — Bulleted Features**, **List — Message List**, **List — Ordered Steps**, and **List**. The Message List uses real 40px Avatar and Badge components. Its rows are static pending Item's action surface; it does not simulate activation with a no-op click handler.

## Existing behavior and verification still needed

- **List:01–03**: Existing density settings, divider spacing, header naming, native `ul`/`ol` with explicit `role="list"`, decorative markers, and custom ordered start were retained. Added coverage for defaults, a negative start, and an ordered list spanning a change in digit count. Bare caller-owned `li` rows still span both tracks of a decimal list; List does not draw custom markers in them or own their Tab order.
- **List:08 (static), List:13 (static)**: Updates without an animation handle remain immediate. ListItem still delegates static label, description, and start/end slots to Item. List still clips inline overflow without introducing a scroll container.
- **Verification only**: Run the coordinator's stylesheet bundle, Rust/WASM checks, and `tests/list.browser.mjs` / `tests/list_item.browser.mjs`. Still needed: rendered comparisons with the pinned examples, manual assistive technology, and cross-engine geometry (especially RTL, asymmetric padding, nested hosts, and the supported Dialog, BottomSheet, Section, and ScrollableArea hosts). No browser or Rust build was run for this assignment.

## Blocked implementation

- **List:01 (44px interactive target), List:13 (interactive and swipe rows), List:16 (message row activation)**: `src/item/component.rs` must supply the native action surface, associated state and accessible name, and the swipe integration. The shared touch geometry controller already exists at `src/utils/touch_hit_area.rs`; it needs an actual row action to extend. See [ListItem](list-item-port.md).
- **List:03 (shared counter column)**: Current counters can grow but do not share one intrinsic track across rows. The missing Item-owned content track must group label and optional start/end slots without altering their layout or ownership. That requires changes to `src/item/component.rs`.
- **List:07 (deprecated `edgeCompensation: 'inline'`)**: The existing public `ListProps.edge` is a `ListEdge`; an omitted edge and an explicit `Padded` are indistinguishable. Upstream precedence needs a public prop change (e.g. `Option<ListEdge>` in `src/list/component.rs`) and approval before changing the direct `ListProps` API.
- **List:08 (animated updates)**: The shared, opt-in layout handle must live outside List, in `src/motion/animated_layout.rs` and `src/hooks/use_animated_layout.rs`, with registration/export in `src/hooks/mod.rs` and `src/lib.rs`. The List-side snapshot adapter and keyed rows depend on that handle; a List-only motion switch would not coordinate movement through the caller's container.
- **List:09–12**: The public reorder adapter belongs in `src/reorderable/create_reorderable.rs` and `src/reorderable/mod.rs`, re-exported by `src/lib.rs`. List owns the session/handle integration, but cannot ship the requested API inside the allowed paths. That leaves caller-owned commits, fixed rows, pointer drag and cancellation, keyboard/tap mode, announcements, and programmatic `start(key)` open.
