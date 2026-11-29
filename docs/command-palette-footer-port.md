# CommandPaletteFooter checkpoint

`src/command_palette/command_palette_footer.rs` renders a wrapping row of keyboard hints using the existing Kbd component. The default hints are Up/Down to navigate, Enter to select, and Escape to close. Callers can localize the hint labels or replace the hints with custom children. The footer adds no role, focus stop, or keyboard handling.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `CommandPalette/CommandPaletteFooter.tsx` (`1baab7185573326527fc382e9000b5903f9987f5`), its spec (`8273ed6bb1d6048c4b96e835eb00e1ce9fcc8312`), the parent `CommandPalette.tsx`, and both catalog templates.

## Verification-only checklist items

- **01 — Content alternatives.** No footer variant or size enum. The existing default uses Kbd for Up, Down, Enter, and Esc; custom children replace all hints. The standalone SSR tests cover key names and order, caller-localized labels, and replacement content.
- **02 — Parent slot and layout.** The parent already renders the footer below results or empty content, inside the divided, zero-padding `LayoutFooter` band used upstream. Omit `footer` for default guidance; supply it to replace, not append. CSS `class` and inline `style` cover the `xstyle` layout use case without a StyleX runtime. The composed SSR tests cover the omitted slot and a styled replacement.
- **03 — Basic (`CommandPaletteFooterBasic.doc.mjs`).** The existing inline example supplies a footer without children, as in the pinned template, and shows the navigation hints below New File, Open Recent, and Save All.
- **04 — Custom tip (`CommandPaletteFooterShowcase.doc.mjs`).** The existing inline example replaces the hints with the pinned supporting-text tip below the same three commands. The tip is illustrative and does not register a shortcut.

The browser test covers the omitted-slot default, both composed examples, and narrow LTR and RTL wrapping. The SSR and browser tests were not run in this worktree; the checklist stays open pending coordinator verification and visual and manual assistive-technology comparison.

## Blocked items

None within this assignment. Automatic translation-provider lookup is outside the assigned checklist rows; the existing label props remain available.
