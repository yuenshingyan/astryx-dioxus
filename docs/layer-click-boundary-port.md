# Layer framework-only press boundary prerequisite

This ports the private `Layer/layerClickBoundary.ts` contract from Meta Astryx
`476a3153417dbf75c565f7df05b0784e94ddd59e` into its original Layer owner and
applies it to existing HoverCard surfaces. It is not a full Layer/context renderer,
an all-overlay boundary migration, or closure of any keyboard-hint requirement.
No canonical requirements, inventory, queues, reports, archives or holds change.

This document records the initial HoverCard-only prerequisite. The separately
approved [Dialog follow-up](dialog-layer-boundary-port.md) adds modal/inline caller
callback proof. Initial verification records and their limitations remain
historical evidence, not retroactively expanded acceptance.

## Contract and ownership

`src/layer/layer_click_boundary.rs` constructs the source's 21 boundary event
attributes, plus the existing layer-root mark from its independent private
attribute owner. Spread its result after a root's own attributes. A callable
own handler runs first; a later non-callable own value replaces an earlier
handler, as a source property object does. Existing default cancellation is
retained, not cleared. Names use the actual HTML event mapping (`dblclick` for
React's `onDoubleClick`). No event outside the pinned press inventory is added.

Dioxus 0.7.10's event `stop_propagation()` changes the shared event metadata for
its virtual-tree dispatch. Its web event bridge transfers default cancellation
to the native event, but does not transfer this propagation flag to native
`stopPropagation()`. The adapter therefore uses metadata only, without calling
native propagation or default-prevention methods. Existing HTML callbacks receive
the original platform payload in their original callback scope and do their own
typed conversion; forwarding a different payload would be incorrect. This
composition follows the locked bridge's implementation and raw-payload unit
proof. The compiled HoverCard consumer currently supplies no own-root handlers;
ordinary typed own-root HTML callbacks and their original-scope/native-cancellation
path are not claimed as compiled interoperability proof. A future consumer of
that private composition path must supply its own compiled evidence.

At the initial publication, only HoverCard consumed the new helper. It replaces the previous mark-only
attributes during render, preserving the mark before nested surfaces select a
host. HoverCard's surface, public props, caller-owned operations, inert template,
corrective hosting, visibility, timers, refs and disposal stay with HoverCard.
No dependency, framework patch, new registry, public API or root fallback policy
is introduced. Dialog, Popover, ToastViewport and other families are not silently
migrated into this boundary.

## Evidence and distinctions

- Three colocated private-logic tests exercise all 21 own-handler-before-stop
  cases, no-own handlers, exact root-mark/event count, final non-callable own
  replacement, no default prevention and preservation of caller cancellation.
- `examples/layer_click_boundary.rs` runs actual compiled Dioxus HoverCards in
  inline, corrective, nested and SelectableCard positions.
- The browser checks the fixture's pin/path/SHA-256, hashes a byte-identical
  pinned upstream file, and derives the exact source-event order and native
  aliases from those bytes. An inventory count alone is not sufficient.
- A pinned-source event inventory drives 84 explicitly **synthetic** press
  cases (21 in each position). Child callbacks run, framework ancestor counters
  stay zero, and native parent capture/bubble, document and window listeners
  each receive the event exactly once without default cancellation.
- Separate trusted CDP presses prove native pointerdown/mousedown/pointerup/
  mouseup/click delivery remains live while framework ancestors do not run.
  Native link navigation still works. Outside controls still reach framework
  ancestors; keyboard and wheel events are not swallowed by the press boundary.
- Nested presses do not call the outer surface's content handler. SelectableCard
  keeps its existing capture compatibility callback exactly once without toggling.
- The compiled pre-fix counterexample delivered all 21 inline press events to
  the framework ancestor. That failed evidence and the unchanged strict
  regression are retained separately from later successful checks.
- Focused verification explicitly runs the three colocated library tests before
  integration binaries whenever this boundary's browser suite is selected;
  `cargo test --test ...` alone would omit them. Other focused commands and
  closure-evidence formats are unchanged.

Native capture observations do not claim a new Dioxus framework capture API or
complete React event equivalence. Synthetic pointer-capture/touch events are not
physical drags, device gestures or real pointer-capture acquisition. Unit tests
cover the private helper's own-root wrapping; HoverCard does not gain a new
public root-event callback API. These checks do not prove independent React
paint, hydration, speech, all overlay interoperability or cross-renderer logical
events. Existing assertion sets and 75-second browser budgets remain unchanged.

Executed checks and source fingerprints are recorded in
[`Layer-click-boundary-verification.json`](prerequisite-implementation/Layer-click-boundary-verification.json)
before publication. Full context-layer hosting/inheritance, other original Layer
dependencies, the public dismissal API and all eight `useKeyboardHint` details
remain open. This prerequisite receives no canonical detail or inventory credit.
