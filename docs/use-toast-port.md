# useToast

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Toast/{useToast.tsx,useToast.doc.mjs,types.ts,Toast.doc.mjs,ToastViewport.tsx,useToastGesture.ts}`, `packages/core/src/Layer/toastHost.tsx`, and the `useToastHookUsage` template and doc.

Call `use_toast()` without arguments in a child of `LayerProvider` (or an explicit `ToastViewport`), not in the component that renders that provider. With a host, the returned `ShowToastFn` accepts `ToastOptions` and returns an ID-bound manual dismiss function. There is no caller-owned open state; the viewport and its queue handle placement, stacking, timing, and `unique_id` collisions.

Use short, nonblocking save, delete, or status feedback. Put critical errors requiring acknowledgment in an alert dialog, persistent in-context messages in a banner, and field validation next to the field. Info is timed by default (5000 ms), error is persistent by default, and either can override timing. WCAG 2.2.1 still applies: set `is_auto_hide: Some(false)` for an action or information that must remain available, or make it available elsewhere without a time limit. Hover or focus pauses alone do not meet that requirement.

## Implementation and examples

- `useToast — Settings Saved` already exists in `examples/showcase/toast.rs`. It retains Undo until dismissal, keeps the previous value through a repeated save, and replaces either outcome under one ID.
- `useToast — Shared Custom Layout` in `examples/showcase/use_toast.rs` demonstrates a wrapper that sets `render_content` on each call. The same viewport still renders notices from a direct hook caller with the standard layout. The custom notifications use `Text` for the body and a `Badge` in the optional end slot, with a caller-rendered close control and the most recent sync status available outside the viewport.
- `src/toast/toast_gesture.js` abandons a finger swipe if later events reveal a second contact outside the card, even if the swipe was previously claimed. That leaves multi-touch gestures to the browser and prevents a release with another finger down from dismissing the toast.

## Verification only

- **01 (hosted), 02–07, 11:** Reused the hook, LayerProvider/viewport queue, resolved defaults, rich slots, close handle, and settings example. `tests/toast_host.rs` checks overwrite/ignore, stale handles, hidden rows, timing overrides, the manual callback, resolved custom renderer props (now including type), and lack of card live-region attributes. `tests/toast.browser.mjs` already exercises the named Settings Saved flow, placement/gutters/wrapping on a narrow viewport, and standard hosted timing.
- **05, 07–10:** The new `tests/use_toast.browser.mjs` exercises a custom and standard toast in one host, caller-owned dismissal versus timer expiry, assertion routing to a single native modal's live region, and absence of card live semantics. On real DOM listeners it drives synthetic events for top/bottom touch direction, the claim threshold, horizontal/opposite intent, mouse exclusion, and second-contact rejection during movement and release. This does not establish hardware pen/touch behavior or actual scroll/zoom arbitration.
- **Open manual/visual checks:** Actual speech (including over a modal); mobile safe areas and native touch/pen gestures, zoom and desktop text selection; visual comparison of the named Settings Saved example and review of the custom layout in both color modes.

No Rust build/tests, browser execution, or asset regeneration were run here; those are coordinator-owned. The checklist stays open.

## useToast-closure-01 focused review

Read `AGENTS.md`, both Toast port notes, `docs/queue-recovery.md`, and the full
saved diff at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast
verification routing; no public hook patch to repeat). Retrieved and read
`Toast/useToast.tsx`, `Toast/useToast.doc.mjs`, `Toast/types.ts`, and
`Layer/toastHost.tsx` directly from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production code is unchanged. Hosted behavior already exists. Added the
`use_toast_closure` Rust suite:

- `hook_resolves_both_types_and_every_auto_hide_override`: six cases assert the
  resolved type, automatic/persistent setting, default 5000 ms, matching row
  duration attribute, and removal by the returned imperative function.
- `persistent_action_ignores_duration_and_manual_dismiss_is_idempotent`:
  native Undo button remains in a row with no duration despite a supplied 25 ms
  duration; repeated imperative dismissal reports Manual exactly once.
- `default_options_and_empty_unique_ids_do_not_deduplicate`: asserts Info and
  Overwrite defaults, unspecified timing options, and independent dismissal of
  two empty-ID entries even with Ignore requested.

Existing `toast_host` checks nonempty-ID overwrite/ignore, stale/ignored handles,
explicit 1400 ms timed errors, persistent info, and nested LayerProvider sharing.
Existing `toast.browser` checks real default info expiry, persistent error,
programmatic dismissal and repeated ID collisions. Existing `use_toast.browser`
checks explicit 1500 ms expiry and Manual/Automatic callback reasons. These are
executable declarations, not execution results for this worktree. SSR absence
of a duration attribute is not itself proof of elapsed-time persistence or WCAG
conformance; applications must retain essential information/actions without a
time limit as documented above.

Ran standalone rustfmt on the new suite, Node syntax checks on `toast.browser`
and `use_toast.browser`, JSON parsing of closure evidence, and `git diff --check`.
Cargo and browser execution are deferred to the coordinator. No Chrome, service,
manual device checks, spoken-output checks, or visual comparison was run.
The assigned requirements do not request pinned appearance; no visual parity is
claimed. Requirement 01 remains partially **BLOCKED**, for the exact renderer
and API approvals below; a DOM-only substitute would not mount arbitrary
caller-supplied Dioxus content faithfully.

## Blocked

- **01 (no-host fallback):** Upstream mounts a second React DOM root on the first show call. This crate does not select a Dioxus renderer, and a hook alone cannot insert arbitrary Dioxus elements into its caller's tree. `use_toast()` still returns `None` without a host. A renderer-specific fallback requires an approved renderer integration (`Cargo.toml` is outside this assignment) and a compatibility decision before changing the existing `Option<ShowToastFn>` API.
- **09 (modal when focus cannot identify the active dialog):** The existing writer supports a single identifiable native modal and uses focus to disambiguate multiple modals. Full routing needs the shared outlet order used upstream, not a Toast-local inference. Out-of-scope integration: `src/layer/modal_outlet.rs` (new), `src/layer/mod.rs`, `src/dialog/dialog.js`, `src/drawer/use_drawer_dialog_presence.js`, `src/bottom_sheet/host.js`, and `src/mobile_nav/mobile_nav.js`. Interactive rehosting is a separate Toast limitation; see [Toast](toast-port.md).


## useToast-closure-09 focused review

Reviewed `AGENTS.md`, both Toast port notes, `docs/queue-recovery.md`, and
saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` in full. That
result only corrects private Stack Toast verifier routing; there is no public
hook patch to repeat. Read the pinned `Toast/useToast.tsx`, `useToast.doc.mjs`,
`useToastGesture.ts`, and `ToastViewport.tsx` from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production behavior already exists and is unchanged. Extended the executable
`use_toast.browser` suite (not executed here):

