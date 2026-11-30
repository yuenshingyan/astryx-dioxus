# Drawer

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
