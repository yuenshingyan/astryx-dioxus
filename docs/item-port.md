# Static Item checkpoint

`src/item/` ports the presentational row with native div, li, or span roots, marker and leading/trailing slots, and plain or rich inline content. Plain text ellipsizes by default; inline descriptions yield space before labels. Static rows add no focus stop of their own.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Item/Item.tsx` (`33a18f0c2710315510d38ea5edbbb9460bfbc4bc`) and its spec (`97e278feb8560184cb1e7333555f6864039bf981`). The showcase adapts the basic rows and adds an inline metadata probe. Action and link rows, list marker-column integration, delegated activation, swipe behavior, and remaining catalog arrangements are open.

All five standard Rust checks passed. SSR verified root and slot order; Chrome verified compact spacing, inline description truncation, RTL slot order, and List and showcase regressions. Published visual parity and manual assistive technology were not verified. The checklist remains open.

## Item-closure-01 review

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`. The saved baseline's Item implementation is identical
to the current implementation. The historical interactive Item commit is not the
current static implementation; it was not reapplied. Fetched the pinned
`packages/core/src/Item/Item.tsx` directly; its Git blob is
`33a18f0c2710315510d38ea5edbbb9460bfbc4bc`.

No production code or stylesheet changes were needed for the existing alignment,
density, or layout behavior. Added `item_closure` SSR assertions for default
center/balanced/stacked/div, all alignment/density attributes, rich inline clamping,
empty-description fallback, and the three native root semantics. Added showcase
fixtures and `item_closure` browser assertions comparing slot centers/tops to the
text block or first line (1px tolerance), tall-slot text displacement, exact
computed padding on all four sides, inline description overflow before the label,
stacked line placement, and native root tags without extra tab stops. Existing
`item` suites remain executable regression coverage.

Verification in this assignment: standalone rustfmt, `node --check` for the new
browser suite, and `git diff --check` passed. Cargo and Chrome were not run, as
requested; the coordinator must execute `item` and `item_closure` Rust/browser
suites. Earlier checkpoint results above are historical, not this run's results.

Remaining blockers:

- Item:04 is only implemented for `div`, `li`, and `span`. `ItemTag` is a public,
  exhaustive, Copy enum; adding arbitrary element/component variants would change
  its public contract. Prerequisite: approval for that breaking extension, or an
  agreed additive root-renderer API, followed by implementation and assertions
  that a custom root link carries its required role and contains no interactive
  start/end descendants. Native-root assertions do not cover this missing path.
- Pinned appearance is unverified. Prerequisite: reproducible upstream captures
  at the pin, with viewport, DPR, theme, fonts, and state metadata, and an executable
  raster comparison of the same port states. The new geometry assertions are not
  an image comparison. No manual device or spoken-output checks are claimed.