- **09:** A 240 px viewport stress case replaces the standard notice body with
  a long unbroken token. It asserts positive four-edge computed gutters,
  row bounds strictly inside the viewport, no horizontal body overflow,
  multiline height, and a nonzero close button contained within the row.
  This is a CSS containment test using mutated DOM content, not a renderer
  content test, safe-area-device test, or pinned visual comparison. Existing
  assertions wait for the assertive modal writer and reject hosted card live
  roles/attributes (excluding the close Button's independent empty status).
- **10:** Trusted CDP pen input exercises real pointer capture. Event audits
  assert `[false, false]` cancellation for horizontal/opposite intent and
  `[false, true]` for slop then edge-directed movement. Both top/upward and
  bottom/downward routing assert Manual callback and row removal. The bottom
  pen case temporarily changes the callback-bearing viewport's position
  attribute and restores it; the existing bottom finger case uses the actual
  bottom showcase host. Existing synthetic TouchEvents check direction,
  5 px slop, horizontal/opposite rejection, multiple contacts, and exit offsets;
  mouse pointer events leave the card undismissed. Neither synthetic finger
  input nor CDP pen input establishes hardware scroll/zoom arbitration or
  native desktop text selection.
- **11:** Existing `use_toast_closure` test
  `persistent_action_ignores_duration_and_manual_dismiss_is_idempotent`
  asserts a native Undo, absent timing despite a 25 ms supplied duration, and
  exactly one Manual callback. `toast_closure.browser` waits beyond default
  timing for actions/upload and exercises Settings Undo. `use_toast.browser`
  waits for Automatic status expiry and asserts that the last status remains
  outside the toast. Guidance above already reserves critical errors for
  AlertDialog, persistent messages for Banner, and validation for fields;
  essential actions must persist or remain available elsewhere. These are
  usage constraints, not a hook-level prohibition on arbitrary caller text.

Ran `node --check tests/use_toast.browser.mjs`, JSON parsing of the evidence,
and `git diff --check`. No Cargo, Chrome, background service, device check,
spoken-output check, or pixel comparison was run. All Rust and browser execution
is coordinator-owned. This assignment makes no pinned appearance claim; DOM
containment and live-region routing do not prove visual parity or speech.

**09 remains partially BLOCKED:** When focus cannot identify the active native
modal, full announcement routing requires the shared modal-outlet order. The
exact prerequisite is coordinator-owned shared Layer integration in
`src/layer/modal_outlet.rs`, `src/layer/mod.rs`, `src/dialog/dialog.js`,
`src/drawer/use_drawer_dialog_presence.js`, `src/bottom_sheet/host.js`, and
`src/mobile_nav/mobile_nav.js`, outside the allowed files. No Toast-local
registry or renderer-owned-node reparenting substitute was added. Hardware
safe-area/gesture and actual assistive-technology output remain unverified,
not reported as manual passes.
