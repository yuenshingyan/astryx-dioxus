# BreadcrumbItem checkpoint

`src/breadcrumbs/breadcrumb_item.rs` ports the non-menu forms: native list item with an anchor, button, or plain label; an explicitly current item is a noninteractive label with `aria-current="page"`. In a native ordered list, the last eligible item receives the automatic current-page marker unless an explicit current item exists. The browser controller updates that marker when siblings change and disconnects on unmount. The default slash separator is decorative, hidden for the first item, and mirrored in RTL.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Breadcrumbs/BreadcrumbItem.tsx` (Git blob `4d8893673f668c19bc4eff9919708809ab17bb4e`), the item spec, and both catalog templates. The examples use the public [Breadcrumbs](breadcrumbs-port.md) parent and a local home illustration. Menu triggers and AppShell drawer integration remain pending. The checklist stays open.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified both arrangements, keyboard activation, explicit and dynamic automatic current-page markers, and RTL separators. Token and showcase navigation regression suites passed. Published screenshot parity, other browsers, and manual assistive technology were not verified.

```sh
SHOWCASE_URL=http://127.0.0.1:8137 node tests/breadcrumb_item.browser.mjs
```

## Separator follow-up

The pinned `BreadcrumbSeparator` treats an explicit bare `/` like the default
slash. `tests/breadcrumb_item.rs` now verifies that literal and interpolated
slash text use the existing RTL mirror class inside the `aria-hidden` wrapper,
while a custom element containing `/` is left alone. This is SSR markup
coverage, not new browser, visual, or assistive-technology evidence.

## Non-menu implementation and showcase follow-up

Hash-checked against the pinned Git tree (all hashes are Git blobs):

| Input | Blob |
| --- | --- |
| `BreadcrumbItem.tsx` | `4d8893673f668c19bc4eff9919708809ab17bb4e` |
| `BreadcrumbItem.spec.md` | `9d06dc5794e6ab146f06810f993b566803b67f1f` |
| `BreadcrumbItem.doc.mjs` | `67796468f119207d512a4b0fad3cf49f837e765f` |
| `BreadcrumbItemBasic.tsx` / `.doc.mjs` | `effdf02756ae08c26ea947d6bc0b348d5c044fde` / `8a6708ad5d497bad4753da53fcbc87b41c62d1a7` |
| `BreadcrumbItemShowcase.tsx` / `.doc.mjs` | `0ce78b6ff71c57cfc30e540ec7f9403ad6a48e10` / `438838e006a52e9c801cd8e172849dc63d3160e8` |

- **FR1–FR4, FR9 (non-menu):** The destination branch now delegates URL policy, native anchor rendering and router handoff to the shared Link helper. Action and link padding follows the logical block axis. The mounted auto-current fallback checks only the trail's direct crumbs and their content roots, follows changes to forwarded router root classes/current state, doesn't remove a different `aria-current` value set by a router, and never falls back to marking the `<li>`. Renderers must forward the supplied attributes to their link root. Explicit current is still a noninteractive span at first render; omitted `is_current` still needs the browser fallback.
- **Basic and Showcase:** Basic retains the linked Home / Settings and explicit Profile. Showcase uses the pinned outer gap 4, per-caption gap 1, supporting secondary captions, and the small Heroicons Home outline. Its four trails are icon, current page, supporting variant, and action-only. The source TSX does **not** include a custom link row, even though its descriptor mentions custom link support. The observable action result and custom-router auto-current fixture are separate demo/test aids, not pinned content. The showcase uses a distinct landmark name for Basic because the examples share one page.

### Integrator verification

Run the existing `tests/breadcrumb_item.browser.mjs` and `tests/breadcrumbs.browser.mjs` against the integrated showcase. The updated item suite checks four captioned trails, small decorative icon, logical padding in vertical writing, action keyboard activation, omitted/current/excluded transitions on the actual custom link root, current-value preservation, and the RTL separator. Also compare the rendered Basic and four Showcase rows with the pinned templates (spacing, typography, colors, icon, wrapping and focus outline). Inspect accessibility names and list semantics, exactly one explicit/automatic page marker on its content owner, opt-out, decorative separators, keyboard Tab/Enter/Space and real router activation. Check that observer cleanup on unmount does not retain a marker or affect other trails. Browser, visual comparison, cross-engine and manual assistive-technology checks were not run for this follow-up.

### Open gates

- **BreadcrumbItem:01 (menu portion), :04–:05 / FR5–FR10 (menu portions):** Blocked on the shared More Menu trigger and row-sizing decision. `src/dropdown_menu/component.rs` already accepts custom triggers and both data-driven and composed rows, but derives row size from the button configuration (`trigger_size` for a custom trigger); this is not a separate `sm`/`md`/`lg` menu-row contract. Resolve the shared API in `src/dropdown_menu/component.rs` with the More Menu owner (`src/more_menu/mod.rs`). A new breadcrumb-specific public menu input type also needs a re-export from `src/lib.rs`. These files are outside agent-08's assignment and were not changed.
- The saved sibling-menu commit `625288a` is not in this baseline. It uses the custom trigger and data/compound APIs but uses `trigger_size` for variant-derived density and has no `menu_size` override. It was not reapplied: do not add a separate breadcrumb menu or use trigger sizing as a substitute for the pending shared decision. After that decision, verify menu precedence over `href`/`on_click`, current and non-current trigger naming/expanded/controls, default and override row sizes, Enter/Space/ArrowDown opening with first-row focus, and Escape dismissal with focus return.
- **FR11:** AppShell currently has desktop layout and caller-controlled mobile state, but not the drawer-scoped activation helper. Integrate via the AppShell owner when available and verify callback-before-close, modified and cancelled link clicks, explicit vs. automatic current and out-of-drawer behavior.
- **FR3/AR2/PR2, OQ2:** Whether to keep omitted-prop auto-detection and which render-time, trail-aware mechanism should replace the DOM fallback is an API/ownership decision. Until then, SSR-critical trails should use explicit `is_current`; this follow-up does not claim initial-render auto-current parity or support for custom roots that ignore forwarding.

## BreadcrumbItem-closure-01 review

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast
verification changes only), recovery notes, and current production code. Retrieved
`BreadcrumbItem.tsx` and `BreadcrumbItem.spec.md` directly from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`; their Git blob hashes match the
recorded `4d8893673f668c19bc4eff9919708809ab17bb4e` and
`9d06dc5794e6ab146f06810f993b566803b67f1f`.

