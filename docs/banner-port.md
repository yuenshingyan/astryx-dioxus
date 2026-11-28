# Banner checkpoint

`src/banner/` ports the message header: four built-in statuses, validated custom status and container names, card and section treatments, elevation, optional description, icon and action, and local dismissal. `is_urgent` and native `role: "alert"` apply the alert and its ARIA attributes only to the title and description, not the controls. An explicit `dismiss_label` names both the button and its tooltip; the defaults remain `Dismiss <title>` and `Dismiss`, respectively. Custom statuses do not imply an icon, fill, or announcement.

## Pinned sources and showcase

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Banner.tsx` (`566880f8abde52a1a17d2e953b00a44b9899cbcf`), `Banner.doc.mjs` (`ff18625a3e3130df1c1b9df02a1de0b74198b09c`), and `Banner.spec.md` (`21a3e674fd7f9800aa445f8aa4a4080d7a9b1979`). The showcase ports six distinct templates:

| Template | Pinned TSX blob |
| --- | --- |
| Statuses (`BannerShowcase`) | `a7d513e5d3e613b4da5e2aa46d63a3c0be39d420` |
| Statuses (`BannerStatuses`) | `2c627b63d62b0cae79b4fff43d6cc506af0e45a5` |
| Dismiss | `ae72f214ab7a9160275e71e7b10fe27abbd182d1` |
| Floating | `dd9b8d00b374e1120f21eadc021327a23cfa9ad2` |
| Full Width | `2a69d59af4d6f5687c100cebbeb1dd0c1943a965` |
| Action | `bf306e41d993ca85cbf026534d6872a37475260b` |

The source blobs were verified against the pinned tree manifest. `cargo test --locked --offline --test banner` passed all three SSR tests, including the six template arrangements and the native role/ARIA routing. The urgent retry case remains a separate interaction fixture. The Collapsible template still needs supplementary children and a disclosure API (default closed, initial open, always visible without a toggle, and controlled open with a change callback). Rich titles also need a public input; neither API was changed. The inline async Save example still needs caller access to the shared announcement mechanism, with one explicit announcement per outcome and no alert on the result banner. Exact status glyphs and published visual comparison, narrow-header wrapping, dismiss tooltip/focus behavior in the browser, and spoken output remain to be verified.

## Dismissal focus handoff

On the web, Banner records the last external `HTMLElement` before focus enters (`focusin`'s `relatedTarget`) or before a pointer press inside the Banner moves focus (`pointerdown`'s active element). It captures both events on the Banner frame. A missing candidate, `body`, a non-HTML element, or a move within the Banner does not overwrite the origin. Dismissal snapshots the origin, queues removal, invokes `on_dismiss`, then focuses the origin synchronously if it is still connected. There is no fallback target. The listeners are removed on dismissal or unmount. Banner's content props and API are unchanged.

Prior Chrome verification covered the four status markers, alert scope, action, and keyboard dismissal. The focused SSR test passed again; it covers custom identifiers and default live-region semantics, not DOM focus. `tests/banner.browser.mjs` now covers keyboard focus return before removal, retention across internal focus moves, pointer capture, and skipping a detached origin; those cases were added but not run for this follow-up. WASM compilation, published visual parity, and spoken output were not verified; the checklist remains open.
