# Layer-scoped context owner audit

Source-only assessment of `37aba48af93009382c3e3fa97f0075b16d25e098` against
Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The preceding [toast configuration recovery](layer-provider-toast-options-port.md)
is retained; this audit neither repeats it nor implements context fixes.

## Inventory, not runtime completion

A complete selected-source traversal obtained 2,750 regular `.ts`, `.tsx`, `.js`,
`.jsx` and `.mjs` files under pinned `packages/core/src` (33,919,118 bytes).
Every selected file hash was checked. All factory/module references were searched,
including component-local declarations in Breadcrumbs, RadioList and ToggleButton.
Imports, the factory definition, boundary consumers and test-only calls were
classified separately. No renamed/namespace factory usage was found among the
production references. There are **36 literal-named production declarations in
30 files**, not 36 filenames ending in Context.

An earlier all-packages extraction hit its selected-size guard. Its partial
result was not treated as a complete inventory. A separate core-only traversal
completed within the same limits; links were not followed and no source was
executed. This is a Core-source audit, not a claim about every monorepo package.

Two read-only researchers inspected 18 contexts each, their actual local owners
and meaningful consumers. The coordinator verified the enumeration, key source
contracts, local paths and unchanged historical queue/review data. Their findings
are recorded in the [machine-readable audit](layer-context-owner-audit.json).
Research is not Rust/browser/upstream execution or independent runtime proof.

| Classification | Count |
|---|---:|
| Scoped counterparts already provided by the boundary | 13 |
| Of those, default expressible in the existing local model | 9 |
| Of those, default not expressible | 4 |
| Missing boundary counterparts | 23 |
| Of those, an existing local context needs assessment/wiring | 13 |
| Of those, no equivalent context representation exists | 10 |
| Existing missing contexts already able to express the default | 2 |
| Additional local boundary entries without scoped-factory counterparts | 4 |

“Expressible” only concerns the declared outside/default state, not complete
provider fields or behavior. A default-looking component does not prove the whole
context is absent. Counts are prerequisite findings, not checklist closures.

## Every production scoped declaration

`Reset` means the current boundary explicitly supplies that counterpart.
`Default` means its current type can encode the declared default. Local files,
exact declarations, source lines, hashes and individual actions are in the JSON.

| Upstream context | Declared default | Reset | Default | Local issue / next action |
|---|---|:---:|:---:|---|
| AvatarSize | 36 | yes | yes | Retain numeric owner default. |
| AvatarGroup | null | yes | yes | Retain optional group owner. |
| Breadcrumb | default variant, slash | yes | yes | Local separator sentinel resolves to slash. |
| ButtonGroup | null | yes | yes | Preserve independent compatibility constraints. |
| ChatMessage | null | no | no | Nullable sender/density owner; do not override standalone Metadata fallback. |
| ChatList | null | no | no | No list context; provider/consumer and omitted-density API work first. |
| CheckboxRowPress | false | no | no | No context; reconcile row-owned checkbox press coordination. |
| CheckboxList | null | no | no | Nullable whole owner; no synthetic callback/settings. |
| CollapsibleGroupPresentation | null | no | yes | Existing optional presentation; preserve shared coordination. |
| DropdownMenuSurface | null | no | no | No full surface host/owner context; eligibility enum is not equivalent. |
| DropdownMenuRootOpen | null | no | no | No companion context; false is not the outside default. |
| DropdownMenu | null | no | no | Whole owner split across DOM/JS/props; no dummy close callback. |
| FormLayout | vertical, optional settings unset | yes | yes | Preserve unset optionality/error settings. |
| IconDefaultSize | null | yes | no | Public concrete-size signal; Medium is not absence. |
| InputGroup | null | no | no | Missing distinct membership/ARIA context. |
| InputGroupInternal | disabled false | yes | yes | Correct default, but callers overload provider presence as membership. |
| LayoutDivider | null | yes | no | Concrete false is not no default owner. |
| LayoutSlots | four false flags | yes | yes | Retain separate semantic area ownership. |
| List | null | no | no | Nullable settings owner; empty settings still assert membership. |
| MetadataList | null | yes | no | Concrete unstacked state masks missing whole absence. |
| NavHeadingMenu | null | no | no | Size-only owner lacks absence and close callback. |
| RadioList | null | no | no | Unselected group is not absent group. |
| RadioListReason | undefined | no | yes | Existing optional reason; reset with membership. |
| SegmentedControl | null | no | no | Nullable owner; outside-error parity is a separate contract. |
| SelectorRowLayout | stacked | no | no | Presence marker only means inline; use an owner-local enum. |
| Size | null | yes | no | Public concrete-size signal; consumer fallback is not inheritance. |
| Stepper | null | no | no | Nullable read owner; preserve separate internal coordinator. |
| StepperInternal | null | no | no | Empty registration map still fabricates an owner. |
| TabList | null | no | no | Nullable state; preserve local standalone behavior pending parity decision. |
| Table | null | no | no | Appearance currently DOM/CSS-owned, not a context. |
| TextClamp | false | yes | yes | Retain exact boolean default. |
| ToggleButtonGroup | null | yes | yes | Retain optional group; separate press tracking remains missing. |
| TopNavSlot | start | no | no | DOM slot wrappers are not the reactive slot contract. |
| TopNavMegaMenuClose | null | no | no | Optional owner handler; no fabricated no-op panel. |
| PressGroup | null | no | no | Missing hooks-owned pointer-list contract. |
| PressGroupBand | false | no | no | Missing separate hooks-owned band contract. |