The current baseline does contain the data-array menu branch (unlike the earlier
non-menu checkpoint above). It suppresses href/on_click and the link renderer;
explicit current menus retain the page marker. No production code was changed.
`tests/breadcrumb_item_closure.rs` adds explicit current/false/omitted markup
assertions and data-menu precedence tests for current and non-current crumbs,
including rich label/start icon/chevron order. `tests/breadcrumb_item.browser.mjs`
now compares the existing Teams trigger's native role, name, collapsed state,
decorative chevron, and controlled menu labelling. Existing browser suites cover
mounted auto-current transitions, link/action activation, and menu keyboard focus.
These are behavioral assertions, not appearance comparisons.

**BLOCKED — composed menu:** the public input is still
`Option<Vec<DropdownMenuOption>>`, not data-or-composed content. Completion needs
the shared More Menu trigger and independent menu-row sizing decision, followed
by approval for the public breadcrumb input/re-export adaptation (including
`src/lib.rs` outside this assignment). Existing `trigger_size` use is not evidence
of a separate menu-size contract. No competing local menu API was added.

**BLOCKED — pinned appearance:** reproducible reference captures from the pinned
revision with recorded theme, fonts, viewport, and browser settings, and an
executable image comparison against matching Rust captures are required. DOM
assertions do not prove visual parity; no placeholder baseline was added.

