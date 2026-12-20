# ListItem port boundary

`src/list/list_item.rs` composes Item on a native `li` and inherits density, edge treatment, marker style, and dividers from List. Circle, disc, and decimal markers are decorative. Dividers appear between rows, not after the last row. Static rows add no tab stop; controls in slots remain caller-owned. The approved action/state/link/delegation adapter below reuses Item rather than adding another interaction engine.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `List/ListItem.tsx` (`e21993d1e4c317d28a66700cf8b786db10e154c7`) and its spec (`7cf5a2551e2134f8a77383ed06f54c734f00571b`). The List showcase uses ListItem for all five named patterns. List now provides bleed corner handoff at eligible Card and Dialog boundaries; see [the List port](list-port.md) for the geometry and verification status.

Historical verification only: at the static checkpoint, all five standard Rust checks and four Chrome suites were reported passed. SSR verified inherited settings and slot markup; Chrome verified native list-item semantics, spacious flush geometry, divider placement, and marker styling. Published visual parity and manual assistive technology were not verified.

## Numbered-marker follow-up

Decimal markers now use the body font size and line height, keep the digits and period together, and use the row's logical inline inset before a long counter pushes its label inward. This ports the ordinary counter hang from `ListItem.tsx`, not the shared counter column or Markdown's outside-marker rules. `tests/list_item.browser.mjs` adds a focused LTR/RTL probe for the marker width with and without the inset. The coordinator verification below now includes the live showcase probe.

## Named examples

`examples/showcase/list_item.rs` adds the four ListItem recipes from the pinned `packages/cli/assets/templates/blocks/components/ListItem/` directory, separately from the existing List recipes:

- **ListItem:11** — `ListItemBasicItem`, **List Item — Basic**: Account settings with three label/description rows.
- **ListItem:12** — `ListItemShowcase`, **ListItem**: Settings with leading icons, descriptions, and trailing badges.
- **ListItem:13** — `ListItemWithMedia`, **List Item — Media**: Team rows with small avatars, an invite icon, and status badges.
- **ListItem:14** — `ListItemWithMetadata`, **List Item — Metadata**: Compact Inbox with leading status icons and trailing count badge and date text.

The three interactive upstream recipes now forward the source's no-op actions: four Settings actions, three Team actions, and two Inbox actions. Launch checklist is selected; Old incident report is disabled but remains static, as in the source. Basic and alignment examples remain static, with an additional separate static label/rich/slot fixture. Diagnostic action/delegation probes are separate from the named source recipes.

## Existing behavior and verification only

- **ListItem:01, :04, :05 (static), :07 (unkeyed)**: Existing Item alignment and List density/edge inheritance, string truncation and caller-owned rich text, static native list rows, and immediate unkeyed updates without reorder handles were retained. No ListItem-specific size or color enum was added.
- `tests/list_item.rs` covers alignment forwarding and default semantics, inherited List settings, string clamp attributes, rich content without default clamp attributes, and a caller-owned slot control. `tests/list_item.browser.mjs` adds geometry checks for both slots in all three alignments, observed string overflow and rich wrapping, and content checks for the four named recipes. The existing divider and LTR/RTL counter probes remain in place.
- Historical recovery reports recorded the CSS bundle check, Rust formatting, the WASM examples build, both then-existing `list_item` Rust tests, and `tests/list_item.browser.mjs` in Chrome as passed. Those results do not verify this action-forwarding change. Manual screen-reader checks and visual comparison with the pinned examples remain open. Device checks for swipe are deferred until the swipe runtime exists.

## Approved action/state/link/delegation forwarding

This separately approved implementation starts from `9daed2ab4b2db6ee773d0df3f5337195bed38f81`. The applied prerequisite review is `docs/prerequisite-reviews/ListItem.json` in the coordinator worktree. Pinned `List/ListItem.tsx`, `Item/Item.tsx`, and the Settings/Media/Metadata templates were read from the coordinator's `list-item-d993c56d` evidence cache at the source pin above.

- `onclick: Option<EventHandler<MouseEvent>>` now belongs to Item's native action control, **not** the old GlobalAttributes bubbling `li` listener. Its native MouseEvent payload and cancellation behavior pass through unchanged. A sibling slot control does not invoke that action. For a caller's explicit parent-owned role, Item retains its own role-sensitive root callback/keyboard contract.
- `href`, `target`, `rel`, `interactive_ref: Option<Signal<ClickableContainerRef>>`, `is_disabled`, and `is_selected` forward directly. Defaults remain `None`/false: no action is invented. Ordinary selected `li` uses `aria-current="true"`, not `aria-selected`; caller-current and eligible explicit-role behavior remain Item-owned.
- `href` wins over `onclick`. Item owns safe-URL filtering, disabled keyboard-reachable native controls, `_self`/`_blank` validation, and Link's exact case-sensitive rel token merging (including preservation of existing duplicate tokens). Disabled/unsafe links lose href/target/rel rather than keeping a navigable destination.
- Delegation ignores conflicting action/link props and adds no second native action or root tab stop. The caller mounts the referenced control and owns its disabled policy. Existing Item listeners compose with raw root listeners; independent start/end controls remain independent even when the delegated surface is disabled.
- No Item, shared hook, URL helper, CSS or export changes are part of this adapter. Coordinator-owned runner selection adds the public adapter and shared-consumer suites. Coarse-pointer neighbor hit bands are not implemented or claimed.

