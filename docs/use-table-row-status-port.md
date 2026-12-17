# useTableRowStatus bounded port

Published in [#508](https://github.com/yuenshingyan/astryx-dioxus/pull/508), merge
`a6926ba92f751d46af01f7b26b8334ff65f06133`. Both first-attempt exact-head CI
events, unchanged head, checked/proposed/actual tree equality and fetched-main
ancestry passed. [Integration proof](use-table-row-status-integration.json)
records **216 → 217**. Seven details are checked; the full parent remains open.
All 18 isolated checks passed: 55 related SSR, 80 library tests (87 locally),
22 docs, seven compiled browser suites and strict tooling.

Source pin: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The hook, source tests, English API, Table types and CLI
`TableRowStatusTable.{tsx,doc.mjs}` were byte/Git-blob verified. Six shared
Icon/Theme files were also verified. See
[the acceptance plan](prerequisite-implementation/useTableRowStatus-acceptance.json).
Existing implementation `1ee8b09b9`, its four SSR tests, original native assertion
union and six source jobs are retained. Saved Icon bridge `222bc1cc5` was
inspected, not wholesale restored: its separate ThemeWithIcons/ThemeIconsContext
predates current provider-bound Theme definitions and has a broader API surface.

## Contract and adapters

`use_table_row_status(UseTableRowStatusConfig { get_status })` keeps a supplied
`Rc` getter as plugin identity, without caching row outcomes. The getter sees the
caller's original `TableDataRow`. It returns `None`, an exclusive semantic
success/warning/error outcome, or custom paint with an optional shared icon.
`Table.row_status` remains the existing Rust adapter. Literal
`plugins.rowStatus` and general Table transforms are not newly implemented.
No public API is broken; no dependency, ownership move or extra provider is added.

The ten named custom paints remain open to arbitrary CSS via `Css(String)`.
Without an icon they always render the stable 8px dot, including semantic-looking
paint names. Explicit icons retain released Icon mapping: accent uses
`--color-accent`, success/error use their semantic roles, and warning/orange/yellow
use warning. Dots instead use named icon paint tokens. Raw CSS icons inherit the
exact caller paint. The 28px gutter has a visually blank, localized screen-reader
header (`@astryx.table.rowStatus.columnHeader`).

A required label names the image; Tooltip supplies supplemental hover content on
a neutral wrapper rather than repeating the image's description. Empty and
whitespace-only labels suppress the marker, preserving its empty cell. This is
manual Rust boundary validation, not identical handling of invalid source input.
The enum prevents invalid mixed semantic/custom branches before rendering.

## Shared prerequisites repaired under their owners

- `ThemeName::with_icon_factories` accepts the existing pure `IconFactory`
  function-pointer contract. Factories live in the existing Theme definition;
  `theme/use_theme` reads the nearest provider, and the existing Icon resolver
  prefers that entry over globals/built-ins. Returned empty artwork is final.
- Same-name provider identities remain distinct, live replacements update
  descendants, and clones keep identity. ThemeName retains Send/Sync/Debug/Eq;
  no UI-thread node or captured renderer is stored in it. Lookup outside a
  runtime/scope still uses global/default artwork safely. `Icon` passes resolved
  size; raw `use_icon` requests medium. Variant remains None.
- This is not node/closure-valued Theme entries, root theme registration,
  inherited theme definitions, application variants or component icon slots.
  Those broader Theme/Icon gates remain open; their checkboxes are unchanged.
- Seven missing shared CSS tokens (accent, blue, gray, green, orange, red,
  yellow) now match pinned defaults already in `theme/token_defaults.tsv`.
  They remain under `assets/styles/theme/tokens.css`; bundle order is unchanged.
  No local per-row palette substitutes for shared tokens.

## Observable verification

The unchanged assertion union precedes expanded testing. Added rendering cases
cover all ten dot/icon mappings, raw RGB/custom properties, all semantic outcomes,
empty data, invalid labels, nearest themed artwork and preserved caller rows.
Factory tests cover precedence, medium versus explicit sizes, same-name nesting,
missing-entry fallback, explicit empty output, validation, identity and Send/Sync.

Compiled Chrome adds:

- The exact 29 pinned default SVG trees plus three semantic trees. The immutable
  `tests/fixtures/row-status/default-icons.tsx` is hash-checked; the literal JSX
  projection respects spread overrides (menu's 2px stroke). This is structural
  evidence, not independently executed React paint or a widened pixel comparator.
- Actual Core light/dark token resolution before separate token-mutation
  diagnostics. Exact 28px gutters and 8px dots, semantic versus named custom
  mappings, exact raw paint, 56 distinct scoped AX image names and named headers.
- Nearest same-name semantic factories for all three statuses, live replacement,
  correct xsm requests and owner removal/remount without global contamination.
- Same-getter state/label changes and increasing evaluations, different getter
  allocation and actual changed output, null/blank transitions, live locale,
  raw CSS variable updates and obsolete inline-paint removal.
- Native trusted checkbox input, retained caller selection across reorder and
  status-column removal, row-index order, open-tooltip owner removal and clean
  remount. Getter/row logic remains caller-owned; Tooltip owns its resources.

## Preserved failures and remaining limits

Fixture compilation initially moved a non-Copy plugin before its identity read;
the identity is now computed before RSX. A proposed accent-icon expectation
incorrectly used the dot token; pinned Icon source proves its distinct accent
mapping. An XML projection initially omitted literal JSX numeric overrides;
source parsing now applies that exact override without changing expected SVGs.
Native paint then exposed genuinely missing shipped CSS tokens; shared source
values were ported rather than accepting text/literal fallbacks. Eagerly mounting
the hidden matrix also exceeded Icon replay's unchanged 75-second budget;
unchanged-main replay passed, and lazy disclosure mounting then passed. Closed
and remounted matrices now explicitly assert no unused controllers are mounted.
No replay case, pixel assertion or budget was removed or widened. Original logs
and static-review findings remain recorded, not replaced by final success.

Full parent, independent upstream paint, cross-engine/physical/hybrid-device,
speech, hydration, root-theme/portal and broader Table/Theme/Icon/Tooltip gates
remain open. No tolerance/budget increase, suppression, automatic retry, hold
release or transferred TopNavMenu failure waiver is included. Historical
ButtonGroup/ProgressBar and TopNavMenu Basic failures remain unresolved.
