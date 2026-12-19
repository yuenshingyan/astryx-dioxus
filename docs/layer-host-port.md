# Layer corrective-host prerequisite

This ports the pinned `Layer/layerHost.ts` resolver and its private integration
boundary reader, and uses them in HoverCard's existing inert-marker mount path.
It is not a public portal API, a full context-layer renderer, or completed
HoverCard/Layer/hint migration. No canonical checkbox, inventory count, queue
assignment/result, archive or hold changes.

## Source ownership and selection

The source is Meta Astryx revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`: `Layer/layerHost.ts`, its tests,
`Layer/layerPortalBoundary.test.ts`, and the independent
`privateAttributes/layerPortalBoundary.stylex.ts` / `layerRoot.stylex.ts` owners.
Raw bytes are verified against that revision's Git tree with separate SHA-256s.

`src/layer/layer_host.js` preserves all 61 unsafe tags and the source walk:

- Resolve from the intended inline parent's position, not the trigger or body.
- Return no corrective target for an already-safe position, including safe
  inline content inside a renderer-managed tree.
- Escape the outermost unsafe ancestor, not merely the nearest safe wrapper.
  An outer structural container remains relevant even beyond a safe list item.
- Escape a declared integration-managed root when correction is necessary.
  The exact private `external` marker is read from its own owner module; a
  non-editable wrapper is not inferred to be managed.
- Respect a declared layer-owned scope against an outer managed root, unless
  a farther unsafe ancestor requires escaping it too.
- Stop before the nearest native dialog, including while it is closed. A raw
  native popover is not automatically a marked layer root.

The resolver itself moves nothing. `src/layer/layer_host.rs` composes a scoped
source prelude from the original Layer/private-attribute owners; there is no
new registry, public signature, dependency or guessed root/fallback policy.

## Existing HoverCard integration

The inert `<template>` remains at the original render position. HoverCard
surfaces receive the existing layer-root mark through its private-attribute
owner during Rust rendering, before nested surfaces select their hosts. This
keeps a nested correction in its outer HoverCard rather than escaping a managed
root and breaking the outer preview's DOM-containment timers. Other layer
families are not automatically marked by this change. The actual surface
stays immediately before that marker when safe, or is appended to the
source-selected corrective host. The former local walker omitted structural
and inline tags and walked beyond native dialog boundaries.

Showing the surface supplies the actual positioning element as the native
Popover API's invoker source, checked against that element's own window. This
preserves adjacent keyboard entry in supporting browsers despite corrective
placement. The existing unsupported-Popover guard is unchanged; no new visibility
fallback is introduced. Existing refs, visibility requests, caller-controlled
state, hover/touch timing, direction handling and disposal remain owned by HoverCard.

This remains a physical-node adaptation inside the existing Dioxus renderer,
not proof of React portal event semantics. Explicit integration marks in tests
are declared boundary fixtures, not a live rich-text editor implementation.
It does not add automatic marks to all layer families, establish event delivery
across renderer roots, rehost on every live ancestor change, or reproduce all
writing/theme inheritance from the unported context-layer controller. Existing outer-owner cleanup and
late ref binding remain distinct from a full hosting controller.

## Evidence

- Source-backed inventory drives real-DOM checks for every one of the 61 tags.
- Boundary cases cover safe/unsafe wrappers, declared renderer/layer ownership,
  ownership reset above an unsafe ancestor, nearest native dialogs and scope.
- HTML-parser cases keep rich content inert inside paragraph/table/list/select
  template markers; separate SSR tests render actual Rust HoverCard markup.
- A second document exercises resolver ownership without global document lookup.
- `examples/layer_hosts.rs` and its managed browser suite exercise actual compiled
  HoverCards: safe placement, phrasing and structural correction, integration
  and layer-owned boundaries, actual nested HoverCard containment across its
  outer hide-delay, callback delivery after movement, native Tab entry, retained
  scope variables, native-modal containment and owner disposal. Example-only
  changes also select this focused verification; SelectableCard layer compatibility
  remains in the affected consumer set.

Pointer/key interactions use trusted CDP input. Owner removal is an explicit
programmatic application operation, not a claim that a pointer reaches a toggle
covered by an open native preview. SSR, parser probes, raw source execution and
compiled integration are reported separately. They do not prove hydration,
physical devices, speech, independent React paint or complete cross-copy/context
interoperability.

The [verification record](prerequisite-implementation/Layer-host-verification.json)
records executed checks, source fingerprints and limitations. All earlier
HoverCard assertions and 75-second browser process budgets remain; no suppression,
automatic retry, comparator/tolerance/trace relaxation, private-history import,
canonical closure or inventory credit is authorized. Full context rendering,
scoped inheritance, anchored hints and the eight `useKeyboardHint` details remain open.
