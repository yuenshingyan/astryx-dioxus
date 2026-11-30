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

## Blocked

- **01 (no-host fallback):** Upstream mounts a second React DOM root on the first show call. This crate does not select a Dioxus renderer, and a hook alone cannot insert arbitrary Dioxus elements into its caller's tree. `use_toast()` still returns `None` without a host. A renderer-specific fallback requires an approved renderer integration (`Cargo.toml` is outside this assignment) and a compatibility decision before changing the existing `Option<ShowToastFn>` API.
- **09 (modal when focus cannot identify the active dialog):** The existing writer supports a single identifiable native modal and uses focus to disambiguate multiple modals. Full routing needs the shared outlet order used upstream, not a Toast-local inference. Out-of-scope integration: `src/layer/modal_outlet.rs` (new), `src/layer/mod.rs`, `src/dialog/dialog.js`, `src/drawer/use_drawer_dialog_presence.js`, `src/bottom_sheet/host.js`, and `src/mobile_nav/mobile_nav.js`. Interactive rehosting is a separate Toast limitation; see [Toast](toast-port.md).
