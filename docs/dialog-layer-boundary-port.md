# Dialog caller press boundary

This is the separately approved follow-up to the
[initial HoverCard boundary](layer-click-boundary-port.md). It enables caller
`onclick` callbacks through Dialog's existing `attributes: Vec<Attribute>` API
in both modal and inline modes, and applies the original Layer-owned 21-event
boundary to modal Dialogs. It adds no public prop or dependency. In particular,
a named `Dialog { onclick: ... }` builder prop is not introduced: use ordinary
typed HTML event constructors in `attributes`, as the example does.

## Source and approved behavior change

The pinned source is Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Dialog/Dialog.tsx` and `Layer/layerClickBoundary.ts`/its tests. Source Dialog
forwards the caller's click in its inline branch. Its modal branch composes own
press handlers with the Layer boundary, which runs the handler before stopping
framework propagation, without native propagation stopping.

Previously this port discarded caller `onclick` attributes in both branches
and only stopped modal clicks. The user approved changing that public behavior.
`src/dialog/component.rs` now:

- Retains callable click attributes in both modes. Malformed non-callback click
  values remain inert rather than becoming native inline-script attributes.
- Returns inline preview attributes without an automatic Layer press boundary
  or layer-root mark; caller handlers and framework ancestors still run.
- Composes modal callbacks through the existing `layer_click_boundary` helper,
  with the private attribute owner's root mark. Child handlers run, then the
  root caller once, then framework propagation stops for the 21 source events.
- Removes duplicate boundary-event attributes before adding the composed set.
  Dioxus can combine listeners rather than treating a spread as an overwrite;
  forwarding the original listener and its wrapper would double-call it.
- Keeps other Dialog-owned attribute guards, naming, native modal behavior,
  purposes, shared dismissal/depth, caller-controlled refusal, focus and cleanup.

The native backdrop controller in `dialog.js` is unchanged. Its target-phase
backdrop decision happens before the delegated caller handler. A caller's later
default cancellation does not erase that already-made decision. Rust receives
close notifications asynchronously; these tests do not claim synchronous React
notification/callback ordering across that bridge or full backdrop equivalence.

## Executed evidence

`examples/dialog_layer_boundary.rs` uses ordinary typed Mouse/Pointer/Touch HTML
constructors, not raw platform-payload callbacks. The compiled managed suite
checks all 21 events in each of modal and inline modes (42 **synthetic** cases):

- Exact-once child/root order, actual typed mouse coordinates, the caller's
  original Dioxus scope, and modal-only framework stopping.
- Exact-once native parent capture/bubble, document and window deliveries,
  without new default prevention.
- Callback replacement while mounted; separate trusted pointer/mouse presses;
  native link defaults and caller cancellation reaching document/window.
- Inline framework ancestors see cancellation but still receive the event.
- Nested modal handlers run at the inner boundary, not the outer root/ancestor.
- Existing Info/Form/Required backdrop rules and controlled refusal; a permitted
  native backdrop request remains effective when the caller cancels default.
  The suite observes all messages at the locked Dioxus web evaluator's actual
  JS-to-Rust `send` boundary, passing each through unchanged. Negative decisions
  emit no message; positive decisions additionally await the Rust counter. No
  fixed elapsed-time absence assertion or invented acknowledgement is used.
  The test restores original method descriptors; this instrumentation is not a
  public evaluator API or cross-version interoperability claim.
- Modal-to-inline cleanup begins with a confirmed active `:modal`, then checks
  that the old node is disconnected and no longer open; an outside positive
  control still reaches the inline ancestor.
- Malformed click text is not emitted/executed in the inline DOM.

Three SSR tests keep callbacks inert, mark only modal roots and preserve owned
attribute guards. They are not hydration or browser-event proof. Programmatic
fixture controls configure modes, cancellation and refusal; trusted CDP input
separately activates the tested content. Synthetic touch/capture cases do not
prove physical devices or real pointer-capture acquisition.

The original compiled component fails the unchanged 21-root-callback regression;
that failure and all draft build/fixture failures are retained. Diagnostic log
growth originally shifted inline content during a press; it is now hidden from
layout and the test additionally checks that the trusted target stays under the
pointer. Reset setup moves the pointer to a neutral position and drains two
animation frames before clearing, rather than dropping late hover events or
weakening callback assertions. No original assertion or 75-second process budget
is relaxed, and no automatic retry is used.

The [verification record](prerequisite-implementation/Dialog-layer-boundary-verification.json)
records source fingerprints and full executed checks before publication. The
initial boundary record's compiled-own-handler limitation is now addressed for
these Dialog paths only, not silently upgraded for every future consumer.

## Remaining limits

No independent React paint, hydration, speech, physical gesture, cross-renderer
logical-event or framework-capture equivalence proof. Closed inline previews keep
the existing hidden-node behavior; upstream's unmounted closed inline branch is
not implemented here. Other overlay families and full context-layer
hosting/inheritance remain open. All eight `useKeyboardHint` details, inventory,
canonical requirements, queues, immutable reports/archives and dispatch holds
remain unchanged; this prerequisite receives no detail or parent credit.
