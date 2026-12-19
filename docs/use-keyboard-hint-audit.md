# useKeyboardHint: prerequisite audit

Follow-up: the shared Layer/FocusTrap/Dialog scope and subsequent explicit
ordering correction were approved. The [bounded prerequisite](shared-layer-dismissal-port.md)
implements those pieces; it does not supply the context-layer renderer, anchored
hint or hook. The [failed draft history](shared-layer-dismissal-draft.md) remains.
The original read-only audit below retains its source checkpoint and is not runtime acceptance.

**Source-backed read-only audit, not an implementation or closure receipt.**
All eight detail IDs and the full parent remain open. Inventory stays **219/261**,
with **2,235 open details**. No queue task was dispatched or selected, and no
historical report/result, archive, assignment, or hold was changed.

## Source and recovery

The audit obtained eighteen raw files from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Each file's computed Git blob ID matches
that revision's Git tree; separate SHA-256 hashes and paths are in the
[machine-readable audit](prerequisite-implementation/useKeyboardHint-audit.json).
The hook, tests, docs, shared renderer, dismissal/stack/depth utilities, three
consumers, Dialog/FocusTrap and five-star usage template were examined. The large
context-layer controller was inspected for API/hosting dependencies, not verified
as an executed implementation.

Historical blocked audits `7cfca8943e59734547e262c142965dffaae36cd2` and
`92e444f77e54a6a30f8e3f02ae1ea168516a8558` are recovery references, not runtime
proof. Their reports and original failed/exit-143 records are not rewritten or
promoted to successful outcomes. This document is a coordinator audit, not a new
worker report or applied queue result.

## Exact source contract

| IDs | Required behavior; none is verified in the port |
| --- | --- |
| 01 | Horizontal by default: left/right Kbd keys; vertical: up/down; both: left/right/up/down. |
| 02 | Enabled by default. Disabled entry does not spend the instance; disabled/read-only consumers suppress it. Do not invent a hide-on-disable transition that the source does not specify. |
| 03 | No timeout by default. Optional `dismissAfterMs` creates a timer on show, cleared on dismissal, hide and unmount. Retain the WCAG 1.4.13 caution. |
| 04 | Show only on contained, outside, focus-visible entry. Pointer entry and focus in React-portaled descendants outside the actual container do not show or spend it. Any arrow, blur-out or shared-stack Escape dismisses permanently for that instance. |
| 05 | Internal focus changes reanchor without dismissal. Escape belongs to the shared stack, not the returned hint key handler, and must leave focus unchanged and the parent open. |
| 06 | Render the hint unconditionally as the last child, through the shared context layer: manual top-layer popover, fixed CSS anchoring, no layout/AX impact, passive pointer behavior and hidden Kbd/label content. |
| 07 | Compose focus/blur handlers. Call the hint's arrow handler before navigation; that handler never prevents default or stops propagation. The shared Escape stack does prevent default when it claims a press. These are different channels. |
| 08 | Custom roving composites only. Upstream Toolbar, TabList and SegmentedControl integrate it automatically; existing roving focus alone does not establish that integration. |

The actual template is a five-star radio group: no wrapping/Home-End navigation,
RTL-aware horizontal arrows, checked-or-first star as the single Tab stop, and
rating changes after handled navigation. Its source uses outline/solid star icons.
A static arrow-label component or isolated orientation enum would not implement
this recipe or justify checking a detail.

## Ownership and missing prerequisites

Preserve the original owners:

- `Layer/useLayer`: context controller, trigger ref, show/hide/isOpen, render and
  safe hosting, context propagation, CSS anchor lifecycle and cleanup.
- `Layer/useLayerDismissal`, `Layer/layerStack`, `Layer/LayerDepthContext`: shared
  dismissal and logical nesting. Depth is distinct from scoped content contexts.
- `utils/sharedRealm` and shared-context utilities: original versioned cross-copy
  state/context protocols; not a new registry hidden inside the hint.
- `hooks/anchoredHint`: internal shared renderer, also used by reorderable List;
  preserve that independent owner rather than placing it under the first consumer.
- `hooks/useKeyboardHint`: one-shot visibility, options, handlers and timer.
- Toolbar, TabList and SegmentedControl: their own integrations; no catch-all
  consumer module. Existing Kbd/theme/i18n owners remain independent.

Published `src/layer/use_layer.rs` still contains only `LayerPlacement`, not the
context controller. The published Layer module does not provide the shared
dismissal/depth APIs, and there is no anchored-hint renderer or keyboard-hint hook.
The three published composites do not integrate that hook. Existing providers,
truncation tooltips, focus navigation, Kbd output and private Layer adaptations
are not substitutes or completed prerequisites.

## Why adding a hint listener is not sufficient

The pinned stack owns one bubble-phase Escape listener per document. It chooses
one present layer by logical depth, then DOM containment, then stable active-cycle
registration order. It honors prevented events, claims composing Escape without
dismissal, and separates documents while tracking composition for close requests.
Its protocol is shared between package copies; cleanup removes listeners with the
last registration. Controlled layers remain registered; inline dialogs opt out;
required dialogs block only when they are the top layer.

Two current published paths make a hint-only adapter unsafe to accept:

1. `src/hooks/use_focus_trap/dom.js` registers its own document key handler and
   calls its Escape callback when the active trap contains focus. It does not
   consult a shared hint/layer ranking. A separately registered hint listener
   cannot prove priority independent of registration order.
2. `src/dialog/dialog.js` prevents required-dialog Escape at the dialog element.
   Upstream instead registers a `block` layer, allowing a nested hint above it to
   consume the first Escape. Merely adding a bubble-phase hint stack does not
   bypass an already-prevented event.

These are static control-flow findings, **not reproduced browser failures**.
The shared source routing must be integrated and tested; do not remove native
required-dialog protection or change callback semantics without replacing it
with verified arbitration. Porting a second hook-local stack, delegating Escape
to browser defaults, or suppressing existing handlers in a fixture is not a fix.

## Proposed next scope — approval requested

Expand the next implementation phase beyond the hook to the original shared
Layer dismissal/depth owners and the existing FocusTrap/Dialog Escape routing.
Then implement the source-owned context-layer/anchored-hint prerequisites before
the hook and its three consumer integrations. This scope changes shared event
arbitration and requires an explicit review before modifying current consumers.
No public signature break, dependency, new ownership boundary, global fallback
policy, or private-history publication is authorized by this proposal.

Required gates include nested hint/dialog/required-dialog priority; prevented and
composing events; controlled refusal; same-commit nesting; cross-document and
cross-copy registration; re-registration/open-cycle ordering; and cleanup. Then
verify all hook options, one-shot transitions, internal reanchoring, ignored
portal focus, timer cleanup, last-child rendering, Kbd/localized label, unchanged
layout/AX and all three real consumers. Use actual managed browser input alongside
SSR where meaningful. Preserve exact comparisons and the 75-second process budget.
A source-derived replay is not independently executed React paint, and neither
proves physical devices, speech or hydration.

## Verification boundary

The published-tree fingerprint and pinned Git blob/SHA-256 checks were executed.
Planning/index/installed-parser checks validate that this audit leaves ownership
and holds unchanged. No new hook, Layer, browser, pixel, React, physical-device,
speech or hydration implementation test was run for this read-only audit.
Existing Kbd tests are prerequisites only; they do not verify this absent hook.
