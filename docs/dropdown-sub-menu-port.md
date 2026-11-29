# Dropdown Menu Submenu

The Item-based trigger accepts host attributes and exposes the row via Dioxus `onmounted`. `menu_data_test_id` targets the inner menu, not the trigger or dialog frame. The row's opening keys and disabled click are handled before delegated caller events. A decorative spinner can replace the caret without preventing an enabled row from opening.

The submenu controller is shared by DropdownMenu and ContextMenu. It snapshots `(pointer: coarse)` when the root opens for adaptive branches, keeps hover open/close timers separate, and restores focus on Back, Escape, or the logical reverse arrow. Flyouts use logical CSS anchor positioning and a viewport-capped minimum size; drill-in keeps the caller's nodes mounted and hides the previous rows. A drilled-in view names Back from the preceding row or root trigger. DropdownMenu's existing nested `items` path uses the same submenu component as compound rows. ContextMenu supports compound branches but omits their header/footer slots.

In DropdownMenu, a submenu header or footer wraps its rows in a named dialog with independent region controls and a wrapping Tab sequence. Pointer leave defers closure while focus is in the dialog. Submenu visibility changes are relayed to `on_open_change` independently of root visibility.

Pinned Meta Astryx commit: `476a3153417dbf75c565f7df05b0784e94ddd59e`. Verified Git blobs: `DropdownMenuSubMenu.tsx` (`e303c2585051b5d1adda0e521203b3f48aa72efd`), its spec (`70d76c0c03e26042f4b43633026e6e38950e3623`), and the `DropdownMenuWithSubmenu.tsx` template (`421e3eaad80e3f45e3d674ce6747dd453f5c7988`). The showcase retains the Actions / Move to arrangement and reports the selected action; it omits the upstream decorative row icons.

The earlier desktop checkpoint verified the accessible flyout name, LTR/RTL arrow behavior, Escape focus return, and selection closing both menus in Chrome. That evidence does not cover this follow-up. Remaining:

- ContextMenu has no data-mode API, so its upstream nested `items` path is not exposed; the existing DropdownMenu data API is unchanged.
- The dialog frame wraps its own menu, but is still a DOM descendant of the containing list rather than mounted in an upstream-style sibling surface host. Accessibility-tree exposure and nested modality need validation. The hover controller uses delay across the trigger-to-panel gap, not upstream's geometry-based safe triangle for diagonal travel through siblings.
- Verify hover delay overrides, viewport caps and edge flips, coarse-pointer snapshot and touch activation, mixed multi-level drill-in/flyout and selectable rows, dialog Tab wrapping and pointer/focus exit, and callback/host-attribute delivery. Browser, screen-reader, visual and Cargo checks were not run for this change. The checklist stays open.