Local checks: direct rustfmt, Node syntax check, evidence JSON parsing, and Git
whitespace check. Cargo, Chrome, other browsers, manual devices and spoken output
were not run. Declared coordinator suites: Rust `breadcrumb_item`,
`breadcrumb_item_closure`, `breadcrumbs`; browser `breadcrumb_item`, `breadcrumbs`.
Parent closure remains coordinator-owned.

## BreadcrumbItem-closure-05 review

Reviewed the saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier changes only) and `docs/queue-recovery.md`. Re-fetched
BreadcrumbItem source/spec and both catalog TSX/descriptor pairs directly from
`meta/astryx` revision `476a3153417dbf75c565f7df05b0784e94ddd59e`;
their Git blob hashes match the table above. Inspected the current item, shared
DropdownMenu implementation, showcase, and existing focused tests. No production
or showcase change was necessary.

- **BreadcrumbItem:05 — partially covered, BLOCKED:** the existing executable
  `breadcrumbs` browser suite opens the actual Teams breadcrumb menu separately
  with Enter, Space, and ArrowDown, asserts first-row focus and expanded state,
  then dismisses with Escape and asserts collapsed state and trigger focus.
  This suite was not run locally. The item has no `menu_size` input; its
  variant-derived `ButtonSize` is passed as `trigger_size`. This is not the
  required independent `sm`/`md`/`lg` row-size contract. Prerequisite: a shared
  More Menu/DropdownMenu trigger and independent row-sizing API decision and
  implementation by their owners, with approval for any public API/re-export
  adaptation outside this assignment. No breadcrumb-local substitute was added.
- **BreadcrumbItem:06 — behavior present:** `breadcrumb_item` browser assertions
  compare Basic's exact Home `/`, Settings `/settings`, and static Profile
  `SPAN` with `aria-current="page"` against the pinned template.
- **BreadcrumbItem:07 — behavior present:** extended `breadcrumb_item` browser
  assertions compare all four caption/ordered-label arrays, and now every row's
  element kind, exact href, current marker, single-current count, and parent
  variant. Existing assertions check the small decorative icon and actual
  Enter/Space action callbacks. Custom link support belongs to metadata, not a
  fifth pinned row; the router fixture remains separate.

**BLOCKED — :06/:07 pinned appearance:** no reproducible reference captures are
available for Basic and the four Showcase trails. Required prerequisite: captures
from the pinned revision with theme, fonts, viewport and browser settings
recorded, and an executable image comparison consuming matching Rust captures.
DOM and semantic assertions above are not visual parity. No placeholder capture
or comparison was committed. Live comparison remains pending.

Local checks: Node syntax, evidence JSON parsing, upstream blob hash comparison,
and Git whitespace. Cargo and Chrome/browser execution were not run, as directed;
no manual device or spoken-output checks are claimed. Coordinator suites: Rust
`breadcrumb_item`, `breadcrumb_item_closure`, `breadcrumbs`; browser
`breadcrumb_item`, `breadcrumbs`. Parent closure remains coordinator-owned.

### Agent-08 verification only

- **BreadcrumbItem:01 (non-menu), :02–:03:** The baseline includes native link, action, and plain/current branches, mounted last-item detection with explicit opt-out, label/icon content, and per-item `render_link` precedence over LinkProvider for non-current links. Existing SSR and browser tests cover those branches. `tests/breadcrumb_item.browser.mjs` now also checks keyboard activation of the forwarded custom anchor, Space activation of an action, and the decorative icon's ARIA attribute.
- **BreadcrumbItem:06–:07:** Compared `examples/showcase/breadcrumb_item.rs` with both hash-checked TSX templates and descriptors. Both arrangements already exist. Basic has Home and Settings links and explicit Profile; the four captioned trails match the pinned composition. Custom link support is described in Showcase metadata, but is not a row in that TSX. The browser suite now asserts the Basic links and plain current location. Live comparison and browser execution remain pending; the checklist stays open.
