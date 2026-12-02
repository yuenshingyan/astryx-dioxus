# ContextMenuItem

`ContextMenuItem` and `ContextMenuItemProps` re-export the corresponding DropdownMenuItem APIs without a wrapper or a separate style API. The row owns `role="menuitem"` and `tabindex="-1"`; its host attributes, including a Dioxus `onmounted` listener supplied in `attributes`, stay on the action element or on its anchor via the LinkProvider contract. Use non-interactive content for all four slots. The small icon wrapper supports caller glyphs and custom elements that inherit `currentColor`.

The parent menu handles Enter and Space by dispatching a click with the keyboard modifiers. Disabled rows suppress activation. Link rows immediately call the selection callback for an ordinary click, but leave modified and middle navigation to the browser. By default the menu dismisses after selection; `has_close_on_select: false` retains it. ContextMenu reads the nearest `SizeProvider` for row density, falling back to medium without adding a `ContextMenuItem` size prop. DropdownMenu supplies its button size, as upstream does.

Compared with [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): the ContextMenu alias, component and docs; DropdownMenuItem implementation and docs; `menuItemRoles.ts`, `menuItemHover.ts`, `Item.tsx`, `focusReturn.ts`, theme tokens, and the named Basic and Showcase template docs and TSX. Both existing named patterns already use the original desktop composition and row copy; the Showcase also has the original SVG paths. The additional states and sizing demos leave those two patterns intact.

## Implementation

- **01:** Destructive art now uses `--color-icon-error`; label and description keep `--color-text-error`. The shared stylesheet still styles the DropdownMenuItem alias, with no second style API.

## Verification (suite execution deferred to the coordinator)

- **01 / 05:** SSR checks alias props, default variant and a single action target. The browser scenario checks both named examples, passive content, and separate destructive label, description, and semantic icon ink by overriding the theme tokens independently.
- **02 / 03 / 04:** SSR checks native enabled/disabled anchors, owned semantics and safe new-tab attributes. The browser scenario checks disabled pointer and keyboard behavior, retained in-place updates, native navigation on ordinary Enter through a LinkProvider anchor, modifiers on synthesized action clicks, and native tab creation (without the selection callback) for trusted modified and middle clicks.
- **06:** Browser coverage checks that the action and provider mount events identify their respective `role="menuitem"` roots, row host attributes, keyboard and hover focus, Tab handoff, and layout height for inherited small and large sizes with the medium default between them.

## Closure 01 evidence and pinned paint reference

The saved queue record at `f8e2af30` points to `97e8c639`, already integrated here along with `4841fd38`. The recovery notes list no further saved patch for this item. The pinned `ContextMenu/index.ts` and `ContextMenuItem.spec.md` confirm the alias, and `DropdownMenuItem.tsx` and `menuItemRoles.ts` own the reviewed behavior. No reusable component or stylesheet changed in this closure.

- The Rust alias test now compares the component function-item `TypeId`s; a wrapper with the same props would fail. The existing shared-props and rendered default assertions are unchanged.
- The browser test now checks that the callback still sees an empty URL fragment for ordinary primary-pointer, Enter, and Space selection, then the same tab reaches the destination fragment and the menu closes. Existing tests still compare the modifier payloads and check real new-tab navigation without the callback for trusted modified and middle pointer clicks.
- The browser test compares rendered Chrome screenshot pixels for the destructive label and icon against solid ink samples from upstream's checked-in `Core/ContextMenuItem → States` captures in both Neutral schemes. The story has no destructive description; the test checks the port's description against the reference label ink because pinned `DropdownMenuItem.tsx` assigns both slots `--color-text-error`. This checks foreground paint, not glyph shape, layout, or full named-example parity. The existing distinct CSS token overrides separately test text/icon token wiring. The browser captures the visible viewport at 3× device scale and crops each slot in viewport coordinates so the open, fixed-position popover is sampled without scrolling or recapturing the document.

The samples are from `.github/visual-baseline/shots/core-contextmenuitem--states__neutral-{light,dark}.png` at the pinned revision, with zero-based coordinates from the image's top-left (label `(97, 177)`, icon `(59, 176)`). To reproduce, download the raw PNGs at that path and revision, verify the Git blob with `git hash-object`, and read the RGB at the two coordinates with a lossless PNG decoder. The suite embeds only the extracted reference samples, so its screenshot comparison runs offline.

| Neutral capture | Git blob | Label RGB | Icon RGB |
| --- | --- | --- | --- |
| Light | `7b4d38075a85bab53153416f7d1a59f9f81621c4` | `192, 38, 44` | `192, 38, 44` |
| Dark | `805a1fe6c62fd488bc0b7370d79c0638e1d2f38e` | `255, 174, 167` | `255, 174, 167` |

## Closure 05 evidence

The queue snapshot at `f8e2af30` records the mount-listener fix at `97e8c639`; the latter is already integrated. No new recovery patch was needed, and no reusable component or stylesheet changed.

- **05:** `passive_rich_slots_do_not_create_another_focus_target` checks SSR output for caller-supplied rich label, description, custom SVG path and `<kbd>`, with only the owned menuitem tab stop. The browser checks the slot placement, named Showcase's custom Edit SVG, the States example's semantic decorative SVG, and the absence of nested focusable controls across all three examples.
- **06:** `context_menu_item.browser.mjs` checks mount delivery to the DIV/anchor roots, host attributes on both, wrapping arrows, Home/End, disabled-row keyboard focus, mouse hover focus, Tab handoff and Escape focus return. The density examples check inherited `sm`/`lg` and the unprovided `md` fallback on identical rows, including the block paddings from the pinned source (`--spacing-1`, `--spacing-1-5`, `--spacing-2`) and increasing rendered heights.
- **06 paint comparison:** The same viewport screenshots used for destructive ink now also compare the keyboard-open Copy row's painted inset outline to the pinned States Edit row. The outline sample at `(44, 70)` in the same hashed Neutral PNGs is RGB `(27, 27, 27)` for light and `(241, 241, 241)` for dark. The browser checks `:focus-visible` and at least three matching opaque pixels in a thin strip one CSS pixel inside the row's left edge, midway down the straight part. This compares outline paint only, not whole-row geometry or hover input-modality parity.

## Still open

- Full visual comparison of both named templates, assistive-technology review, and browser-specific navigation from *modified keyboard* activation remain unverified. No manual device or spoken-output checks were performed.
- Exact last-input hover focus-ring parity under **06** still requires approval to edit the shared owner, `src/dropdown_menu/menu_item_roles.js`, and wire upstream-equivalent modality tracking and the focus-visible option there. The current helper leaves that decision to browser heuristics; the suite checks hover focus movement and keyboard-open outline paint, not hover-ring parity.
- The enabled provider path forwards `onmounted` in the attribute list rather than through the dedicated `LinkRenderProps.onmounted` callback. The test adapter forwards the attribute list without adding a competing mount listener. If dedicated callback delivery is required, the owning file is `src/dropdown_menu/dropdown_menu_item.rs`. This also owns the choice to bypass application link rendering for disabled URLs.
