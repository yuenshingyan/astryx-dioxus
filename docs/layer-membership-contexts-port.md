# Layer disclosure presentation and radio membership

Local partial recovery from `751f0ff2`. No push, merge, queue dispatch, hold
release or parent/checklist closure. Earlier sizing and divider/metadata work is
retained, not repeated.

## Three scoped counterparts, separate owners

- LayerContentBoundary resets **CollapsibleGroupPresentationContext** to None.
  Dividers/density no longer cross the boundary. The separate, upstream-shared
  **CollapsibleGroupContext** is deliberately preserved: named disclosures still
  coordinate selection and callbacks with their group across a layer.
- **RadioListContext** now has a private nullable settings payload. A real group
  publishes Some(settings); an unselected group's settings are not absence.
  RadioListItem flattens optional membership before using settings.
- The boundary clears **RadioListContext and RadioListReasonContext together**.
  Clearing only a disabled reason would leave outer selection, name, actions and
  availability attached. Content-local groups install both owners normally.

**Caller behavior correction:** RadioListItem inside a layer requires a
content-local RadioList. It no longer silently joins an outer group's name,
selection or disabled-reason protocol. Without that owner it reaches the existing
recoverable missing-ancestor error; use an application ErrorBoundary as usual.
Public props and the error message are unchanged. This is not standalone-radio
support and does not add a new error policy or an empty/no-op owner.

Types remain in their original Collapsible and RadioList files. Only necessary
crate-level visibility/re-exports enable Layer to register resets. Shared
coordination is not moved or merged. No dependency, CSS, renderer/registry/host,
announcement service, new async resource or JS controller change is introduced.

## Source and limits

Pinned `Collapsible/CollapsibleGroupContext.tsx` separates scoped presentation from
shared coordination. `RadioList/RadioList.tsx` declares null membership;
`RadioList/RadioListReasonContext.ts` declares undefined reason and explicitly
states a layer's content is not a radio of its ancestor. Source pin:
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Current presentation still lacks the separately held omission-aware chevron
contract; RadioList's entire upstream payload/state matrix is not claimed.
The boundary remains a static Rust list, not the original dynamic cross-copy
registry. Its 16 scoped counterparts plus four additional local reset entries
are not a completed 36-context port; 20 scoped counterparts remain missing.

## Evidence

Two baseline-compatible SSR regressions failed before production changes:
a layer disclosure inherited compact/divided chrome, and a detached radio
rendered with the outer native name and disabled reason. The original output is
retained in the [receipt](prerequisite-implementation/layer-membership-contexts.json).
Both assertions now pass without weakening their expected behavior.

The first post-fix radio-error test initially inspected SSR before ErrorBoundary
settled. It observed the empty group but not the fallback. It now performs the
standard single immediate render used by existing validation tests; the missing
owner and no-radio assertions are unchanged. Later cases in that failed command
were not counted as executed. No retry, tolerance or budget policy changed.

Four public SSR cases and two private-context cases cover absent versus reset
versus real ownership, nested/inner/sibling isolation, independently changing
reasons, exact distinct tooltip IDs, single/multiple disclosure selection and
real content-local group attributes. Static review found no concrete in-scope
implementation defect; its meaningful coverage gaps were addressed before the
final verification batch.

The browser fixture exercises native disclosure clicks and radio keyboard
selection, exclusive/multiple coordination, suppressed standalone callbacks,
independent owner callbacks/names/reasons, settings-update draft/focus/DOM
retention, and teardown/remount with fresh DOM and single callback delivery.
This is not an exhaustive listener/memory-leak audit. The fixture deliberately
keeps its context tree in place: **no portal or full AX rehosting is claimed**.
Native HTML enabledness and callback isolation do not establish inherited ARIA
semantics, physical-device behavior or spoken delivery.

Passed locally: **55 focused Rust cases across 13 targets, 84 library tests,
22 doctests, 19 browser suites, strict focused Clippy, no-default library,
showcase WASM, formatting/CSS, plan/index checks and 27 planning regressions**.
Full local Rust suite/all-target Clippy and remote CI were not run. Historical
ButtonGroup half-gap and ProgressBar budget failures were neither rerun nor
marked passed here.

## Remaining

Subsequent [shared-owner recovery](layer-shared-owner-contexts-port.md) removes
the two identified Layout/Avatar over-resets for their existing representations.
The list below records this membership checkpoint, not a claim those later
repairs or the full shared-owner protocol were already verified here.

Preserve the historical audit/reviews and fourteen recorded research results;
253 queue tasks remain held and inventory remains 209/261 integrated. Other
missing owners/defaults, InputGroup membership, shared-context over-resets,
public API/ownership decisions, Popover content boundary/geometry, full renderer/
fallback, dynamic registry/late imports, identity/hydration, independent upstream
paint, cross-engine/hardware, actual speech and parent gates remain open.
