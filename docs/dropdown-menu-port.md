# Dropdown Menu

## Original anchored checkpoint

`src/dropdown_menu/component.rs` composes the existing Button and menu rows with a native auto popover. The trigger names the menu and reflects its expanded state. The controller handles initial focus, arrow navigation, Home/End, single-character typeahead, activation, and Tab exit. The browser supplies native Escape and light dismissal. The Actions showcase displays the selected action without performing it. Duplicate is disabled to demonstrate a row that can receive focus without activating.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `DropdownMenu/DropdownMenu.tsx` (`9607edd074b5ab4bcc89d1b9f7a3fffd21e21bb6`), its spec (`ab1b071fb336a13a836c541e40af7041da9c37c1`), and the Actions template (`e8c8b3f16d4cee84e9465524a3c345ce68c4eae9`).

The CSS bundle check, all five Rust checks, and the Dropdown Menu, Dropdown Menu Item, Context Menu, and showcase-navigation Chrome suites passed. The focused suite verified below-trigger placement, accessible naming and expanded state, keyboard opening and selection, disabled-row focus without activation, Escape focus return, and Tab exit. Checkbox and radio rows were not tested inside this popup. Controlled open state, custom triggers, submenus, links, touch-sheet presentation, positioning fallbacks, and visual parity remain open. The checklist remains open.

## Compound divider follow-up

The Actions showcase now uses a compound `DropdownMenuDivider` before Delete. It doubles as the [divider host-input fixture](dropdown-menu-divider-port.md): `node tests/dropdown_menu.browser.mjs` checks the native mount target, caller spacing override, click delivery without selecting a row or closing the menu, and arrow navigation in both directions across the separator. The script passed syntax checking; the browser assertions await the integrator. The separate MenuSeparator fixture still covers default spacing. This is not a full port of the pinned data-mode Actions template.

The follow-up below adds typed pointer-data input to DropdownMenu only; ContextMenu and BreadcrumbItem are outside this checkpoint.

## DropdownMenu follow-up

Compared the pinned [`DropdownMenu.tsx`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/DropdownMenu/DropdownMenu.tsx), English API docs, `useAdaptivePresentation`, `useMenuPress` and `menuPressGesture`, and all seven templates in the pinned `DropdownMenu/` block directory. The legacy `label`, `trigger_*`, and compound APIs remain. The new `items` renderer uses the existing item, divider, group, and submenu components; native destination rows retain their link provider and safety handling. A custom trigger spreads `DropdownMenuTriggerProps::attributes()` onto its control (`attributes: props.attributes()` on Button or IconButton); its ID scopes the delegated press, click, and keyboard behavior without replacing caller callbacks.

The browser controller owns manual top-layer surfaces and synchronizes controlled state from props, requesting a change instead of toggling the DOM for a controlled gesture. An initially open menu does not focus itself. Later keyboard and prop-driven opens focus the first enabled row (ArrowUp uses the last); pointer opens focus the menu until the held pointer highlights a row. With slots or a sheet, the controller manages the dialog Tab cycle and makes background siblings inert once focus enters; an initially open dialog defers inertness so it can preserve the existing focus. The sheet and phone drill-in reuse data rows instead of introducing a second row API.

### Remaining parity and verification

- **01, 12, 13, 15:** Adaptive uses the default compact-width/coarse-pointer query, not the upstream theme-defined compact breakpoint. The named adaptive example chooses sheet versus popover with its own compact-touch query, like the pinned example. The local sheet does not adopt upstream `MenuBottomSheet` chrome, motion, or the separate visible title. The anchored press model has the 150 ms scroll delay, 10 px handoff, and explicit 500 ms hold/300 ms settle, but does not implement the upstream input hold during entrance or held-pointer edge autoscroll. Verify real finger/pen scrolling, handoff, release, and Back navigation.
- **02, 06:** Verify both writing directions, all 12 placement/alignment combinations near viewport edges, trigger-width minimums, length/intrinsic/CSS-wide widths and the 300 px and raised height limits. The port relies on native popover and CSS anchor positioning instead of upstream Layer's positioning fallback.
- **03, 04, 05, 10:** Verify Button and caller-rendered IconButton/chip/avatar/list-row triggers, chevron geometry, accepted and rejected controlled transitions, initial-open focus, and modal Tab/Shift+Tab and dismissal. The pinned implementation omits the chevron for icon-only buttons; this port honors the requested `has_chevron` in the built-in icon-only case. Custom controls own their visuals.
- **07, 08, 09, 11, 13, 20:** Verify reordering keyed data, nested groups and selectable compound rows, disabled and retained actions, modified and middle-click links, mouse drag/highlight/release, dismissal click suppression, and hover/Right/Left/Escape across nested levels. Verify menu and dialog announcements with assistive technology.
- **14–20:** Compare rendered templates against the pin in light and dark, including RTL and narrow touch layouts. The showcase uses local icon artwork and the requested initially open preview state rather than changing the API default (the pinned `DropdownMenuShowcase.tsx` itself does not set initial visibility).

The new changes were not compiled or exercised in a browser in this worktree; the earlier checkpoint results above do not attest to this follow-up.
