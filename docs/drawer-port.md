# Drawer

## Drawer-closure-17 (requirements 17–19)

Reviewed `AGENTS.md`, both Drawer port notes, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification tooling,
not a Drawer patch). Read `Drawer.tsx`, `useDrawerDialogPresence.ts` and all three
assigned `.doc.mjs`/`.tsx` template pairs directly from Meta Astryx pin
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior,
showcase and CSS were retained.

Executable browser suite `drawer` now additionally asserts:
- **17:** native Enter on the Basic launcher opens controlled state and focuses
  the content fallback; native Enter on its Close exits and restores launcher
  focus. Existing Escape, pointer scrim and pointer Close paths each assert focus
  return to that same launcher.
- **18:** pointer Close on the start example updates `data-open=false` and restores
  its launcher. Existing comparisons check full-height logical placement and
  actual entry/exit transform offsets of one signed panel width in LTR and RTL.
- **19:** each stable width control lowers its exact `--_drawer-width` and updates
  the displayed budget (not stale selection). Existing pixel/rem/percentage
  `offsetWidth` comparisons cover desktop, 420px and 320px widths, plus the
  640/641px breakpoint; each exit restores its selected launcher.

Existing executable Rust suite `drawer_closure` covers the actual named examples
and width prop lowering through `basic_and_scrim_showcases_compose_named_drawers_with_layout_and_close`,
`start_showcase_composes_logical_navigation_with_caller_exit`,
`width_showcase_exposes_pixel_rem_and_percentage_budgets`, and
`width_budgets_and_experimental_default_lower_without_overriding_theme_padding`.
These are markup/behavior assertions, not pinned appearance comparisons.

Validation: Node syntax, evidence JSON parsing and diff whitespace checks only.
Cargo and Chrome were deliberately not run; coordinator execution of Rust
`drawer`/`drawer_closure` and browser `drawer` is required. No manual device or
spoken-output checks are claimed. Parent closure remains with the coordinator.

**BLOCKED (pinned appearance, 17–19):** Reproducible reference captures of pinned
Basic, Start (LTR/RTL), and Widths (pixel/rem/percentage at desktop/mobile), with
viewport, theme, font and direction metadata, plus an executable raster comparison
against Rust-rendered captures are required. None were available. Current Basic
adds an edit trigger/input and RTL wrapper; Start adds navigation links; Widths
adds explanatory text and an experimental control. These existing adaptations
are not claimed visually identical to the pinned templates. DOM geometry and
computed transforms cannot replace the required capture comparison.

## Drawer-closure-13 (requirements 13–16)

Reviewed `AGENTS.md`, both component notes, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue tooling, no Drawer patch).
Read `Drawer.tsx`, `Drawer.doc.mjs`, `useDrawerDialogPresence.ts` and the
Start/Widths/Form/Scrim `.doc.mjs` and `.tsx` pairs directly from Meta Astryx
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior,
showcase and CSS were retained.

- Rust `drawer_closure` adds
  `start_showcase_composes_logical_navigation_with_caller_exit` (start side,
  named nav/destinations, Layout regions and Close) and
  `width_showcase_exposes_pixel_rem_and_percentage_budgets` (actual controls
  and initial budget). Existing width prop/form/scrim matrix assertions remain.
- Browser `drawer` now pauses the actual start-panel transitions and compares
  entry/exit offsets to one signed panel width in both LTR and RTL, then checks
  navigation destinations and restored launcher focus. Width comparisons add
  320px viewports for pixel/rem/percentage budgets and rem at 640/641px.
  The actual modal hasScrim recipe now also closes from a pointer scrim press.
- Existing `drawer` assertions cover form protected scrim, Escape, body-only
  scrolling with a stationary footer, visible Cancel/Save actions and edits;
  modal versus manual-popover presentation, background focus/actions, Close
  exits and scroll-lock style. These are behavioral checks, not visual parity.

