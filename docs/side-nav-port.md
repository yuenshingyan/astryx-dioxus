# SideNav checkpoint

`src/side_nav/component.rs` renders a named expanded rail with header, top content, independently scrolling items, footer, and a small-size context for footer controls. Top and footer content stay outside the scroll area. Empty top and footer regions are omitted.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `SideNav/SideNav.tsx` (`173fdf660a8e28aedb1190196b783f094ca12c8a`), its spec (`2eda2f83e3b10d2e0e97bba957f1f766fc9c7388`), and the adapted showcase (`1ef7a384c06565154f2cc351201e7a687f9f69e9`). The sample substitutes local fragment links and omits the original icons and nested groups.

At the initial checkpoint, all five Rust checks and four Chrome suites passed. Chrome checked the named landmark, 260px default width, independent item scrolling, stationary header and footer, and inherited footer sizing.

The focused SSR follow-up verifies root naming: a supplied native `aria-label` overrides the `label` prop; an omitted or unset one keeps the prop (default `Side navigation`). The root emits one `aria-label`, still forwards `aria-labelledby`, and keeps its native navigation role. The showcase now exercises native `aria-label` with the same landmark name and current-page link. The existing `tests/side_nav.browser.mjs` AX and geometry checks should be rerun against the updated showcase by the integrator. Default-label localization, remaining catalog arrangements, published raster/visual parity, and spoken output remain unverified.

## Collapse handoff

In the pinned default rail, `SideNav` publishes `SideNavCollapseContext` when collapse is enabled. Its `{isCollapsed, isCollapsible, toggle}` comes from one `Resizable` region, internal even when there is no resize handle, or caller-owned when supplied. Resize config takes precedence over conflicting collapse config; an external region owns both collapse state and eligibility, with development warnings for conflicts. The mobile render branches do not publish this rail context. The separate `SideNavFocusTargetsContext` supports focus recovery (spec AR3); it is not a state source for the heading or section.

- `SideNavHeading` needs the resolved `isCollapsed`: its expanded text and trailing controls give way to an icon-only form, or no heading when there is no icon.
- `SideNavSection` combines `isCollapsed` with explicit `isHeaderHidden` using OR. It clips the header while retaining the title reference that names the group and keeping item DOM in place.

The current Rust `SideNav` now accepts boolean/configured/controlled collapse and publishes `SideNavCollapseContext` to descendants. See `docs/side-nav-collapse-button-port.md` for the intervening implementation and focused suites. `Resizable` now provides a caller-owned `ResizableRegion`, but its public options still lack controlled collapse, initial collapse, persistence, and size/collapse callbacks. SideNav has no `resizable` prop. Resizable ownership and warnings, collapse focus and motion, nested navigation, and AppShell integration remain open.

## SideNav-closure-01 review (agent-07)

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue verification tooling, not a SideNav implementation), recovery notes, current SideNav/collapse suites, and pinned upstream `packages/core/src/SideNav/SideNav.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. No production component or CSS changes were necessary for the existing five-zone/collapse behavior.

- `tests/side_nav_closure.rs`: `five_zones_preserve_order_and_footer_icon_size_overrides` checks top/middle/bottom membership, header-before-topContent order, scroll padding flags, and inherited `sm` versus explicit `lg`. Upstream applies the small context to the footer icon row, not arbitrary promo content in `footer`.
- `default_and_false_are_fixed_while_true_supplies_an_expanded_toggle` checks all three boolean/default cases and absence of an empty footer. `controlled_collapsed_state_wins_default_and_has_button_can_hide_toggle` checks controlled true over default false, retained children, and built-in suppression.
- The showcase now supplies all five zones and an explicitly large footer icon control. `tests/side_nav.browser.mjs` compares all four stationary zones' Y coordinates before/after middle scrolling, checks movement of the middle children, checks slot placement, and asserts 260px and `['sm', 'lg']` sizing. The existing `side_nav_collapse_button` Rust/browser suites cover default-collapsed configuration, custom toggle label, uncontrolled keyboard activation, controlled callback synchronization and restored expanded width.

These Rust/browser suites are declared for coordinator execution, not run here (Cargo and Chrome prohibited). Only direct rustfmt, JavaScript syntax, JSON parsing and diff checks were run locally. DOM/geometry assertions are not appearance comparisons; no pinned appearance claim is made.

### Remaining blockers

SideNav:03 and SideNav:04 require the shared `src/resizable/use_resizable.rs` owner to supply initial/controlled collapse, callbacks and `autoSaveId` persistence, plus readable region collapse eligibility/direction for SideNav integration. Those files are outside this assignment's allowlist. Prerequisite: the Resizable owner supplies that compiled API (or approval and expanded file scope to adapt it). Duplicating state/persistence inside SideNav would change upstream ownership, which requires approval. After that handoff, SideNav still needs its resize input/configuration, region precedence warning, hidden collapsed handle, and focused behavioral tests; none is represented as implemented here.

Pinned appearance comparison is also BLOCKED: prerequisite is reproducible pinned-upstream reference captures with matching fixture/theme/font/viewport metadata and an executable raster comparison in the permitted browser harness. No captures were supplied, and this assignment prohibits starting Chrome. Manual device and spoken-output checks were not performed.
