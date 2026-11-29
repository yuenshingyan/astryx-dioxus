# Drawer

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Drawer/Drawer.tsx`, `Drawer/useDrawerDialogPresence.ts`, `Drawer/Drawer.doc.mjs`, `docs/specs/components/Drawer/Drawer.spec.md`, and the five `Drawer*.tsx` / `Drawer*.doc.mjs` template pairs.

`Drawer` remains controlled. It uses `showModal()` by default (with native modal focus containment and a document scroll lock), or a manual popover with `has_scrim: false`. Set the presentation before opening rather than switching it in place. `DialogPurpose::Form` ignores the scrim; `Required` also consumes Escape, and uses `alertdialog` only with a scrim. Supply a descriptive `label` and a visible exit, e.g. `DrawerHeader` with `on_open_change`. A caller can still omit `label` and get the existing `"Drawer"` fallback for API compatibility; making that prop required would be a breaking change.

The 400px default and caller width budgets are capped by the viewport, with a 56px reveal at and below 640px. `experimental: DrawerExperimental { is_full_width_on_mobile: true }` overrides the budget there and is not patch-stable. The scrolling content owns its padding, reads the `--astryx-drawer-padding` theme override, and publishes the inset for Section, Table, Divider, and direct Layout composition. The bottom safe area is applied separately. Layout can pin its footer while the body scrolls.

The Drawer browser bridge retains the native host through the slide-out, latches the logical exit edge, and restores focus after release. Keep the last-selected item rendered: Drawer keeps the content region mounted but does not cache old caller children. It routes Escape to the latest presented Drawer, including while that Drawer exits. Under a coarse primary pointer it guards presses and panning on the entering panel without making the panel inert or disabling keyboard activation. The showcase adapts all five source patterns; the Basic section retains the RTL and explicit autofocus examples from the prior checkpoint.

## Remaining requirements and verification

- **Drawer:01:** Compile-time required `label` needs approval to remove the existing compatibility default. The caller is responsible for supplying a meaningful name and visible exit.
- **Drawer:08:** The local Drawer ordering does not change other overlay families. A non-modal sibling opened above an existing modal may paint above it but remains subject to the native modal's inert background. Fully interactive mixed-mode sibling stacks need a shared hosting decision; nesting drawers is not supported.
- **Drawer:02–09:** Verify in browsers: logical edges and mirrored motion, purpose-specific dismissal and real scrim gestures, modal focus confinement/scroll lock versus interactive non-modal scrolling, width at the breakpoint and safe-area sizing, Layout/Section/Table/Divider insets and footer pinning, focus return and sibling close/reopen order, reduced motion, touch/pen gesture suppression, and hybrid mouse movement. The older Basic browser check measures layout as soon as focus enters; with an entrance slide, geometry comparisons need to wait for the transition to settle.
- **Drawer:10–19:** All five named arrangements are in the showcase; browser interaction and visual comparisons with their pinned templates are still open.

No Cargo build/tests or browser runs were performed for this change.
