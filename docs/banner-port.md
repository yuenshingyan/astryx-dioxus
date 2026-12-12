# Banner checkpoint

`src/banner/` ports the message header: four built-in statuses, validated custom status and container names, card and section treatments, elevation, optional description, icon and action, local dismissal, and disclosure. `is_urgent` and native `role: "alert"` apply the alert and its ARIA attributes only to the title and description, not the controls or supporting children. Custom statuses do not imply an icon, fill, or announcement.

The existing string `title` prop is unchanged for callers. Pass `title_content: rsx! { ... }` instead for a rich title, and pass `dismiss_label` when the banner is dismissable. An explicit label names both the button and its tooltip. The default accessible name is `Dismiss <title>` for string titles (plain `Dismiss` for rich titles); the default tooltip is `Dismiss`.

Supporting children use the shared Collapsible state hook. The default starts closed; `collapsible: false` keeps the content visible without disclosure ARIA. `BannerCollapsible::Uncontrolled { default_is_open: true }` starts open, and `BannerCollapsible::Controlled { is_open, on_open_change }` delegates each toggle request to the caller. Collapsing unmounts the content, as upstream does; only an open toggle references the content ID.

## Pinned sources and showcase

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Banner.tsx` (`566880f8abde52a1a17d2e953b00a44b9899cbcf`), `Banner.doc.mjs` (`ff18625a3e3130df1c1b9df02a1de0b74198b09c`), and `Banner.spec.md` (`21a3e674fd7f9800aa445f8aa4a4080d7a9b1979`). The showcase ports seven distinct templates:

| Template | Pinned TSX blob |
| --- | --- |
| Statuses (`BannerShowcase`) | `a7d513e5d3e613b4da5e2aa46d63a3c0be39d420` |
| Statuses (`BannerStatuses`) | `2c627b63d62b0cae79b4fff43d6cc506af0e45a5` |
| Dismiss | `ae72f214ab7a9160275e71e7b10fe27abbd182d1` |
| Floating | `dd9b8d00b374e1120f21eadc021327a23cfa9ad2` |
| Full Width | `2a69d59af4d6f5687c100cebbeb1dd0c1943a965` |
| Action | `bf306e41d993ca85cbf026534d6872a37475260b` |
| Collapsible (`BannerCollapsibleContent`) | `d82e90e12125b5f1e3cf8bd9ee802b96c4c53a6f` |

The source blobs were verified against the pinned tree manifest, including `BannerCollapsibleContent.doc.mjs` (`c6b5addb246831430c69c7d590c9c5bf1747e785`). The Collapsible example shows the pinned initially open arrangement and a second copy without a toggle. The inline async Save example simulates both success and failure; its completion handler updates the visual Banner and calls the shared polite `use_announce` once per outcome. Neither result Banner is a live region. Keep the result outside any other live region, and do not also set `role: "alert"`. The hook uses the existing native-dialog-aware writer; this doesn't port `ModalAnnounceProvider` ordering or the full upstream hook API.

## Dismissal focus handoff

On the web, Banner records the last external `HTMLElement` before focus enters (`focusin`'s `relatedTarget`) or before a pointer press inside the Banner moves focus (`pointerdown`'s active element). It captures both events on the Banner frame. A missing candidate, `body`, a non-HTML element, or a move within the Banner does not overwrite the origin. Dismissal snapshots the origin, queues removal, invokes `on_dismiss`, then focuses the origin synchronously if it is still connected. There is no fallback target. The listeners are removed on dismissal or unmount; this behavior is unchanged.

## Implementation follow-up

- **01:** Banner uses Icon's existing named glyphs for the four statuses, matching the pinned paths. Info consumes `--color-info-muted` and `--color-on-info-muted` when supplied; component-local fallbacks use the pinned Core and Neutral palette values. Visual status remains independent of announcements.
- **02, 04:** The header reflects both status and container. The default flat card rounds the header, and the frame shares that radius only when elevated. With visible details, the header and content paint their respective corners. The action row keeps its intrinsic width until it wraps below the message.
- **03, 05–08:** Dismissal, all disclosure policies, message-only urgent alerts, the inline Save example, and both named Collapsible arrangements were already implemented. A supplemental controlled example shows a rich title, custom icon, explicit dismiss label, and a caller that can accept or ignore disclosure requests.

## Remaining verification

Prior Chrome and SSR evidence predates the latest follow-up. The checklist remains open. `tests/banner.rs` now covers the surface attributes and defaults, alert scope with supporting content, and the seven pinned templates. `tests/banner.browser.mjs` contains probes for computed paint and geometry, narrow wrapping, keyboard disclosure and content targets, controlled requests, both dismissal paths and the rich tooltip, and one polite DOM insertion for each Save outcome. These probes were not run in this worktree; the coordinator runs Rust and browser checks and regenerates `assets/astryx.css`. Visual comparison and spoken assistive-technology output remain unverified.

## Closure follow-up: Banner-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before adding tests. The saved Banner component matches the current implementation. Re-fetched `Banner.tsx` and `Banner.spec.md` from the pinned upstream commit; the component's Git blob is `566880f8abde52a1a17d2e953b00a44b9899cbcf`, matching the source recorded above. Requirements 01–04 already have production implementations, so this follow-up changes no production code.

`tests/banner_closure.rs` supplements the existing `banner` suite with exact named-icon SVG comparisons for all four statuses, no inferred live semantics, rich slots/custom icon replacement, supporting content placement, and the default titled dismiss name. `tests/banner_closure.browser.mjs` supplements the existing browser suite with default tooltip text and native keyboard dismissal of a published example that has no callback, preserving the other banners. The existing browser suite covers explicit rich-title labels/tooltips, callback dismissal, container/elevation paint probes, and narrow action wrapping.

Local checks: standalone `rustfmt --edition 2024 tests/banner_closure.rs`, `node --check tests/banner_closure.browser.mjs`, JSON parsing, and `git diff --check`. Cargo and browser execution were deliberately not run under the assignment constraints; the coordinator must execute both `banner` and `banner_closure` suites. No manual device or spoken-output checks are claimed.

### Integration repair

The coordinator's integration log at `a964d1a6825b5c84c5aa76c29212e2a22fe50a2b` reports both focused Rust suites and `banner.browser` passing. `banner_closure.browser` failed during its first readiness poll because a chained `querySelector` dereferenced the not-yet-mounted Banner. The repair uses one descendant selector, so the existing optional attribute lookup returns false until the dismiss button mounts; dismissal and tooltip assertions are unchanged. Production code is unchanged.

Repair checks run: `node --check tests/banner_closure.browser.mjs`, a Node VM evaluation of the actual readiness expression asserting false for an absent banner and an incomplete render and true for the mounted titled dismiss button, and `git diff --check`. Cargo and Chrome were not run; the coordinator must rerun the executable browser suite.

## Blocked items

Pinned visual parity for requirements 01, 02, and 04 remains **BLOCKED**: reproducible Banner reference captures from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e` and an executable raster comparison against the Rust output are missing. The coordinator must provide those captures (with theme, font, viewport and capture recipe) and run the output comparison; this worker was prohibited from starting Chrome. Existing DOM/computed-style assertions are not visual parity evidence. No parent closure is claimed.

Registering the Info roles as shared theme defaults would belong in `assets/styles/theme/tokens.css`, outside this assignment; Banner uses local fallbacks instead.
