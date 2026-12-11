# Toast

`Toast` is an inline preview. The caller removes it after an `Auto` or `Manual` dismissal request. Info defaults to 5000 ms; error persists by default. `is_auto_hide` overrides either default. Pause on hover, focus, window blur, or a gesture is supplemental, not a WCAG 2.2.1 exemption: set `is_auto_hide` to false for information or actions that must stay available, or let users get the same information or take the same action without a time limit elsewhere.

Both standalone and hosted cards have the `astryx-toast` theme target and own their `data-type` attribute. Standalone `Toast` forwards caller `data-*` except owned state and theme attributes (including `data-theme` and `data-astryx-theme`). Its default layout announces the body, not the trailing controls; hosted cards delegate to the viewport. Both accept rich body and trailing content. A custom renderer keeps the outer card and timer, replaces the default flex layout, and supplies its own dismissal control via `dismiss`.

Compared against Meta Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Toast/Toast.tsx` (`be220993f46f1964127cf7439a88b208359b9a74`), `Toast.doc.mjs` (`c2c6bea9cfc70acee8372aaa6bba01c89d81dfe0`), and all seven named template source/doc pairs. `examples/showcase/toast.rs` uses a public viewport for the imperative triggers and persistent inline cards for previews. The settings example keeps Undo available until dismissal and overwrites success or failure by `settings-save`. The deduplication example uses deterministic upload progress and the dismiss example retains only the active upload's dismiss handle.

## Host and queue

At the same pin, the Toast viewport (`ac1a3d2a5b135958d66eb9302868ed8e321119d9`), hook (`79b9f5eddc10f56c4564260ba1a26e185a93391b`), types (`f1e7223655561faec8b7174011ea088d2d717389`), gesture (`3931c29aacc2432d684548ad1f5c6146cff36ef7`), `Layer/LayerProvider.tsx` (`df0ad8c6b64e89dafa5324afafcef693aeb4d4cb`) and `Layer/toastHost.tsx` (`111d140b6bc7e675eabb160438e98de689cbb8ac`) were verified against the pinned recursive tree. The shared theme token and standalone surface source were verified there too.

Call `use_toast()` in a descendant of `LayerProvider` or `ToastViewport`. Showing `ToastOptions` returns an ID-bound dismiss function. A nested layer provider shares the root's host. Use an explicit `ToastViewport` for a separately configured queue, position, count, labels, and toast-only edge overrides without changing the existing `LayerProviderProps` API. The queue keeps hidden entries, overwrites a namesake in place, and ignores a repeat on request. Hosted rows have their own resolved timing, exit transitions, custom layout, and a single announcement path via the shared writer. Both hosted and standalone timers hold during a touch/pen gesture. The gesture claims only dominant movement toward the dismiss edge past the drag slop; opposite, horizontal, and mouse movement do not dismiss. The inline surface uses the bottom edge; hosted motion follows the viewport position.

An overwrite keeps the focus of a retained control. If a commit removes that control, the viewport tries a control in the same row first; if the row leaves, it tries neighboring rows. It restores prior page focus when the last row leaves, without taking focus back from a control the user moved to.

## Verification only

- Toast:01–06: Defaults, collision behavior, callback reasons, swipe thresholds, rich slots, and custom rendering already existed. The fixes are limited to focus recovery, explicit pen event filtering, and keeping the default inline layout out of custom cards. Added SSR coverage for both timing overrides, attribute ownership, custom content, and absence of card-level live semantics in the viewport. Real timer expiry and focus handoff still need browser verification. Node simulated focus recovery and both swipe edges, touch/pen intent and release, rejected native movement, interactive-target exclusion and mouse exclusion; this is not device evidence.
- Toast:07 (non-modal): Browser coverage checks the shared live-region DOM, a narrow viewport's gutters, and message wrapping. Actual speech, safe-area devices and visual comparison remain unverified.
- Toast:08–14: All seven named examples already exist. Added browser cases for each, including repeated Save and Undo, and the programmatic upload cleanup example also releases its handle on manual dismissal. These cases are unrun.

Ran scoped rustfmt, `git diff --check`, JavaScript syntax checks for the Dioxus eval wrappers and `tests/toast.browser.mjs`, and Node gesture and focus simulations. The coordinator owns Cargo checks/tests, CSS regeneration and bundle validation, and browser execution. The checklist stays open.

## Toast-closure-09 focused follow-up

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before making changes. That saved result changes the
private Stack Toast verification target, not these public Toast examples; no
patch from it needs repeating here. Retrieved and read all four assigned
`ToastAction`, `ToastDeduplication`, `ToastDismiss`, and `ToastStacking` `.tsx`
and `.doc.mjs` files directly from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

The implementation already covers the assigned behavior; production code is
unchanged. Existing showcase adaptations remain explicit: deterministic progress
instead of random percentages, a local report anchor, Undo removes its inline
preview, and upload operations use a unique ID and release the saved handle on
hide. No modal registry or Toast-only modal substitute was added.

Added executable suites (not executed in this worktree):

- `toast_closure` Rust: `action_button_and_link_are_persistent_native_controls`
  asserts native button/link markup and no duration;
  `repeated_ignore_keeps_original_and_overwrite_replaces_only_its_slot` checks
  eight collisions, two rows, original content/order and stale/ignored handles;
  `long_operation_cleanup_is_idempotent_and_does_not_dismiss_the_next_operation`
  checks persistence attributes, exactly-once Manual callbacks and isolation;
  `repeated_queue_cycles_resurface_hidden_entries_and_leave_no_rows` checks
  four overflow/resurface/drain cycles. SSR does not execute animations.
- `toast_closure.browser`: waits beyond 5000 ms for both inline actions and the
  hosted upload, activates the report link and Undo, checks repeated ignore IDs
  and overwrite DOM-slot retention, exercises code/manual cleanup and restart,
  and checks three ordered mount/settle/exit/removal cycles (nine unique IDs and
  nine observed exiting transitions). It is a behavioral test, not a paint or
  animation-curve comparison. Existing `toast`, `toast_host`, and `toast.browser`
  remain declared regression suites.

Ran standalone rustfmt on the new Rust test, Node syntax validation on the new
browser suite, and `git diff --check`. Cargo and browser execution are intentionally
deferred to the coordinator. No Chrome, background service, manual device check,
or screen-reader output was used.

Pinned appearance remains **BLOCKED**: this assignment has no reproducible
public Toast Action/Deduplication/Dismiss/Stacking reference captures and no
pixel-comparison test against those captures. The prerequisite is coordinator-
provided or coordinator-authorized pinned reference captures with viewport,
theme, fonts, and animation checkpoint metadata, plus execution of an actual
output comparison. Private Stack Toast captures do not establish public Toast
recipe parity. No visual closure is claimed by the DOM/SSR assertions above.

## Toast-closure-13 focused follow-up

Reviewed `AGENTS.md`, these port notes, `docs/queue-recovery.md`, and the full
saved diff at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier
routing only). Retrieved and read `ToastTypes.tsx`, `ToastTypes.doc.mjs`,
`useToastHookUsage.tsx`, and `useToastHookUsage.doc.mjs` from the raw Meta Astryx
repository at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Both assigned examples already exist; no production changes were necessary.
The Types previews deliberately persist, as in the pinned source; their triggers
show default-timed info and persistent error. Settings uses `settings-save` for
both success and failure. Its existing persistent Undo is an explicit timing
adaptation (the pinned hook recipe uses default info timing), not claimed exact
upstream behavior. No modal registry or Toast-only rehosting was added.

Extended executable suites, **not executed here**:

- `toast_closure`: `types_defaults_time_info_and_keep_error_persistent` asserts
  two typed rows, info duration 5000, no error duration, and independent removal.
  `settings_save_id_replaces_success_with_failure_and_stale_undo_is_harmless`
  asserts one row after repeated success/failure, native Undo markup, no stale
  success/Undo after failure, persistent error, and harmless stale handles.
- `toast_closure.browser`: the Toast:13 block triggers both named Types previews,
  checks type/duration, waits beyond five seconds with focus and pointer away,
  observes info removal and retained error, then manually dismisses the error.
  The Toast:14 block asserts replacement IDs and retained row identity across
  repeated Save, one row, persistent Undo, original and advanced Undo targets,
  success-to-error replacement, no stale Undo, persistent repeated failure,
  error-to-success replacement, and that rejected edits never become saved
  Undo targets. These checks extend the existing `toast.browser` coverage.

Ran standalone `rustfmt --edition 2024 tests/toast_closure.rs`,
`node --check tests/toast_closure.browser.mjs`, and `git diff --check`.
No Cargo, Chrome, background service, device checks, or spoken-output checks
were run; the coordinator owns execution of the declared suites.

Pinned appearance for Toast:13 and Toast:14 remains **BLOCKED**: no reproducible
reference captures of these two public recipes, with pinned revision, viewport,
theme, fonts, and animation checkpoint metadata, are supplied. Coordinator-
provided or authorized reference capture generation and an executable comparison
of rendered output against those references are required. The behavioral tests
above do not compare pixels and do not establish visual parity. The existing
private Stack Toast captures do not cover these public recipes.

## Toast-closure-13 integration repair

The coordinator reported all focused Rust suites and `toast.browser` passing,
then `toast_closure.browser` failing because the Types info assertion read
`data-type` from the viewport row. Inspected `src/toast/toast_viewport.rs`:
rows own timing and queue identity; nested `.astryx-hosted-toast` cards own type.
Corrected all three assigned type assertions (Types info/error and Settings
failure) to query that card. Timing assertions remain on the row. Production
code is unchanged. Re-read the pinned Types and Settings source/doc pairs and
saved recovery result; no integration checkpoint was merged.

Ran `node --check tests/toast_closure.browser.mjs`, JSON parsing of the evidence,
and `git diff --check`. Cargo and browser execution remain coordinator-owned;
this repair has not been browser-executed here. The missing pinned public recipe
reference captures and executable visual comparison remain blockers, unchanged.

## Toast-closure-01 focused follow-up

Read `AGENTS.md`, the recovery notes and saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
full diff before changes; that result only routes private Stack Toast verification.
Retrieved and read `Toast.tsx`, `Toast.doc.mjs`, `types.ts`, `ToastViewport.tsx`,
`useToast.tsx` and `useToastGesture.ts` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected the current inline and
hosted implementation and focused suites. Assigned behavior already exists;
production code and styles are unchanged.

Extended `toast_closure` with
`collision_defaults_to_overwrite_but_equal_bodies_without_ids_are_independent`:
assert default Overwrite, independent unkeyed equal messages, replacement by ID,
and stale-handle safety. Existing `toast`, `toast_host`, `toast_closure`,
`toast.browser`, and `toast_closure.browser` are executable regression suites
declared in `docs/closure-evidence/Toast-closure-01.json`; Rust/browser execution
is deferred to the coordinator, not claimed passed here.

Added `tests/fixtures/toast-closure/behavior.mjs`, runnable with
`node --test tests/fixtures/toast-closure/behavior.mjs`. All eight Node tests
passed. They execute the real inline timer and shared gesture scripts with
simulated event targets and deterministic clocks: compare Auto/Manual signal
arrays and exactly-once delivery, verify cleanup of clocks/listeners/observer,
and exercise both edge signs with touch, pen and excluded mouse. Assertions
check slop and diagonal movement before native suppression, signed travel/exit,
horizontal/opposite rejection, noncancelable native-scroll rejection and
interactive-target exclusion. These are simulations, not device/browser or
paint evidence. Existing SSR tests already cover both timing overrides, defaults,
close names and queue lifecycles. WCAG timing still requires caller-provided
untimed access or persistence; hover/focus pauses alone are not an exemption.

Ran standalone rustfmt for `tests/toast_closure.rs`, Node syntax checks for both
declared browser suites, JSON parsing and `git diff --check`. No Cargo, Chrome,
background service, manual device checks or spoken-output checks were run.

Pinned entry/exit appearance remains **BLOCKED**: public Toast reference captures
with revision, viewport, theme, font and animation checkpoint metadata, plus an
executable rendered-output comparison, must be supplied or capture generation
authorized by the coordinator. The Node style assertions and existing DOM tests
do not prove visual parity. No modal registry changes or Toast-only substitute
were made; the existing shared-registry dependency remains with the coordinator.

## Toast-closure-05 focused follow-up

Read `AGENTS.md`, the port/recovery notes, and the full saved diff at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before changes. It routes private
Stack Toast verification and supplies no missing public Toast patch. Retrieved
and read `Toast.tsx`, `Toast.doc.mjs`, `types.ts`, `ToastViewport.tsx`, and the
`ToastShowcase.tsx`/`.doc.mjs` pair at pinned revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Assigned slot, custom-renderer, attribute-ownership and imperative showcase
behavior already exists; production code and styles are unchanged. Extended
`toast_closure` with
`per_toast_custom_layout_keeps_timing_and_dismisses_only_its_own_card`: asserts
rich body/link slots, all resolved settings, themed outer card and 2300ms timing,
no default inner/actions or injected close/live semantics, coexistence with an
ordinary default card, and exactly-once Manual dismissal via the renderer's
callback without removing the ordinary card. This invokes the callback directly,
not a browser click. `custom_inline_layout_without_controls_gets_no_injected_close`
asserts a custom renderer without controls gets none injected while retaining
the outer card and default timer. Existing `toast` and `toast_host` cover rich
slots, owned attributes and hosted custom defaults. `toast.browser` now checks
the named Show toast trigger creates one default-timed viewport row with one
Dismiss control, and dismissing it leaves the persistent inline preview intact.
These executable Rust/browser suites are declared but not run here.

Validation: standalone rustfmt, Node syntax check and `git diff --check` only.
No Cargo, Chrome, background service, device checks or spoken-output checks.
Coordinator owns suite execution. Toast:07 modal closure remains **BLOCKED** on
the shared modal outlet registry and renderer-safe host described below; no
Toast-only substitute was added. Safe-area hardware behavior is not claimed by
the existing narrow-viewport DOM assertions. Pinned appearance (including the
named Toast showcase) remains **BLOCKED** on reproducible public Toast reference
captures with revision, viewport, theme, fonts and animation checkpoints, and an
executable rendered-output comparison. Coordinator-provided captures or explicit
authorization for reference capture generation and comparison execution are
required; existing private Stack Toast captures do not cover this recipe.

## Blocked

- Toast:07 (modal): The existing top-layer popover uses the shared writer inside an identifiable active native modal. It does not guess when focus cannot identify the active modal and does not move renderer-owned cards. The viewport controls remain inert outside the modal. Full parity requires a shared Layer modal-outlet registry (`src/layer/modal_outlet.rs`, not present; registration/export in `src/layer/mod.rs`) and a renderer-safe host. Native presentation integration belongs in `src/dialog/dialog.js` (also used by AlertDialog), `src/drawer/use_drawer_dialog_presence.js`, `src/bottom_sheet/host.js`, and `src/mobile_nav/mobile_nav.js`. No Toast-only registry was added.

Other pinned differences remain: `use_toast()` returns `None` without a provider, since the pinned fallback creates a second renderer root and the crate does not select one. Measured MediaTheme and the pre-commit plain-text announce path are not ported; hosted text is read from committed visible rows.
