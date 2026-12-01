# Breadcrumbs checkpoint

`src/breadcrumbs/component.rs` renders one named navigation landmark and a wrapping ordered list. Native ARIA naming attributes override the default label. Its layer-scoped context supplies the separator and variant to BreadcrumbItem; items outside the trail's layer receive defaults. The item still owns automatic current-page detection.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Breadcrumbs/Breadcrumbs.tsx` (Git blob `cfb69085a437c15b5b6b4bc7308a61a63265a71f`), `BreadcrumbItem.tsx` (`4d8893673f668c19bc4eff9919708809ab17bb4e`), `Breadcrumbs.spec.md` (`8b779c985ca3d303947f49c6b6a89085bc26dfcb`), the English catalog doc, and all six catalog descriptors and templates.

At the original non-menu checkpoint, all five standard Rust checks passed. Chrome verified the landmark name, ordered list, repeated custom separators, narrow wrapping, and reactive variant and separator changes without replacing the current link. BreadcrumbItem and showcase navigation suites passed. Published screenshot parity, other browsers, and manual assistive technology were not verified. The migration checklist remains open.

## Landmark and separator follow-up

Focused SSR tests cover the pinned spec's naming precedence (FR1/ORD1):
`label` replaces the English fallback, and either native ARIA naming attribute
replaces the component label. They also verify that a custom separator node
stays inside each item's `aria-hidden` wrapper, separate from the ancestor
link and current-page text. BreadcrumbItem still owns the wrapper, first-item
hiding, and default-slash RTL mirroring. SSR verifies markup, not computed
visibility or accessible names in a browser.

The omitted label still uses the literal `Breadcrumb`, not the provider's
`@astryx.breadcrumbs.label` message. Callers can supply localized text via
`label`. This follow-up does not change the public API, CSS, or ownership, and
adds no overflow behavior. Browser and assistive-technology checks were not
rerun; the checklist remains open.

## Checklist follow-up

**Implemented (Breadcrumbs:04, :07):** Adapted saved work from `625288a` to
use the existing public `DropdownMenuOption` data API directly. A crumb with
`menu` renders a link-styled button with a decorative chevron and can still
be marked `aria-current="page"`. The menu takes precedence over `href` and
`on_click`. Shared `DropdownMenu` owns anchoring, keyboard handling, focus,
and disclosure state; it wraps arrow navigation within the menu, unlike the
pinned crumb implementation. Row density follows the trail variant. A
separate compound API is not needed for this assignment. The Menu item example
shows Home / Teams / Overview with Design, Engineering, and Data destination
links and the pinned divider.

**Verification-only (Breadcrumbs:01–:03, :05–:06, :08–:10):** The trail
already provided both variants, arbitrary decorative separators, slash RTL
mirroring, landmark naming, and current-page semantics. The showcase already
had the linked trail, separator options, five-level path, variant comparison,
and icon trail (local illustrations). No trail behavior was replaced; headings
now use the catalog names, the variants have visible captions, and the trails
have distinct landmark labels.

**Verification pending:** SSR checks the trigger, current-page marker, menu
association, divider, and destination markup. The browser suite is extended
for distinct names, computed RTL mirroring and variant typography, five-level
wrapping, Enter/Space/ArrowDown opening, Escape and focus restoration, and
keyboard activation of a destination. Only Rust formatting, JavaScript syntax,
and Git whitespace checks were run for this follow-up. Rust builds/tests,
browser execution, and stylesheet regeneration are deferred to the coordinator.
Published screenshot parity, other browsers, and manual assistive-technology
verification remain open.

**Implementation blockers:** None. No shared file changes are needed beyond the
coordinator regenerating `assets/astryx.css` from the component CSS.

```sh
cargo test --locked --test breadcrumbs
SHOWCASE_URL=http://127.0.0.1:8138 node tests/breadcrumbs.browser.mjs
```
