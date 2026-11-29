# ScrollableArea checkpoint

`src/scrollable_area/` renders one named native viewport and one observed normal-flow content box. Logical axis selection follows the viewport's writing mode. The viewport enters the tab order only while a requested axis overflows; when focused content starts fitting, it retains focus until blur. Fitting areas clip by default without establishing a sticky scroll boundary. The content publishes its own logical insets, while full bleed consumes inherited insets at the viewport.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `ScrollableArea.tsx` (Git blob `93e7cf40c0af87ebce68364f38fa4b6f974df5ae`), `useScrollableArea.ts` (`2cfcb802aecb1935e6515e63b7ed8248adabd5cf`), and the six catalog templates. The showcase adapts all six arrangements with simplified file content and native CSS sticky headers. The browser hook is internal to this port; standalone hook consumers and the upstream scroll-owner registry are not implemented.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified overflow and edge flags, RTL and vertical writing-mode mapping, sticky containment CSS, overscroll policy CSS, and focus retention on overflow loss. LayoutContent, StackItem, and showcase navigation regression suites passed. Actual gesture chaining, sticky positioning during scroll, other browsers, published screenshots, and manual assistive technology remain unverified. The migration checklist stays open.

## Scroll-state styling follow-up

Following FR4 in the pinned `ScrollableArea.spec.md`, only the viewport opts into `container-type: scroll-state`, behind the same `@supports` condition as `ScrollableArea.tsx`. This lets supporting browsers use descendant scroll-state queries without making them a dependency of native scrolling. Hook-owned edge state, overflow rules, keyboard focus, and existing full-bleed behavior are unchanged.

`cargo test --locked --test scrollable_area` checks the guard in the public CSS bundle and retains the SSR viewport test. The browser probe now also checks the computed container type on the viewport and content box; it was not run for this follow-up.

```sh
SHOWCASE_URL=http://127.0.0.1:8142 node tests/scrollable_area.browser.mjs
```

## Inline Rail full-bleed composition

The pinned `ScrollableAreaInlineRail.tsx` template (blob `5836cea981ba7ed117e6a49661842251e3868030`) places the named inline region in a padded Card, rather than using a standalone fixed-width scroller. The showcase now follows that arrangement: the viewport consumes the Card's inherited inset, while its content publishes independent spacing steps (`4` inline, `0.5` block start, `4` block end). It uses the seven source file cards; the “View all” link targets the existing Workspace files demo instead of the upstream placeholder fragment.

The SSR regression checks the rendered example's region, bleed opt-in, content insets, and cards. The browser probe adds checks for the viewport reaching the Card's inside border, the first card aligning with the heading within the Card's border adjustment, and actual inline overflow. That probe was not run for this change; raster and assistive-technology parity are not verified, and the checklist remains open.

## Named sticky, overscroll, and board arrangements

The showcase keeps the original simplified probes and adds four separate catalog
arrangements. The pinned component, hook, specs, and catalog template sources
were matched by Git blob hash against the tree for `476a3153417dbf75c565f7df05b0784e94ddd59e`.

| Template | Added arrangement |
| --- | --- |
| `ScrollableAreaStickyGroupHeaders` | A scrolling panel title above three section-local sticky labels and twelve file cards in two-column grids. |
| `ScrollableAreaStickyPassthrough` | Two fitting inner viewports: Shared with you passes sticky positioning to the outer panel; Templates opts into its own boundary. Archived follows in the outer viewport. |
| `ScrollableAreaOverscrollChaining` | Two framed 150px inner viewports in one 300px panel, with file grids and instructions contrasting default chaining with containment. |
| `ScrollableAreaTwoAxisBoard` | One viewport for the heading and four 180px columns, with sixteen file cards in the scrolling content. |

The focused SSR suite checks the named viewports, content placement, and cards.
The checklist remains open: SSR cannot show sticky pinning and release during
scroll, actual wheel/touch chaining, or overflow and heading travel on both axes
in the new arrangements. Integrated web build, browser/keyboard and assistive
technology checks, and published visual comparison have not been done for these
arrangements. Standalone hook consumers and the upstream scroll-owner registry
remain outside this follow-up.

## Effective naming and file panel

Compared the component, scroll hook and geometry helper, and all six templates
at the pinned revision. The file-panel showcase now places its heading and
three file grids inside the same 300px viewport. The other five named
arrangements already use the corresponding upstream structures.

The pinned hook always emits the name for viewport-owned keyboard entry. This
port instead applies the required label only while a requested axis can scroll,
as required by the Dioxus checklist. The viewport keeps its configured role;
if it loses overflow while focused, it stays focused without remaining a Tab
stop. Scroll state and containment now require both scroll-capable computed
overflow and a range greater than the upstream 1px tolerance. Table still owns
its own viewport name.

The CSS bundle check, Rust formatting, JavaScript syntax, and whitespace checks
passed. Cargo and browser checks were not run. The checklist remains open for
live geometry, keyboard/assistive-technology behavior, native gesture chaining,
sticky positioning, and visual comparison of the six templates.
