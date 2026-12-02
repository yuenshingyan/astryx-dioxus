# CommandPaletteFooter checkpoint

`src/command_palette/command_palette_footer.rs` renders a wrapping row of keyboard hints using the existing Kbd component. The default hints are Up/Down to navigate, Enter to select, and Escape to close. Callers can localize the hint labels or replace the hints with custom children. The footer adds no role, focus stop, or keyboard handling.

Source reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/CommandPalette/{CommandPaletteFooter.tsx,CommandPaletteFooter.doc.mjs,CommandPalette.tsx}` and `packages/cli/assets/templates/blocks/components/CommandPaletteFooter/CommandPaletteFooter{Basic,Showcase}.{tsx,doc.mjs}`. The saved base at `f8e2af30` already includes the composed showcase and footer tests; its tip commit changes Stack Toast verification only.

## Verification-only checklist items

- **01 — Content alternatives.** No footer variant or size enum. The existing default uses Kbd for Up, Down, Enter, and Esc; custom children replace all hints. The standalone SSR tests cover key names and order, caller-localized labels, and replacement content.
- **02 — Parent slot and layout.** The parent already renders the footer below results or empty content, inside the divided, zero-padding `LayoutFooter` band used upstream. Omit `footer` for default guidance; supply it to replace, not append. CSS `class` and inline `style` cover the `xstyle` layout use case without a StyleX runtime. The composed SSR tests cover the omitted slot and a styled replacement.
- **03 — Basic (`CommandPaletteFooterBasic.doc.mjs`).** The existing inline example supplies a footer without children, as in the pinned template, and shows the navigation hints below New File, Open Recent, and Save All.
- **04 — Custom tip (`CommandPaletteFooterShowcase.doc.mjs`).** The existing inline example replaces the hints with the pinned supporting-text tip below the same three commands. The tip is illustrative and does not register a shortcut.

The browser suite asserts each hint's label and associated Kbd names, both catalog titles and command lists, the custom tip's supporting/secondary text treatment, and the divided zero-padding band. It retains the narrow LTR and RTL wrapping checks. The SSR suite also asserts the styled replacement is below the empty-bootstrap message and renders only once. Neither suite was run in this worktree; execution is deferred to the coordinator.

## Blocked items

Pinned appearance comparison needs reproducible reference captures of both unmodified upstream recipes from `476a3153417dbf75c565f7df05b0784e94ddd59e`, with the Chrome build, platform, font, theme, viewport and device scale recorded so the same conditions can be used for a raster comparison. No such captures were found in the saved/current tree. The live catalog is not a commit-pinned reference; the DOM and computed-padding assertions are not raster evidence.
