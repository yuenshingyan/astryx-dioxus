# useCollapsible port

Compared [the hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Collapsible/useCollapsible.ts), its API doc, its consumers, and the custom disclosure template at Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The checklist remains open.

## Implemented

- **01, 03:** The public `use_collapsible` hook exposes `is_enabled`, `is_open`, and `toggle`. `CollapsibleBehavior` accepts `false.into()`, `true.into()`, or `Config(...)` for standalone defaults and controlled state. `false` means the caller should not expose a disclosure control; it does not force the panel closed or guard direct calls to `toggle`. This is how the pinned hook separates enablement from state and ownership.
- **02, 03:** A value-bound group ignores standalone configuration even when initializing the hook's fallback state. If an item detaches from the group and becomes uncontrolled without remounting, it starts from the open fallback, not from the previously ignored local default. The existing Collapsible and Banner props still use the same shared hook through an internal adapter.
- **04:** The Collapsible showcase includes **useCollapsible — Custom Disclosure**, a Card with a caller-rendered trigger and named details region, without a `Collapsible` wrapper. The hook API doc has no inline examples; the related Collapsible family template `CollapsibleHookUsage` names the hook in its own metadata. The hook adds no markup or CSS.

## Verification only

- **02, 03:** Group precedence, owner-only controlled state, and uncontrolled updates plus optional notification were already present. `tests/use_collapsible.rs` exercises these paths directly, including declined controlled requests, one-time defaults, standalone values, and group-only notifications with conflicting local configuration. It also checks boolean enablement and the fallback when group ownership is removed. The group regression drives both render passes: the provider publishes the new selection, then the subscribed probe renders it.
- **04:** The pinned hook doc mentions Card/Section internals, but the pinned `Card/Card.tsx` and `Section/Section.tsx` do not call the hook or take disclosure props. The existing Card/Section showcases compose disclosure children, including grouped accordions. No changes are needed to `src/card/card.rs` or `src/section/component.rs` for the pinned source.

## Blocked or open verification

- No implementation blocker for this assignment. The browser test in `tests/use_collapsible.browser.mjs` checks keyboard open/close, retained trigger focus, changing labels, and the region's ARIA linkage in the custom disclosure. It has not been run. Manual visual comparison with the upstream template and spoken assistive-technology output remain open.
- Targeted rustfmt, JavaScript syntax, and whitespace checks only. Rust builds/tests, the browser run, and shared checks were left to the coordinator. No CSS changed.
