# Shared owners across layer boundaries

Local partial recovery from `bbb94961`. This removes two incorrect boundary
providers; it does not expand public APIs, owner representations, registry or
renderer responsibilities.

## Scoped presentation is not semantic ownership

- **LayoutAreaContext is shared.** Preserve the nearest Layout's existing side
  identity through a layer boundary. Local Layout still establishes its own area
  and side slots. The local `Option<bool>` representation covers side placement
  only; it is not upstream's full header/footer/content/start/end/null domain.
- **AvatarStatusLabelContext is shared.** A wrapped/layer status reporter retains
  its nearest Avatar's label channel. An inner Avatar establishes its own channel;
  it does not report status to the outer Avatar. Existing explicit status and
  caller-provided accessible names retain precedence.
- **AvatarSizeContext and LayoutSlotsContext remain scoped.** A 96px Avatar's
  layer status still uses the 36px default tier, while its label reaches the owner.
  A preserved side panel identity does not inherit the outer header/slot flags.
- The two local compatibility resets (ConnectedButtonGroup and ButtonEnvironment)
  remain: deleting every non-factory context would resurrect legacy group state.

Pinned `Avatar/AvatarStatusLabelContext.ts` and `Layout/LayoutAreaContext.ts` use
`createSharedContext`, not the layer-scoped factory. The pinned layer test at
`Layer/layerScopedContext.test.tsx:225-241` explicitly preserves semantic Layout
area and the distinct shared DropdownMenu radio protocol. Pin:
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Only the two boundary registrations/imports and an unused crate-private Avatar
re-export are removed; the Layout area comment is corrected. Owner structures,
reporting effects/cleanup, public props, payloads, callbacks, CSS, dependencies,
scoped reset values and relative provider order are unchanged. There are now
16 scoped counterparts and two compatibility entries in the static boundary;
20 scoped counterparts remain missing. This is not full registry equivalence.

## Reproduction and verification

Two new public regressions failed on the base implementation: boundary panels
lost start/end classes, and a boundary status dot remained named Online while
its Avatar root stayed only Owner. Baseline output is retained in the
[receipt](prerequisite-implementation/layer-shared-owner-contexts.json).

Five SSR cases verify shared side placement, scoped surface slots/Avatar size,
nearest local Layout masking, wrapper/deep Avatar ownership, caller and explicit
status overrides, label changes/clear/whitespace/removal/remount and actual
showcase content. A direct nonempty label → unmounted boundary case verifies
withdrawal from the surviving Avatar, not only removal after clearing its label.

The new showcase SSR case initially used four fixed local scheduler passes and
observed the fourth/nested reporter still pending. It now pumps bounded local
Dioxus work until that owner has composed its expected name, then checks all
unchanged expected names. This is scheduler readiness, not production latency;
no existing performance threshold or browser process budget was relaxed. The
planned initial browser command was not reached after the failed Rust check.

The browser fixture verifies LTR/RTL divider edges from retained side identity,
local-area replacement, still-scoped slot/size defaults, dynamic DOM and targeted
Chrome AX names, nonempty reporter withdrawal/remount, nearest Avatar ownership,
overrides, retained input/focus and stable owner DOM. Controls use programmatic
parent-state updates so retention is not confused with native button focus
transfer; text entry uses CDP. AX names are not spoken delivery, and the nested
Avatar's DOM name is not asserted as an exposed AX node under an aria-hidden slot.

Passed locally: **72 focused Rust tests across 14 targets, 84 library tests,
22 doctests, 20 browser suites, strict focused Clippy, no-default library,
showcase WASM, formatting/CSS, plan/index validation and 27 planning regressions**.
Read-only static review found no concrete production defect; its nonempty-unmount
coverage gap was addressed before final test/Clippy and focused browser checks.
This is not an exhaustive listener/memory-leak audit or independently executed
upstream paint. Full local Rust suite/all-target Clippy and remote CI were not run.
Historical ButtonGroup/ProgressBar failures were not rerun or marked passed.

## Remaining

The historical audit/checkpoint receipts stay immutable. Its two identified
shared-owner over-resets are repaired only for the local representations tested
here. Preserve missing owner/default/consumer work, InputGroup membership,
separate API/ownership decisions, full Layout area domain, Avatar reporting model
parity, Popover boundary/geometry, cross-copy/late-import registry, identity and
hydration, renderer/fallback, independent upstream appearance, devices/cross-engine,
actual speech and parent gates. No canonical requirement or inventory advance;
fourteen research results and 253 held tasks remain. No push, merge or queue run.
