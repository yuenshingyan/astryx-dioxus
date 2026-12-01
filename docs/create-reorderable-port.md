# createReorderable port — blocked

Queue `agent-02`. `COMPONENT_CHECKLIST.md` remains open.

## Source and saved work

At Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, the [factory and its options](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/reorderable/createReorderable.ts) carry the List-owned engine; `start(key)` delegates to that engine. `List/listReorderContext.ts` defines the optional session boundary. `List/listReorderEngine.tsx` owns the mounted-session registry, commits, drag preview, drop cue, scrolling, reorder mode, and announcements. `List/ListReorderHandle.tsx`, `List/ListReorderTouch.ts`, and `List/reorderModel.ts` own the handle, touch claim, and drop geometry respectively. The [factory doc](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/reorderable/createReorderable.doc.mjs) has no named inline examples. Its integration recipes use List/ListItem and a caller action that calls `start(key)`.

The current worktree and saved Git history have no reorder factory or List reorder session to extend. The static `List` does not take `reorderable`; `ListItem` does not take `item_key`. The [List port notes](list-port.md#blocked-implementation) already identify this boundary. A factory with a no-op `start`, a second List wrapper, or a session moved to `src/utils/` would not implement the pinned integration.

## Blocked implementation

- **:01–02, :04–06**: Committing through the latest callback, filtering and bounding rows, dispatching `start` to the last mounted session, pointer drag and cancellation, and keyboard/tap mode all need a mounted List-owned session and handle. Upstream also skips the callback when a drop leaves the row in its original position.
- **:03, :07**: The List prop must receive a factory-carried engine and ListItem must supply stable row identity separate from Dioxus's reconciliation key. Without this seam, the documented recipes cannot run, and the load boundary cannot be shown with both a plain List and an opted-in List.

The proposed Rust paths below are **outside this assignment** and were not edited:

| Required change | Paths |
| --- | --- |
| Factory module in its upstream `reorderable` namespace | `src/reorderable/mod.rs`, `src/reorderable/create_reorderable.rs` |
| List opt-in, session boundary, and keyed row handles | `src/list/mod.rs`, `src/list/component.rs`, `src/list/list_context.rs`, `src/list/list_item.rs`, `src/list/list_reorder_context.rs` |
| List-owned interaction and geometry | `src/list/list_reorder_engine.rs`, `src/list/list_reorder_handle.rs`, `src/list/list_reorder_touch.rs`, `src/list/reorder_model.rs` |
| Register the integration recipes if added to the shared showcase | `examples/showcase.rs` |

## Verification only (not run)

No behavior was changed, so no behavioral tests were added or run. Once the integration exists, Rust rendering tests should cover stable string and number keys, missing keys, and fixed rows omitting handles. Browser regressions should exercise same-task caller commits with the latest callback, no-op/cancel callback counts, fixed endpoints, focus and last-mounted routing (including unmount), keyboard/tap mode and announcements, DOM drag geometry and autoscroll, and loading no reorder asset for a plain List. Manual checks remain for native flick scrolling versus hold on touch and coarse pen, fine pen pickup, preview/drop-line appearance and cancellation against upstream, and announcement wording and focus with a screen reader. No browser, Rust build, or asset bundling was started.
