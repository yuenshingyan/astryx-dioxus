# ContextMenuItem

`ContextMenuItem` and `ContextMenuItemProps` re-export the corresponding DropdownMenuItem APIs without a wrapper or a separate style API. The row owns `role="menuitem"` and `tabindex="-1"`; its host attributes, including a Dioxus `onmounted` listener supplied in `attributes`, stay on the action element or on its anchor via the LinkProvider contract. Use non-interactive content for all four slots. The small icon wrapper supports caller glyphs and custom elements that inherit `currentColor`.

The parent menu handles Enter and Space by dispatching a click with the keyboard modifiers. Disabled rows suppress activation. Link rows immediately call the selection callback for an ordinary click, but leave modified and middle navigation to the browser. By default the menu dismisses after selection; `has_close_on_select: false` retains it. ContextMenu reads the nearest `SizeProvider` for row density, falling back to medium without adding a `ContextMenuItem` size prop. DropdownMenu supplies its button size, as upstream does.

Compared with [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): the ContextMenu alias, component and docs; DropdownMenuItem implementation and docs; `menuItemRoles.ts`, `menuItemHover.ts`, `Item.tsx`, `focusReturn.ts`, theme tokens, and the named Basic and Showcase template docs and TSX. Both existing named patterns already use the original desktop composition and row copy; the Showcase also has the original SVG paths. The additional states and sizing demos leave those two patterns intact.

## Implementation

- **01:** Destructive art now uses `--color-icon-error`; label and description keep `--color-text-error`. The shared stylesheet still styles the DropdownMenuItem alias, with no second style API.

## Verification only (tests added, not run)

- **01 / 05:** SSR checks alias props, default variant and a single action target. The browser scenario checks both named examples, passive content, and separate destructive label, description, and semantic icon ink by overriding the theme tokens independently.
- **02 / 03 / 04:** SSR checks native enabled/disabled anchors, owned semantics and safe new-tab attributes. The browser scenario checks disabled pointer and keyboard behavior, retained in-place updates, native navigation on ordinary Enter through a LinkProvider anchor, modifiers on synthesized action clicks, and native tab creation (without the selection callback) for trusted modified and middle clicks.
- **06:** Browser coverage checks that the action and provider mount events identify their respective `role="menuitem"` roots, row host attributes, keyboard and hover focus, Tab handoff, and layout height for inherited small and large sizes with the medium default between them.

## Open and blocked

- Browser and SSR execution, visual comparison of both named templates and destructive states, assistive-technology review, and browser-specific navigation from *modified keyboard* activation remain open. The generated `assets/astryx.css` must be refreshed by the coordinator.
- Exact last-input focus-ring parity under **06** is blocked by the allowed paths: the shared hover implementation in `src/dropdown_menu/menu_item_roles.js` uses native focus heuristics and does not pass upstream's explicit last-input focus option. The browser regression checks focus movement, not ring parity.
- The enabled provider path forwards `onmounted` in the attribute list rather than through the dedicated `LinkRenderProps.onmounted` callback. The test adapter forwards the attribute list without adding a competing mount listener. If dedicated callback delivery is required, the owning file is `src/dropdown_menu/dropdown_menu_item.rs`. This also owns the choice to bypass application link rendering for disabled URLs.
