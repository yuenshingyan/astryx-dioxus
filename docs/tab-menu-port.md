# Tab Menu: navigation checkpoint

`src/tab_list/tab_menu.rs` adds a menu button to a navigation TabList. It uses the surrounding list's controlled value and change callback. When a menu option is selected, its label appears on the trigger. The popup uses radio menu items and shares the existing Popover and menu keyboard controllers.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TabList/TabMenu.tsx` (`f83985b30aef1811bd8344aa54e2601644d67c5e`), its spec (`4bc04d75d6d4025c7be8fac4f6973c1f3c2f8617`), and the showcase (`c8824c30fa56c76878db267059ea48078e4c61f6`). The showcase retains Overview, Activity, and the three menu options, and adds a following button to verify Tab exit.

The original checkpoint passed five Rust checks and five Chrome suites. The focused Chrome suite checked the selected trigger label, accessible menu name, radio state, keyboard selection, Escape focus return, and Tab exit.

The FR4 follow-up restores the visible presentational heading and a decorative check on the selected radio option. The option's explicit name also gives the existing menu typeahead a plain-text label, independent of decorative icon content. SSR tests cover the disclosure relationship, selected and fallback trigger labels, heading, radio names and states, and the hidden check decoration. The extended browser regression covers typeahead past a decorative glyph and Home navigation past the heading, but was not run for this follow-up. The markup checks do not establish visual or spoken parity.

## TabMenu-closure-01

Reviewed the pinned `TabMenu.tsx`, `TabMenu.doc.mjs`, `TabList.test.tsx`, and both CLI recipes. The API documents required `label` and `TabMenuOption[]` with no independent finite visual variants. The fallback and selected trigger text, heading, radio states, and TabList-owned selection were already implemented.

The baseline at `f8e2af30` did not include the previous TabMenu queue patch. Recovered the trigger forwarding and Basic example from `bb3bd08c` through `9f8bbecc`. The saved queue result (`9408f8b9`) recorded passing focused Rust tests and a failing TabMenu browser suite. The browser test now waits for both the trigger and popup before discovery and focuses Activity before its synthetic click so TabList can move the roving tab stop as it would on a pointer activation.

- `tests/tab_menu.rs` covers the fallback and selected labels, heading, protected button/disclosure semantics, and trigger-only host ARIA and data attributes.
- `tests/tab_menu.browser.mjs` checks click composition and trigger-only drag/drop, actual popup visibility and disclosure state, radio names and selection, focus handling, and the two pinned recipe flows. Basic starts on Overview with Settings and Billing behind the final More button. Tab Menu starts with Settings as the trigger label and updates to Integrations on selection.
- **Blocked — caller ID (`TabMenu:02`):** The shared `src/popover/use_popover.js` controller looks up only `${popupId}-trigger`. Forwarding a different ID would break anchoring, opening, dismissal, and focus return. The prerequisite is coordinator authorization to update the shared controller to find the real trigger independently of its caller-owned ID (or an equivalent shared anchor API). `33709d63` contains a prior shared-file approach, not applied here.
- **Blocked — pinned appearance:** The recipe assertions establish behavior, not paint. No pinned visual references for the two recipes were available. The prerequisite is reproducible captures of `TabMenuBasic` and `TabMenuShowcase` rendered at `476a3153417dbf75c565f7df05b0784e94ddd59e` in closed and open states (with the capture environment recorded), followed by a raster comparison against the Rust showcase in that environment.

Cargo and Chrome checks are delegated to the coordinator. No manual device or spoken-output checks were performed. The shared menu still lacks an option roving tab stop; panel-mode integration and touch press-drag selection remain outside this assignment. The checklist is unchanged.