### Added/recovered checks

- `tests/list_item.rs`: preserves original static assertions; adds inherited action anatomy, independent slot markup, link precedence/safety/targets/exact rel tokens, disabled native button semantics, delegation, source recipe states and separate static fixtures. Callback fixtures are constructed inside a VirtualDom runtime.
- `tests/list_item_closure.rs`: recovers the entire repaired suite at `f86f9ff4e02515d00f7cc72477dbe4db76215360` (36 inheritance combinations, standalone defaults, richer slot anatomy and immediate unkeyed updates). Adds live selected/disabled/link restoration and neighbor isolation plus caller-current/parent-role assertions. Unkeyed DOM updates do not establish keyed motion.
- `tests/list_item.browser.mjs`: retains all existing geometry/counter/overflow/AX assertions and the smaller recipe matrix; recovers the richer enclosing recipe assertion union at `9b057c658b09515a82b6fcc1d3abdf0888cd3b0c`. Exact action classes are expected where the source recipes now have actions. The former no-action assertion is retained against explicit static fixtures, Basic and alignment, rather than dropped.
- New `tests/list_item_actions.browser.mjs`: native CDP keyboard/pointer activation, callback payload/scope and cancellation, selected/disabled transitions, disabled Tab reachability, safe href precedence, exact `_blank` tokens, one delegated primary control, once-only surface/direct activation, root listener composition and independent slot controls. Synthetic cancellation probes are distinguished from trusted input; outputs are diagnostic caller-owned state, not a production acknowledgment protocol.

Worker phase only: `cargo fmt --check` and `git diff --check` passed. The worker ran no builds, Rust tests, Clippy, WASM compilation or browser suites. Later coordinator execution is recorded below. Coordinator verification should start with Rust `list_item` and `list_item_closure`, then existing `item`, `item_closure`, `list`, `list_closure`, `link` and the review's shared-consumer regressions. Run the existing `list_item` browser file and the new `list_item_actions.browser.mjs` against the rebuilt showcase under the existing serialized browser harness; no runner or invented existing browser suite was added. Full CI and independent pinned appearance/device/speech checks remain required.

## Coordinator execution

Both approved implementations were developed in isolated main-based worktrees.
This adapter passed 44 focused Rust tests, the complete 1,907 Rust/doc-test suite,
strict native and WASM Clippy, no-default-feature library checking and WASM showcase
checking. Six compiled browser suites passed: `list_item_actions`, `list_item`,
`item`, `item_closure`, `list` and `list_closure`. Independent read-only code review
found no bounded blocker. This is execution evidence, not pinned-paint or device proof.

Two draft fixture compile errors used nonexistent mounted/pointer builder setters.
The fixtures now use existing typed attributes, without adding an unapproved API.
A new broad SSR tab-index assertion incorrectly included a caller-owned Avatar.
The corrected oracle checks each root `li` and positively checks that the Avatar
remains keyboard-reachable. Existing static and slot-control assertions remain.
The failing logs are retained in coordinator evidence. No production workaround,
suppression, comparator/budget change or automatic retry was used.

Source hashes and executed check commands are recorded in the separately generated
`ListItem-actions-verification.json` receipt. Publication still requires unchanged
exact-head dual first-attempt CI, equal trees, confirmed merge and source revalidation.
No canonical detail, parent or inventory count is advanced by this contribution.

## Blocked implementation and acceptance

This is not requirement closure or inventory/parent acceptance. **ListItem:07–10**, the full inventory and parent gates remain open.

- **ListItem:07 (keyed)**: The List-side identity adapter can live in `src/list/`, but there is no shared motion handle or reorder API. Prerequisite paths are `src/motion/animated_layout.rs`, `src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/reorderable/create_reorderable.rs`, `src/reorderable/mod.rs`, and `src/lib.rs`; see [List port](list-port.md). Swipe action identity also needs the Swipe host below.
- **ListItem:08–10**: Modern attachment and deprecated precedence are Item-owned (`src/item/component.rs`), distinct from the Swipe-owned runtime upstream. An owner-preserving port needs a Swipe module (new `src/swipe/mod.rs`, `src/swipe/create_swipe.rs`, `src/swipe/swipe_host.rs`, and `src/swipe/swipe_actions_layer.rs` for the deprecated path), with registration/export in `src/lib.rs`. ListItem can then attach its item key and forward both APIs. Touch/pen/trackpad input, clipping and dismissal during gestures, removal hold, and alternate-action verification remain open; there is no ListItem-local substitute.
