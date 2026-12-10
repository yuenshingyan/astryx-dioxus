# InfoTip checkpoint

The checklist remains open. Compared the existing port and saved work (`71d7df5`) against Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `InfoTip.tsx`, the API docs, the component spec, the pin tests, `IconSize.stylex.ts`, and the three templates under `InfoTip/`.

## Implementation

- **01, 05:** The existing `IconSize` mapping supplies 12/16/20/24 px at a 16 px root, defaulting to `sm` for InfoTip. The upstream API has no color, placement, or style presets; metric definitions, permission notes, and field help vary the content, not the component styling.
- **02:** The component already requires plain-text content and resolves `@astryx.infoTip.label` when no nonblank caller label is supplied. Blank catalog translations now fall back to “More information” rather than leaving the button unnamed.
- **03–04:** The existing native button owns the name and pressed disclosure, and forwards host data attributes. The shared Tooltip controller owns hover and focus previews, promotion to a pin, dismissal, and the polite announcement. No new interaction or announcement path was added.
- **06–08:** The showcase already contains `InfoTipMetricDefinitions`, `InfoTipPermissionNotes`, and `InfoTipShowcase`, with the pinned titles, copy, and stack arrangements. Only a test selector was added to the compact example.

## Verification only

- `tests/info_tip.rs` covers all four size mappings and the default, text-only help, English and localized names (including blank translation fallback and a caller override), and closed-state attribute ownership.
- `tests/info_tip.browser.mjs` checks the rendered examples, default glyph size, Tab and hover previews, mouse and touch activation, Enter and Space, Escape, outside press, and focus leaving. It also checks that pinning keeps the hovered surface open and writes the help once to the live region. A DOM write does not establish what a screen reader actually speaks.
- The previous checkpoint recorded Chrome focus preview, Enter pin, second activation, and Escape, plus a mocked-DOM check of preview retention and one announcement request. This pass ran `rustfmt --check` on the changed Rust files, `node --check tests/info_tip.browser.mjs`, and `git diff --check`. Cargo and browser checks were not run here; runtime execution, rendered visual comparison, and spoken output remain unverified in this pass.

## Blocked items

No implementation blocker or out-of-scope file change was identified for 01–08. Spoken verification still requires a screen reader; the coordinator runs the shared checks. Registry artwork and the extended touch hit area from the broader upstream spec are outside these eight requirements.

## Closure assignment InfoTip-closure-01 (requirements 01–04)

Re-read `AGENTS.md`, `docs/queue-recovery.md`, and the saved checkpoint at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending tests. Re-fetched and
reviewed `InfoTip.tsx`, `InfoTip.doc.mjs`, `InfoTip.pin.test.tsx`,
`IconSize.stylex.ts`, and `InfoTip.spec.md` from upstream commit
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The current component and shared
Tooltip controller already implement the assigned behavior; production code is unchanged.

- `tests/info_tip.rs`: strengthened
  `closed_button_owns_its_name_description_and_disclosure` to reject caller attempts
  to replace the description, remove Tab reachability, or change the native button role.
  Existing tests cover required plain-text content, translated/default/specialized
  labels, all four rem size mappings, and the default small size.
- `tests/info_tip.browser.mjs`: added explicit second-mouse-click and second-Enter
  dismissal cycles, plus silence assertions for focus preview and second Enter.
  Existing assertions check hover/focus preview, pin continuity, one polite live-region
  write on the initial pin, Tab reachability, touch/Space activation, outside press,
  Escape, focus leaving, and button-owned disclosure attributes.
- Passed here: `node --check tests/info_tip.browser.mjs`,
  `rustfmt --edition 2024 --check tests/info_tip.rs`, and `git diff --check`.
- Not run here, per assignment: Cargo suites and browser runtime suites (no Chrome
  or service started). Coordinator executable suites: `info_tip` and
  `info_tip.browser`. Live-region DOM writes are not proof of spoken output;
  no screen-reader or manual-device result is claimed.

BLOCKED: Pinned visual parity cannot be established from DOM assertions. There are
no InfoTip reference captures or executable image comparisons in this worktree.
Prerequisite: reproducible captures of the pinned upstream component at the stated
commit and the Dioxus output under identical theme, font, viewport, root size, and
browser settings, with an actual output-image comparison run by the coordinator.
The source/rem assertions establish the size contract, not visual parity. This
supersedes the earlier checkpoint's absence-of-blockers statement for visual closure.

## Closure assignment InfoTip-closure-05 (requirements 05–08)

Reviewed `AGENTS.md`, recovery notes, and the saved example at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Re-fetched the pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e` InfoTip implementation, API doc,
component spec, and all three template implementations and template docs.
The existing showcase matches their titles, metric/permission copy, accessible
labels, and Stack/Text composition; no production or showcase change was needed.
Upstream documents sizes and layout customization, not color/placement/style
presets. Metric definitions, permission notes, and field help are content patterns.

- `info_tip`: added
  `content_patterns_share_the_default_trigger_without_style_variants`, asserting
  the same base class, empty inline style, default small glyph, and absence of
  variant/placement/color markers for three help-content patterns.
- `info_tip.browser`: existing heading and six-row tuple comparisons assert the
  compact example, each label immediately preceding its info button, displayed
  values, accessible names, and associated definition/permission text. Added
  absence of editing controls and a focus/Enter/Escape cycle for all six triggers,
  asserting each pins its own rendered help surface and controls ID, then closes.
  These are DOM/interaction assertions, not image comparisons.
- Passed locally: `node --check tests/info_tip.browser.mjs`,
  `rustfmt --edition 2024 --check tests/info_tip.rs`, `git diff --check`.
  Cargo and browser runtime checks were deliberately not run; the coordinator
  should execute `info_tip` and `info_tip.browser`. No Chrome, background service,
  manual-device check, or spoken-output check was performed.

BLOCKED: Pinned appearance for the three named patterns still lacks reproducible
upstream reference captures and an executable comparison against Dioxus captures.
Prerequisite: capture both implementations at the pinned commit with identical
browser version, viewport, theme, bundled font, root size, and UI state; provide
those reference images and run an actual image comparison. Existing DOM tests
cannot close visual parity. Parent closure remains with the coordinator.

### Integration repair

Reviewed the failed coordinator log for integration checkpoint `9169b278`:
all five `info_tip` Rust tests passed there, but `info_tip.browser` timed out
waiting for the first pattern's programmatic-focus preview. The shared browser
helper creates a new target without explicitly activating it; programmatic focus
in a background page does not establish the active-document focus needed by the
shared `focusin` preview listener. The suite now calls `Page.bringToFront` (as
other keyboard-interaction suites do), waits for `document.hasFocus()`, waits for
each trigger's controller registration, and asserts active-page/trigger focus
before its unchanged preview/pin/close assertions. No production code changed,
no timeout increase or retry was added, and the integration checkpoint was not
merged. Re-read the pinned upstream component, spec, API doc, and three template
implementations for this repair.

Local repair checks: `node --check tests/info_tip.browser.mjs`, evidence JSON
parsing, and `git diff --check`. Cargo and browser runtime were not run per the
assignment; coordinator must rerun `info_tip` and browser `info_tip`. The repair
is not a claimed browser pass. The visual-reference blocker above remains.
