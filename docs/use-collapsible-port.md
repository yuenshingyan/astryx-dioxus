# useCollapsible port

Compared [the hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Collapsible/useCollapsible.ts), its API doc, its consumers, and the custom disclosure template at Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The checklist remains open.

## Implemented

- **01, 03:** The public `use_collapsible` hook exposes `is_enabled`, `is_open`, and `toggle`. `CollapsibleBehavior` accepts `false.into()`, `true.into()`, or `Config(...)` for standalone defaults and controlled state. `false` means the caller should not expose a disclosure control; it does not force the panel closed or guard direct calls to `toggle`. This is how the pinned hook separates enablement from state and ownership.
- **02, 03:** A value-bound group ignores standalone configuration even when initializing the hook's fallback state. If an item detaches from the group and becomes uncontrolled without remounting, it starts from the open fallback, not from the previously ignored local default. The existing Collapsible and Banner props still use the same shared hook through an internal adapter.
- **04:** The Collapsible showcase includes **useCollapsible — Custom Disclosure**, a Card with a caller-rendered trigger and named details region, without a `Collapsible` wrapper. The hook adds no markup or CSS and its API metadata has no named inline examples. The TS source has an unnamed `@example`. The separately owned Collapsible family template `CollapsibleHookUsage.doc.mjs` explicitly sets `exampleFor: 'useCollapsible'`.

## Verification only

- **01–03:** `tests/use_collapsible.rs` covers boolean enablement independently of open state, declined controlled requests, one-time defaults, and local notifications. The group regression now observes two uniquely valued probes: opening one closes the other, the group's initial selection overrides the other probe's local closed default, and only the group callback fires. Without a value, a probe inside the same provider keeps its local default and only notifies its local handler. The group regression drives both render passes: the provider publishes the selection, then the subscribed probes render it.
- **04:** The pinned hook doc mentions Card/Section internals, but pinned `Card/Card.tsx` and `Section/Section.tsx` do not call the hook or take disclosure props. Pinned `Collapsible/Collapsible.tsx` calls it, matching the port's compositional approach. `tests/collapsible.browser.mjs` checks accordion states on three separate Cards in multiple mode and three separate Sections in single mode. `tests/use_collapsible.browser.mjs` checks the custom disclosure's keyboard toggle, retained trigger focus, changing labels, and region linkage without the `Collapsible` wrapper. These are behavior assertions, not appearance comparisons.

## Blocked or open verification

- **04:** The coordinator needs to reconcile the requirement with the pin: Card and Section compose disclosure children rather than calling the hook internally, and the Collapsible-owned template is explicitly associated with the hook. No hook-owned appearance comparison applies; template appearance remains separate and unverified here.
- Rust suite execution, browser runs, and shared checks were left to the coordinator. No production code or CSS changed.