Validation: standalone rustfmt, Node syntax, JSON parsing and diff whitespace
checks only. Cargo and Chrome were deliberately not run; coordinator execution
of Rust `drawer`/`drawer_closure` and browser `drawer` is required. No manual
hardware or spoken-output checks were performed. Parent closure stays with the
coordinator.

**BLOCKED (pinned appearance, 13–16):** Need reproducible pinned Start, Widths
(pixel/rem/percentage at desktop/mobile), Form and both Scrim reference captures
with viewport, theme, font and direction metadata, plus an executable raster
comparison against Rust-rendered captures. No such captures/comparison were
available. The local start recipe adds navigation links, widths adds explanatory
text/experimental controls, form adds saved-summary/rollback behavior and a footer
divider, and scrim adds a page action and required sibling. These adaptations
are not claimed to be visually identical to the pinned templates. DOM geometry
and computed transforms do not establish pinned appearance parity.

## Drawer-closure-09 (requirements 09–12)

Reviewed `AGENTS.md`, both port notes, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue tooling, no Drawer patch).
Read the pinned `Drawer.tsx`, `useDrawerDialogPresence.ts`, entrance hold and
input-stream rules, documentation, and Basic/Scrim/Form template implementations
from Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production behavior and recipes were retained; no production/CSS changes.

- Executable Rust suite `drawer_closure` now renders the actual showcase.
  `basic_and_scrim_showcases_compose_named_drawers_with_layout_and_close` checks
  the three named panels' Layout/header/body/Close composition.
  `form_showcase_has_form_purpose_fields_and_ordered_footer_actions` checks form
  purpose, fields, and secondary Cancel before primary Save in the footer.
- Executable browser suite `drawer` retains panel touch-pan suppression, live
  non-modal background tap, held lift across entry completion, compatibility
  click suppression, hybrid mouse movement and keyboard activation assertions.
  Added detail-zero activation after a swallowed touch and repeated last-mouse
  activation without fresh movement. Reduced motion now explicitly compares
  panel/backdrop transition duration to zero and checks animation/hold absence
  on entry and no animation after exit/focus restoration.
- `drawer` adds Basic Close pointer activation/focus return; compares modal
  versus non-modal background focus and both actual Close exits; edits both
  form fields and asserts Cancel rollback, Save summary update and persistence
  on reopening. It requires visible footer actions; existing scroll assertions
  independently check the footer stays pinned while the body scrolls.

Validation: Node syntax, standalone rustfmt, evidence JSON parsing and diff
whitespace checks only. Cargo and Chrome were not run, per assignment; the
coordinator must execute Rust `drawer`/`drawer_closure` and browser `drawer`.
No manual device or spoken-output checks were performed. Parent closure remains
with the coordinator.

**BLOCKED (pinned appearance, 10–12):** Need reproducible reference captures of
Basic, both hasScrim presentations and the form at the pin, recording viewport,
theme, font and direction, plus an executable raster comparison against the
Rust-rendered output. No such captures/comparison were available. DOM/AX and
computed-style assertions do not prove visual parity. The current Basic recipe
also includes an extra edit trigger/input and RTL wrapper; the form adds saved
summary/rollback behavior and a footer divider. These existing demo adaptations
were not silently treated as identical to the pinned templates.

## Drawer-closure-05 (requirements 05–08)

Integration repair: the coordinator's browser run reached the lone Section
zero-padding probe and failed on strict `0` versus `-0` equality. Both top and
bottom margin assertions now use `0 - pixels`, matching CSS's unsigned zero
while preserving exact negative expectations for nonzero steps. Production
code is unchanged. Node syntax and an offline execution of the actual assertion
block passed for all eleven CSS-serialized steps; deliberately incorrect top
and bottom margins were rejected. JSON parse and diff whitespace checks passed.
Cargo and Chrome remain unrun locally; coordinator must rerun `drawer`.

