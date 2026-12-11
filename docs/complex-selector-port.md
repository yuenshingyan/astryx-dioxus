# Complex Selector

`src/complex_selector/` composes Field with the shared Popover controller. The caller owns the typed value and supplies popup content. Content receives the current value and separate change and close callbacks. ArrowDown opens the popup; an owned `data-autofocus` target receives focus, or the popup itself does if no target is supplied. Escape and explicit dismissal return focus to the trigger when focus was inside the popup.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `ComplexSelector/ComplexSelector.tsx` (`20dd988dd6a07b49c7734ba5f1e9f4d5736875da`), its spec (`a786d91770378b592dde6541cc71e24af179722e`), and the Fruit blend showcase (`3fac01acbf9d3b7beccf3d62c2566314328d85ce`). The adapted showcase retains the fruit and ripeness choices and the initial Apple · Juicy value. It uses native table buttons rather than the catalog's arrow-navigable grid.

The CSS bundle check, all five Rust checks, and five Chrome suites passed. The focused suite verified the dialog name, ArrowDown opening, initial focus, caller-owned value updates, and focus return after selection or Escape. The status follow-up adds caller-owned attached and detached messages via Field. The local Fruit blend showcase adds a warning for peak fruit. Chrome verified that selecting it adds the warning to the trigger’s accessible description without marking the field invalid, and that choosing tender fruit clears the warning while retaining help text. The CSS bundle check, all five Rust checks, and the ComplexSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. Tooltip status, custom triggers, async changes, touch behavior, grid navigation in the showcase, spoken feedback, and visual parity remain open. The loading follow-up adds caller-controlled `is_loading`: the trigger exposes `aria-busy` and shows a decorative spinner without blocking popup access or selection. Chrome verified focus retention when loading starts, selection and focus return while busy, and removal of the spinner and busy state. The CSS bundle check, all five Rust checks, and the ComplexSelector, Selector, MultiSelector, and showcase-navigation Chrome suites passed. Spinner motion and spoken feedback were not tested. These are historical checks of the earlier checkpoint, not results for the implementation below.

## Pinned-source follow-up

Compared against `ComplexSelector.tsx`, `ComplexSelector.doc.mjs`, and the three CLI template docs and implementations at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The trigger adopts the input/secondary/ghost treatments and shared 28/32/36px tokens. Placement and alignment use the existing Popover runtime and Layer viewport insets. The same selector-owned visibility transition handles the trigger, ArrowDown, the imperative handle, Escape, light-dismiss, and the content close callback. An explicit loading flag and pending change actions contribute to the busy state independently of disablement.

The Rust API retains `content`, `FieldStatusPlacement`, and the existing `ComplexSelectorContent` fields. Use `render_content` for the additional busy state and IDs and `has_status_tooltip` for the separate validation info tip; there is no `Tooltip` member of the existing `status_variant` enum. Custom triggers spread `ComplexSelectorTriggerProps::attributes()` and forward `onclick`, `onkeydown`, and `onmounted` on the focusable opener. The forwarded DOM ID provides anchoring and focus return; the mount binding connects the disabled reason. The caller should omit their own tooltip while the selector is disabled.

The fruit grid now owns its roving tab stop and two-axis navigation instead of using independent table tab stops. The tree delegates navigation to the existing TreeList. The deadline draft is mounted only while open, uses the native date and time fields, and commits only on Apply. Unlike the pinned deadline implementation, which commits individual edits, this intentionally follows the checklist's staged Apply/Cancel contract.

## Closure assignment ComplexSelector-closure-01

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(a Stack Toast verifier-target correction, not a ComplexSelector patch),
`docs/queue-recovery.md`, the current component/styles/tests, and upstream
`ComplexSelector.tsx` and `ComplexSelector.doc.mjs` at the pinned revision above.
The four assigned behaviors already exist; no production code was changed.

`tests/complex_selector_closure.rs` adds nine variant/size render cases, all twelve
placement/alignment pairs, all 27 variant/severity/status-presentation cases, and
three omitted-status-placement cases. Assertions target the control, dialog,
trigger, status message, indicator, and tooltip attributes separately. A stylesheet
contract test checks the shared 28/32/36px token wiring and resting bordered,
neutral, and transparent treatments; it is **not** a visual comparison. The existing
`complex_selector` SSR suite checks omitted input/md/below/start defaults and the
existing browser suite exercises attached warning descriptions and independent
error-tooltip interaction.

Local checks: standalone rustfmt, browser JavaScript syntax, and patch whitespace.
Cargo and browser execution are deliberately deferred to the coordinator. No
manual device or spoken-output checks were performed.

The coordinator's integration check at `961f3248ac6d19bf4f85e564d1fed38dcfea7934`
reported runtime panics in the four new render tests: the helper accepted an
already-constructed `Element`, so callback-bearing `rsx!` ran outside Dioxus.
The repair passes a cloneable render closure as root props and invokes it inside
the root component. All four matrix tests now defer `rsx!` construction until
`rebuild_in_place`; their assertions and production behavior are unchanged.
Standalone rustfmt and patch-whitespace checks were run for the repair; Cargo
and browser reruns remain coordinator-owned.

**BLOCKED visual closure:** no reproducible pinned ComplexSelector reference
captures and corresponding output-comparison fixture are available in this
assignment. Those captures (with pinned rendering environment, viewport, theme,
fonts, and states) plus an executable actual-output comparison are prerequisites
for claiming appearance parity. The new SSR/token assertions do not close that
gap, and placement attributes do not establish actual popup geometry.

## Checklist follow-up

- **Implementation changes (04, 07, 10, 11):** Attached status replaces the disclosure mark with the shared severity glyph; detached status keeps the chevron; tooltip status puts a separately named severity button in the end slot. The trigger refers to the status tooltip (or an explicitly supplied status message ID). Neither focusing nor pressing the status button opens the dialog. The disabled reason still describes the actual focusable trigger and now also reveals on touch. A press on built-in control-box chrome uses the same cancelable click as the trigger.
- **Named examples (13–15):** Kept the saved staged Deadline Picker and Tree Search rather than rebuilding them. The fruit example retains its local two-axis roving focus, exposes the grid instructions, and paints the selected and keyboard-focused cells distinctly. The Tree Search delegates focus and activation to TreeList. There is no reusable Rust `useGridFocus`; the fruit grid is caller-owned example code, not a hook inside ComplexSelector.
- **Verification only:** Defaults and remaining variants, sizes, placement/alignment, caller value and async change state, handle transitions, style slots, custom trigger bindings, and focus ownership already existed. Added SSR assertions for markup and browser scenarios for keyboard grid navigation, deadline discard/apply, filtered tree selection, status and disabled tooltips, veto/callback ordering, imperative toggling, and optimistic value/busy state. Rust formatting, JavaScript syntax, and patch whitespace were checked. Cargo/SSR, WASM, the browser suite, geometry and visual parity (including at narrow widths), and assistive-technology verification remain unrun. The coordinator owns those runs and regeneration of `assets/astryx.css`.
- **Blocked shared-runtime parity (06/12):** The popup owns focus restoration, but `on_open_change(false)` currently reports the Rust visibility request before browser focus restoration. Matching upstream focus-before-notification across all dismissal paths needs an actual-close acknowledgement from `src/popover/popover.js`, forwarded through `src/popover/use_popover.rs`; both files are outside this assignment. The checklist stays open.
