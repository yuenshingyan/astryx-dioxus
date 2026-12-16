# Layer divider/metadata defaults: local recovery

Base: `f59dd888` (approved nullable sizing already retained).
This slice fixes private default representation only. Public Layout,
LayoutHeader/Footer and MetadataList/Item props are unchanged. No extra API,
owner, registry, renderer, host, dependency, CSS or announcement service is added.

## Ownership and semantics

- Layout owns `LayoutDividerContext(Signal<Option<bool>>)`. `None` means no
  inherited divider default; `Some(false)` is an explicit disabled default.
  An omitted Layout forwards its captured ancestor's optional value. Explicit
  false/true takes precedence, including after switching back to omission.
  Header/Footer flatten optional inheritance and retain their existing false
  fallback and explicit-prop precedence.
- MetadataList retains its existing **resolved presentation model**, now
  `is_stacked: Signal<Option<bool>>`. A real list publishes `Some(is_stacked)`;
  `None` means no presentation owner. Items retain their inline fallback.
  This is not the full upstream label-config/orientation payload and does not
  complete MetadataList's other contracts.
- LayerContentBoundary supplies `None` for these two separate owners, without
  changing provider order or clearing unrelated contexts. Inner owners remain
  active, and another boundary beneath them clears their defaults again.

Pinned `Layout/LayoutDividerContext.ts` and
`MetadataList/MetadataListContext.tsx` declare null defaults at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Pinned Layout forwards inheritance by
omitting its divider provider when the prop is unset; Rust retains its existing
stable provider structure and forwards the optional value. This is value/default
evidence, not proof of registry/copy/hydration protocol equivalence.

## Reproduction and tests

A baseline-compatible raw-context probe was added through test-only module wiring
before production changes. It failed with both boundary values `false` instead
of `None` (exit 101); the exact output is retained in the
[receipt](prerequisite-implementation/layer-divider-metadata-defaults.json).

Five private-context SSR regressions live under `tests/internal/`, following the
existing test-only module inclusion pattern rather than exposing diagnostics.
They cover missing versus None versus Some(false), actual producer values,
reactive ancestor/sibling/inner isolation, reset beneath both inner owners,
explicit-to-omitted subscription reactivation, real consumer subscriptions and
explicit header/footer precedence. Existing assertions remain intact; two old
private test constructors now wrap true in Some.

The public showcase has real header/footer and term/value descendants, including
nested reset beneath inner providers. Its SSR/browser checks preserve standalone
fallbacks, explicit/omitted inheritance, direct dt/dd versus stacked item shape,
and retained input value/focus and boundary/header identity. Parent controls use
programmatic activation so focus retention is not confused with a real button's
native focus transfer. It is a context fixture, not a Layer renderer or popup.

An initial new SSR assertion incorrectly sliced an opening tag starting at its
ID, missing `data-divider` emitted before the ID. The test parser was corrected
to inspect the entire opening tag; no expected value or production behavior was
changed. The subsequent planned browser run had not been reached. An early
file-stem unit filter also selected zero cases; it is not counted as evidence.
The corrected module-path filter and final full library run executed the tests.

## Verification

Passed locally: **66 focused Rust tests across 13 targets, 82 library tests
(including five new private SSR cases), 22 doctests, 17 browser suites, strict
focused Clippy, no-default library, showcase WASM, format/CSS, canonical plan/index
checks and 27 planning regressions**. Read-only static review found no concrete
implementation defect. Its two test gaps—nested reset under actual inner owners
and live explicit-to-omitted forwarding—were addressed before final verification.
Static inspection, SSR, desktop CDP and actual device/speech evidence are distinct.

Full local Rust suite/all-target Clippy and remote CI were not run. Historical
ButtonGroup neighbour half-gap and ProgressBar budget failures were not rerun,
fixed or marked passed in this slice. They remain separate unresolved evidence.

## Still open

Later [disclosure/radio scope recovery](layer-membership-contexts-port.md) adds
three scoped counterparts, including the nullable radio membership prerequisite.
The list below records this divider/metadata checkpoint; the newer receipt does
not release broader registry/default or parent gates.

The historical audit's four concrete-default representation mismatches now have
local nullable counterparts across the sizing and this recovery. That does not
complete their full context payloads or close a parent requirement. The 23 missing
counterparts, two already-representable registration candidates, missing owner/
consumer contracts, InputGroup membership conflation, shared-owner over-resets,
other API/ownership choices, Popover boundary/geometry, dynamic cross-copy/late
registration, identity/hydration and full renderer/fallback remain open.

Keep the historical audit/reviews/results unchanged; no canonical checklist or
inventory advances. Independent upstream paint, physical/cross-engine, actual
speech and parent gates remain. Work stays local: no push, merge, queue dispatch
or hold release.