## Concrete distinctions the audit uncovered

1. **InputGroup presence is not disabled-state presence.** The boundary correctly
   supplies `InputGroupInternalState { is_disabled: false }`, but
   `src/selector/with_options.rs:69-71` infers grouped state from that context's
   presence. `src/checkbox_list/component.rs:106-108` similarly suppresses its
   container slot. A new layer therefore receives a membership-like signal even
   without an actual InputGroup. Restore the separately owned nullable membership
   and ARIA context; do not merge or delete the disabled-state owner.
2. **Semantic LayoutArea is intentionally shared.** Pinned
   `Layer/layerScopedContext.test.tsx:225-241` explicitly asserts preservation of
   LayoutArea and DropdownMenuRadioGroup across boundaries. Current Rust resets
   LayoutArea. Its side-only boolean representation also cannot claim full
   header/footer/content/start/end parity. This is not another missing reset.
3. **Absence matters even where current output matches.** Medium sizing,
   false divider and unstacked metadata values can match individual consumer
   fallbacks while still fabricating a provider. Chat Metadata's standalone
   `is_user` fallback demonstrates why an ordinary default owner is unsafe.
4. **Missing entries are not all provider-list omissions.** Ten need real owner
   representations and consumers; others need nullable payloads or an explicit
   stacked/inline state. Among missing counterparts, only Collapsible presentation
   and RadioList reason already represent their defaults without a new value model.

## Extra resets and intentionally shared protocols

- **AvatarStatusLabel:** upstream uses `createSharedContext`; Rust clears its
  Avatar-owned reporting channel. Review that owner-specific mismatch before
  removal, rather than clearing every context by convention.
- **LayoutArea:** shared upstream, with explicit preservation test; current clear
  needs correction and owner-level coverage.
- **ConnectedButtonGroup / ButtonEnvironment:** local compatibility adapters, not
  original factory declarations. Their absence upstream is not permission to
  remove them: isolation prevents legacy adapters resurrecting outer group state.

Preserve Chat composer/layout, Collapsible coordination, DropdownMenu radio-group,
routing, theme, i18n and unrelated service owners. Keep Stepper read/internal and
PressGroup pointer/band owners separate. No catch-all context or new service is
proposed.

## Approval needed before sizing implementation

The exact nullable representation changes two public tuple fields:

```text
SizeContext(Signal<ElementSize>)
    -> SizeContext(Signal<Option<ElementSize>>)
IconDefaultSizeContext(Signal<IconSize>)
    -> IconDefaultSizeContext(Signal<Option<IconSize>>)
```

`ButtonSizeContext` is a public alias and is affected too. Direct constructors
would wrap concrete values in `Some`; direct readers would handle `Option`.
Existing provider prop types and `use_size` / `use_icon_size` return types can
remain unchanged, including ordinary Medium fallback. The boundary would supply
`None`, allowing content-local providers to supply `Some(size)` normally.

**Not approved or implemented at this audit checkpoint.** The user subsequently
approved the nullable sizing fields alone; see the [local implementation and
migration note](nullable-layer-sizing-port.md). This historical matrix/JSON is not
rewritten as runtime success. A separate compatibility design was possible,
but adding a private null marker alone would not fix direct public readers. Chat
omission-aware density, Collapsible chevron omission, JS/Rust ownership transfers,
Table styling and full registry/renderer/fallback adaptations remain separate
future decisions, not bundled into sizing approval.

## Ordered follow-up and gates

1. Obtain sizing representation approval before changing public fields.
2. Repair existing owner-default representations and consumer distinctions in
   bounded scopes; add whole-value/outside/inner-provider and callback isolation
   tests, retaining existing assertions and local outside behavior where unresolved.
3. Wire the two already-nullable missing owners and correct reviewed shared-owner
   over-resets; retain compatibility adapter isolation.
4. Specify/wire genuinely missing owner/consumer contracts before nominal resets.
5. Separately address Popover content-only boundary consumption and spacing/cap/
   flip/slide geometry. Do not repeat Dialog resets, naming, entrance or shadow work.

The pinned registry is per React identity across Core copies and snapshots the
reset chain at mount. Late imports must not remount existing state/focus; a new
boundary sees later registrations. A fixed Rust provider list does not establish
that protocol. Cross-copy, lazy-import, identity, hydration and renderer/fallback
ownership remain open and require separate design/verification.

Source/hash/coverage validation, 27 planning regressions, canonical index/plan
checks, formatting, bundled CSS and whitespace checks passed. No Rust tests,
library builds, Clippy, WASM, browsers or CI were run in this documentation-only
phase. Source research and metadata checks are not runtime proof. Existing failure
receipts, fourteen review results, 253 holds, checklist and 209/261 integration
count remain unchanged. No queue dispatch, push or merge.
