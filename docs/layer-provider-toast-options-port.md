# Layer provider toast configuration: local recovery

Base: `cf31472b755f586fbe4af63b3f0bc7b71c475ec7`.
This is a local, partial prerequisite recovery. No push, merge, queue dispatch,
checklist closure or full Layer/Toast migration is claimed.

## Compatible configuration API

`LayerProviderWithOptions` and `LayerToastConfig` recover the provider-owned
configuration from saved `e4af6ede`, without adding a field to the existing public
`LayerProviderProps`. Its original two-field struct literal still compiles.
Both components use the same Layer-owned provider implementation and context;
no new wrapper provider, merged context, DOM wrapper or queue owner is introduced.

```rust
rsx! { LayerProviderWithOptions {
    toast: LayerToastConfig {
        position: ToastPosition::TopEnd,
        max_visible: 3,
        inset: ToastInset { bottom: Some(0), ..Default::default() },
    },
    p { "Application content" }
} }
```

A `(ToastPosition, usize, ToastInset)` tuple is also accepted. Defaults remain
bottom-end, five newest notifications and no toast-only override. Zero count
shows the whole queue, matching existing ToastViewport and pinned `slice(-0)`
behavior. Large counts saturate at the actual queue size; signed integer inset
limits remain the existing `i32` API. This does not expand the Rust numeric domain
to every JavaScript number or fractional offset.

Only the outer provider configures/owns the viewport. Nested providers share the
queue and ignore nested toast presentation while preserving independent subtree
insets. Changing settings does not recreate application scope, viewport, retained
newest row or application input. Hidden notifications remain available when the
visible limit increases.

## Delegated decision: explicit zero replaces the edge

The user delegated the choice with **“you decide”**. The selected behavior follows
`Layer/LayerContext.ts`'s documented per-edge replacement contract:

- `None`: inherit that provider edge.
- `Some(0)`: clear that reservation **for toasts only**.
- `Some(value)`: replace that toast edge; other omitted edges still inherit.

**Compatibility change:** callers previously using `Some(0)` to inherit must use
`None` instead. This applies to both explicit ToastViewport and the new provider
configuration. Default, nonzero and negative offsets retain their existing behavior.
Zero clears the declared reservation, not the viewport's internal safe-area/gutter
padding.

This intentionally differs from pinned `Toast/ToastViewport.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, which tests `if (inset?.top)` and the
other three edges by truthiness, thereby ignoring zero. It also changes the old
Rust `value != 0` behavior. The documentation/runtime conflict is not presented
as faithful implementation parity. The reproduced regression expected `0px` but
observed the inherited `56px`; both the failure and decision are retained in the
[receipt](prerequisite-implementation/layer-provider-toast-options.json).

## Fixtures and checks

The original top-end/three-visible and toast-above-56px-bar recipes are recovered
as separate fixtures beside the existing inset/bar example. IDs are distinct;
old placement/RTL/flip/clearing assertions remain unchanged. A separate reactive
fixture checks all four zero edges, inherited/partial overrides, root-over-nested
precedence, retained queue/viewport/row/input identity and input focus. Zero is
checked in computed top, bottom, left and right geometry, not only serialized CSS.

Rust coverage includes every position, default five, zero/unlimited and huge
counts, default new API and old-root precedence, each zero edge through explicit
ToastViewport, negative/extreme integer offsets, root/nested reactive settings,
whole-value nested inset clear/restore and unchanged application mount count.
These are bounded local DOM/SSR/geometry checks, not independently executed
upstream appearance, physical hardware or actual speech.

Local checks passed: 83 focused Rust tests across 18 targets, 77 library units,
22 rustdoc tests, strict focused Clippy, no-default library, showcase WASM,
format/CSS, index/plan validation and 27 planning regressions.

There are 26 browser-suite passes across an interrupted batch and an explicit
continuation, not one uninterrupted successful command. The 1200-second outer
command expired after 19 suites passed and while usePressFeedback was unfinished.
Sleep/wake events and owned orphaned preview/Chrome processes were observed;
logs were preserved and only those processes were stopped. The seven unfinished
suites then passed, including all 30 press-feedback PNG comparisons. The timeout
remains recorded; no assertion, comparator, 75-second suite budget or automatic
retry policy changed. Sleep observations are not a complete causal diagnosis.

Full local Rust suite/all-target Clippy and remote CI are separate, unrun gates.
Publication is not attempted while work must stay local.

## Still open

No fallback root, late import registration, cross-copy host registry, modal
rehosting, public useLayer renderer, context reset/default audit, identity or
hydration protocol is implemented here. Existing named reset/entrance/naming and
open-shadow work is not repeated. The source host remains directly referenced;
no-empty-DOM before enqueue is not no-Toast-import/code-loading evidence.

Further configuration-during-exit and timer-continuity matrices remain to be
verified; the existing Toast timing/exit checks are preserved but do not establish
all such combinations. Vertical writing, safe-area/device, independent upstream
paint, physical/cross-engine, actual speech and parent gates remain open.
The historical ProgressBar budget failure is not rerun or marked passed.
Inventory remains 209/261 integrated; the fourteen review results and 253 held
queue tasks are unchanged.
