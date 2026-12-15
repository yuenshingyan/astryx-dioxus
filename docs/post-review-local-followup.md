# Local follow-up after the ten prerequisite reviews

Starting commit: `fe6c7e47876153f7cdd528c95f9ddb7ff38a92a6`.
The user requested the next step **locally, without push or merge**.

## Review outcome and selected next step

All ten selected reviews applied; the live plan now has **14 recorded research
results, zero eligible tasks and 253 held tasks**. The new reports assess 140
canonical IDs: 3 existing, 50 verification-needed, 82 missing and 5 blocked.
Those are source assessments, not 140 implementation steps or completed checks.
Five report statuses are `reviewed`, five are `blocked`; neither means a port is
complete. Every report, result commit and parent hold is preserved.

The Dialog review explicitly permits additive original hook recipes without
waiting for a complete public Layer renderer. This compatible small slice needs
no public API, dependency, ownership, stylesheet or closed-inline policy change.
The coordinator therefore recovered `useImperativeDialog:11`'s missing two
patterns directly, rather than dispatching a held implementation queue.

## Recovered local slice

- `examples/showcase/use_imperative_dialog.rs` adds separate MyContent/Open and
  bash CodeBlock/Show output recipes under `imperative-dialog-source-examples`.
  Each owns its hook and renders its returned element. Workspace copy is caller
  example content; no independently executed upstream appearance is claimed.
- The existing functional, reset, naming, transition and actual owner-lifetime
  fixtures remain mounted and unchanged in behavior. No library/controller code
  or shared registration is replaced.
- `tests/use_imperative_dialog.browser.mjs` restores the original separate suite
  from saved `17fbb1a6`, with a distinct section selector and foreground readiness.
  It retains name/title-ID mutation, AX/focus return, inert background, typography
  and structural resets, exact bash output, subpixel narrow LTR/RTL geometry,
  reduced motion and mixed-input behavior.
- Two SSR tests render the actual showcase module: two initially closed source
  hooks and coexistence with every existing fixture. The seven old hook tests
  remain intact.

The original suite first failed because its Open fixture was absent. After
fixture recovery, its direct-dispatch mouse proxy returned true where it expected
false. Directly dispatching on Done bypasses the new Layer shield's native hit
point; canceling all free mouse events would be the wrong production repair.

The recovered suite now checks the actual shield hit and native mouse delivery,
release and compatibility-click suppression. It verifies free mouse delivery
following movement, keyboard close during a still-running entrance, immediate
last-mouse activation after a key, held drag/release across animation completion,
the next free touch and zero-detail programmatic activation. Explicit synthetic
touch checks remain identified as such. This is a **mixed native/synthetic DOM
probe**, not hardware or actual assistive-technology evidence. Geometry bounds,
200ms fade tuple and 75-second process budget are unchanged; no failed gesture is
retried. Both initial failures and source hashes are retained in the receipt.

## Post-run planning test repair

Running planning regressions after the completed review run exposed two stale
fixture assumptions: exactly four results/ten eligible, and an available
unrecorded eligible task for the missing-report negative case. These failures
occur on the completed plan independently of the recipe changes.

`scripts/test_check_prerequisite_queue_plan.py` now asserts that selected reviews
move from eligible to recorded, uses an in-memory missing-report simulation and
covers unstarted, partial and complete run counts. No real result is cleared.
There are now **27 passing planning regressions**. The held imperative draft
points at this local proof and explicitly prohibits repeating the recovered slice;
its result is not fabricated and its hold is not released.

## Local verification

- 63 focused Rust tests across 13 targets, 77 library units and 22 rustdoc tests.
- Strict focused Clippy (lib, showcase and those test targets), no-default library,
  showcase WASM, formatting and generated CSS checks.
- All 20 selected browser suites passed together, including both imperative
  suites, naming/entrance/reset, fourteen native input-hold cases and retained
  shared consumers. Press feedback retains its 30 source-derived PNG comparisons.
- Index/planning validation and 27 planning regressions passed. The separate
  source-slice static reviewer found no concrete defect; this is not runtime proof.

Full local Rust tests and all-target Clippy were not run. Remote CI/publication
were not attempted because the work must stay local. The original ProgressBar
budget failure was not rerun or marked passed.

## What remains

This does not complete useImperativeDialog, Dialog or Layer. Inventory stays
209/261 integrated, 52 outside integration. No checklist box is changed.

- Complete original-context/provider/reset and public Layer renderer/hosting,
  modalOutlet, dismissal/focus/inert and gesture lifecycle remain separate owner
  scopes. Existing entrance/reset/naming cores must not be repeated.
- Closed-inline compatibility, owner-specific hydration/cross-bundle identity,
  independently executed upstream appearance, physical/cross-engine, actual
  speech and parent verification remain held.
- The seven original Dialog template compositions are separate from these two
  hook patterns; the review's adaptive/geometry/recipe gaps remain open.
- Tooltip's original standalone/component enclosing-suite unions remain held.
- Table geometry/pipeline, Calendar/date, CommandPalette/Typeahead and Resizable
  saved-code adaptations still need their exact owner scopes. Source-access
  blockers must be resolved rather than guessed.
- Rich editor runtime/bridge, chat editor ownership, actual incompatible APIs and
  structural portal/identity decisions still require concrete approval where
  applicable. No such decision was silently accepted in this slice.

Next implementation must be separately scoped from the completed reports and
this newer receipt. No queue is started and no additional task is released.

Evidence: [local recipe receipt](prerequisite-implementation/useImperativeDialog.json).