Reviewed project instructions, both port notes, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue tooling, not Drawer).
Re-read `Drawer.tsx`, `Drawer.doc.mjs`, and `useDrawerDialogPresence.ts` directly
from Meta Astryx pin `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The behavior already exists; production code, showcase and CSS are unchanged.

- Rust `drawer_closure`: `every_padding_step_lowers_to_its_container_token`
  covers all eleven public steps; `width_budgets_and_experimental_default_lower_without_overriding_theme_padding`
  covers default/numeric/CSS budgets, omitted/false experimental flags and
  preservation of the theme padding fallback.
- Browser `drawer`: added default-budget comparisons at 1200/640/420/320px,
  all-step Layout region insets and once-only header geometry, theme override
  and spacing-4 fallback. Temporary CSS probes compare Section/Table/Divider
  edges inside the actual Drawer; these are not full component integration or
  raster tests. Bottom safe-area emulation at 0/24px checks additive padding
  for every step and survival below Section bleed. This requires Chromium's
  experimental `Emulation.setSafeAreaInsetsOverride` command (confirmed against
  the DevTools protocol schema); no substitute custom-property inset is used.
- Existing body-scroll/footer-pinning, caller autofocus, required refusal,
  sibling last-opened/top-only Escape and focus-return assertions are retained.
  Added body-node identity during exit and explicit non-nesting of sibling
  hosts. No caching of caller-selected children was introduced.

Validation: standalone rustfmt, Node syntax, JSON parse and diff whitespace
checks only. Cargo and Chrome deliberately unrun; coordinator must execute
Rust suites `drawer`/`drawer_closure` and browser suite `drawer`. No manual
hardware or spoken-output checks were performed. Parent closure stays with
the coordinator.

**BLOCKED (pinned appearance):** Need reproducible captures from the pinned
reference with viewport, theme, font and direction metadata, and an executable
raster comparison with Rust-rendered output. Geometry and computed CSS do not
prove appearance parity. The pre-existing non-modal-above-modal interactivity
limit below also remains: native modal inertness requires an approved shared
hosting design, not nested Drawers.

## Drawer-closure-01 (requirements 01–04)

Reviewed `AGENTS.md`, both Drawer port notes, `docs/queue-recovery.md`, and saved
Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification
tooling, no Drawer patch). Re-read `Drawer.tsx`, `useDrawerDialogPresence.ts` and
`Drawer.doc.mjs` directly from Meta Astryx pin
`476a3153417dbf75c565f7df05b0784e94ddd59e` via raw GitHub URLs.
Existing production behavior was retained; no CSS or showcase changes.

- Rust suite `drawer_closure` adds default end/modal/info assertions and all six
  purpose/scrim combinations, including modal-only alertdialog and caller-only
  exits. Existing `drawer` covers naming and the native focus fallback.
- Browser suite `drawer` now compares both logical edges in both directions at
  rest, including full height/top alignment. It adds forward/reverse modal Tab
  traversal (allowing body when focus moves into browser chrome, not background
  controls) and non-modal Tab escape to a real background button.
- The non-modal purpose matrix checks consumed Escape, form/info dismissal,
  required refusal, and a visible consumer exit that still closes required.
  It varies the controller's `data-purpose` input on the actual host; the SSR
  matrix independently checks prop lowering. It does not test reactive changes
  to the purpose prop. Existing browser assertions cover modal dismissal rules,
  accessible roles, live background action, scroll-lock style and controlled exit.

**BLOCKED (Drawer:01):** The compatibility label default is still present.
Explicit approval to remove `#[props(default = "Drawer".to_owned())]` is required
for this breaking API change. Tests do not establish required-label compliance.

