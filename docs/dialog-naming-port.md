# Dialog automatic title naming: approved API change

This adds the native naming core. It does not complete Dialog, useImperativeDialog,
Layer, hydration, upstream appearance or speech verification. Inventory stays
**209/261 integrated**. Original reviews, receipts, failures and parent holds remain.

## API migration

The user explicitly approved changing `Dialog.label` / `DialogProps.label` from
`String` to `Option<String>` so omission is distinct from an explicit label.

- `None` with no `labelled_by` enables naming from a rendered own DialogHeader.
- `Some(value)`, including `Some("Dialog")` or an empty string, is explicit.
  Empty values are not silently converted to automatic naming.
- `labelled_by: Some(...)` remains caller-owned and takes precedence over the
  default title. An invalid/empty reference retains normal native ARIA behavior;
  it does not enable automatic naming.
- Existing `label: "Workspace"` RSX syntax remains valid. Direct `DialogProps`
  construction/assignment must use `Some(...)` for an explicit string.
- There is no longer an implicit generic `"Dialog"` accessible name. Supply a
  nonempty DialogHeader title or an explicit valid name for production content.
- Imperative options already used `Option<String>`; the hook now forwards omission
  instead of converting it into an explicit empty label. Stored-option patch
  semantics do not change: `None` still means retain, not clear.

## Owners and behavior

Pinned sources are `Dialog/Dialog.tsx`, `DialogHeader.tsx` and `DialogContext.ts`
at `476a3153417dbf75c565f7df05b0784e94ddd59e`; hashes are in the
[receipt](prerequisite-implementation/dialog-naming.json).

`src/dialog/dialog_context.rs` owns private title metadata and a reactive inline
memo. It does **not** replace or merge `DialogFocusOwner`, Layer contexts, modal
hosts or announcement owners. DialogHeader preserves explicit `title_id`; otherwise
it generates an ID under its Dialog namespace. Standalone Header behavior remains.
An inline parent suppresses title autofocus even when the Header's own inline prop
is omitted.

Dialog's existing owned observer names only actual own h2 title elements. It
tracks insertion/removal and ID changes, ignores nested/inline foreign contexts,
chooses the first own title with an ID and emits no dangling default reference.
Explicit labels clear a stale automatically added reference; explicit references
are never replaced. Name changes do not reopen the dialog or refocus an input.
The name is synchronized before native modal focus/AX entry.

Both Dialog and title ownership are mount-stable in the compiled process. A new
regression exposed repeated scope numbers across simultaneous VirtualDoms; a
process-local atomic namespace prevents those owner/title collisions. This is
**not** an SSR/client hydration or cross-bundle identifier protocol. Server output
leaves automatic root naming unclaimed until its actual title is attached.
Inline previews retain nonmodal behavior and do not acquire automatic modal naming.

## Verification and retained failures

- 61 focused tests across 13 Rust targets, all 77 library units and 22 rustdoc tests.
- No-default library, strict focused Clippy, showcase WASM, format/CSS/queue checks.
- 19 browser suites, including targeted native DOM/AX names, explicit/blank label
  and reference precedence, live titles and IDs, nested title isolation, owner
  unmount/remount, modal/inline transitions and retained shared-consumer checks.

The receipt retains the initial SSR failures, scope-ID collision, test-authoring
errors and baseline Lightbox failure. Untouched main failed the same Lightbox swipe:
a diagnostic observed the gesture starting during a running 550ms entrance fade.
The shared test now waits for actual entrance settlement before testing post-entry
gestures. No motion duration, gesture assertion, comparator or 75-second budget
changed, and no failed gesture is retried.

Baseline verification also exposed shared-target artifact reuse: the served library
lacked the candidate naming metadata and generated IDs. That run was rejected.
Current-library freshness was forced without changing source bytes; the **entire
19-suite final browser run** then passed against the current implementation.

Full local Rust tests and all-target Clippy were not run; exact-head full CI is a
separate publication gate. Native names/AX nodes are not actual spoken output.

## Remaining gates

SSR/client hydration and cross-bundle identity, independent pinned-renderer
appearance, physical input, other engines, speech and parent review remain open.
So do original MyContent/bash examples, the full provider audit, closed-inline
compatibility and complete Layer renderer/hosting/dismissal/focus/inert behavior.
The historical ProgressBar budget failure was not rerun or marked passed here.
No queue task or migration checklist box was released or closed.