Validation: standalone rustfmt, Node syntax, JSON parse and diff whitespace checks
only; Cargo and Chrome are deliberately unrun and coordinator execution is
required. No manual device or spoken-output checks were performed. Placement,
DOM and computed-style checks are not pinned appearance evidence. Reproducible
pinned captures with viewport/theme/font/direction metadata and an executable
raster comparison are prerequisites for any visual-parity claim. Parent closure
remains with the coordinator.

Checked against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Drawer/Drawer.tsx`, `useDrawerDialogPresence.ts`, `Drawer.doc.mjs`, the Drawer spec and touch browser test, `packages/core/src/Layer/{holdEntranceInput,inputHold}.ts`, and the five Drawer template pairs.

## Implementation and regression coverage

- **Drawer:08:** A Drawer that reverses its exit beneath a newer sibling renews its native top-layer position as well as its Escape order. `tests/drawer.browser.mjs` checks required modal semantics, frontmost Escape ownership, ownership during exit, reopening beneath a newer modal, and focus return in normal sibling close order.
- **Drawer:09:** An entering Drawer follows a blocked touch through lift/cancel even if entrance has already finished, and discards its compatibility click when the browser emits a plain `MouseEvent`. The hold permits pinch zoom, keeps keyboard/AT activation available, and scopes a non-modal hold to the panel. A mouse still needs to be the last pointer or move with no button pressed. The browser test exercises panel touch panning, a live background tap, lift across the entrance boundary, compatibility click suppression, mouse movement, keyboard activation, and reduced motion.
- **Drawer:04:** Scrim dismissal now pairs down and up by primary pointer. The browser test checks both panel/scrim crossing directions, an info scrim click, and no scrim dismissal for form or required.
- **Drawer:10–19:** The five named patterns already existed and were retained. The scrim example now lets users open a required modal sibling; the widths example additionally exposes the patch-unstable full-mobile-width option.

| Showcase | Pinned template metadata |
| --- | --- |
| Basic: controlled details with Layout and DrawerHeader | `DrawerShowcase.doc.mjs` |
| Modal or non-modal (hasScrim): modal details and live-page inspector | `DrawerScrim.doc.mjs` |
| Edit form with footer actions: form purpose with pinned Cancel/Save | `DrawerForm.doc.mjs` |
| Slide in from the start edge: logical navigation | `DrawerStart.doc.mjs` |
| Width budget: pixels or any CSS length (320px, 32rem, 50%) | `DrawerWidths.doc.mjs` |

## Verification only

- **Drawer:01–03, 05–07:** No changes needed for controlled state/consumer-provided exit, logical placement, native modal/popover presentation, padding, or content retention. The SSR test checks no built-in button, modal-only `alertdialog`, width and padding lowering, and caller autofocus markup. The browser test exercises RTL end and LTR start, modal versus manual popover focus and scroll-lock state, responsive budgets through the inclusive 640px breakpoint, default Layout padding and footer pinning, and retention of caller children during exit. Keep the last-selected item rendered on close; Drawer does not cache old caller children.
- **Still open:** Run the focused SSR/browser tests against rebuilt CSS. Manually compare all five showcase patterns with their pinned templates, including RTL motion, narrow widths, and a real safe-area inset (also at zero padding). Check lone Section and Table/Divider bleed, physical touch/pen and hybrid mouse behavior (including pinch zoom), actual backdrop/page scroll and iOS scroll locking, full Tab traversal, and spoken AT behavior. Synthetic browser input is not hardware or spoken AT evidence.

## Blocked

- **Drawer:01:** A compile-time required label needs approval to remove the existing `"Drawer"` default in `src/drawer/component.rs`. Callers should already supply a descriptive name and a visible exit.
- **Drawer:08:** Native `showModal()` makes DOM siblings inert. A non-modal sibling can paint above an existing modal but cannot remain interactive there; making it interactive would require a shared hosting decision rather than nesting Drawer instances. Drawer ordering does not change other overlay families.

No Cargo builds/tests, browser runs, or stylesheet regeneration were performed for this follow-up. The migration checklist remains open.
