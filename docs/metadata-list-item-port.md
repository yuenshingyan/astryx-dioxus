# MetadataListItem implementation and verification

`src/metadata_list/metadata_list_item.rs` owns the native term and definition.
The [MetadataList](metadata-list-port.md) parent owns layout selection: inline
items are adjacent `dt`/`dd` children of the `dl`, while top labels (including
horizontal lists) use a `div` around each pair. Items accept a string label, an
optional leading icon and rich values. Value links retain their own interaction.

## Pinned evidence

Checked the following Git blob hashes against the supplied tree for Meta Astryx
`476a3153417dbf75c565f7df05b0784e94ddd59e` before comparing the code and examples:

| Source | Git blob |
| --- | --- |
| `MetadataListItem.tsx` | `629f6364f1d4f9ddbf721e2d9b16d9972588150f` |
| `MetadataListItem.spec.md` | `fb79c50644a84679fcbd3b2fca565d60cc7c0a61` |
| `MetadataListItem.doc.mjs` | `c8f626096abbd7823b4911c6e568e90207555775` |
| `MetadataListItem.test.tsx` | `b87893603052de52e9d1fe5a21e36722a76af226` |
| `MetadataListItemAudit.a11y.chromium.spec.ts` | `d18b7c5fb0e269f44629f01f60f838a60ccb8c27` |
| `MetadataList.tsx` | `a3f85e1742b52bfdcd61306c59eb37d7635a55a7` |
| `MetadataListContext.tsx` | `db073f19fa37dce7219784851d51d854affdd8de` |
| `MetadataListItemBasic.tsx` / `.doc.mjs` | `8820c3946e913cf2114e09ed3f1b6814ebe66e16` / `529f88baeab9e1a9772406939e5ccf62d052472a` |
| `MetadataListItemShowcase.tsx` / `.doc.mjs` | `f507d6466a3754a6f506c56c7aaff4f06ccd339d` / `e3f5fb92b7d739af471f3dcd2bae5a401e3093b3` |

## Named examples (MetadataListItem:05–06)

- **Implemented:** `examples/showcase/metadata_list_item.rs` gives the Showcase
  its own **MetadataListItem** heading, alongside **MetadataListItem — Basic**.
  These headings frame the examples; the lists retain their plain-text record
  titles, **Deployment** and **Project Details**. The layout probe is separate.
- **Content regression:** `tests/metadata_list_item.browser.mjs` already checks
  both headings, plain-text record titles, native `dt`/`dd` pairs in row order,
  Badge variants, and exact link names and destinations against the pinned
  templates. The saved result at `f8e2af30` contains the same examples and
  assertions; no production changes or duplicate content tests were needed.
- **Appearance regression:** `tests/metadata_list_item_closure.browser.mjs`
  renders the checked-in [pinned-source replay](../tests/fixtures/metadata-list-item-closure/reference.html)
  independently of the port's component CSS. It compares each record's
  geometry and actual screenshot PNG bytes at the same pixel origin, with the
  bundled Figtree font, Neutral light and dark, and 420px and 180px content
  widths. After the coordinator's run failed the fixed-height fit assertion
  on the Showcase replay, the test now measures the laid-out frame for each
  capture and checks that both clips have the same height and fit without
  overflow. It counts the repository link's text fragments to check that the
  link wraps only at the narrow width. Captures are regenerated in the same
  CDP session; no live catalog, external font fetch, or historical screenshot
  is used. The replay covers the record title and rows, not the surrounding
  catalog chrome, and is not an executed upstream React build.
- Both suites are declared in the [assignment evidence](closure-evidence/MetadataListItem-closure-05.json)
  for the coordinator. The named-pattern suite passed in the reported run;
  the repaired raster suite still needs a coordinator rerun. Parent closure
  and manual assistive-technology checks remain open.

## Caller target

The `astryx-metadata-list-item` target, native attributes and events, and caller
styles all land on the inline `dt` or stacked wrapper. Text `class` and `style`
entries in `attributes` no longer get discarded: they compose with the CSS
target and dedicated props, with the explicit inline CSS written last. These
are Rust/CSS inputs, not a new StyleX API. A nonempty inline test ID becomes
`-label` and `-value`; the stacked ID is unchanged (even when empty).

Dioxus CSS property attributes (in the `style` namespace) are serialized with
raw style attributes in caller order, then the explicit `style` prop is appended.
This keeps one `style` attribute on the target: SSR otherwise emits a second
attribute, and the web renderer can set an individual property after the explicit
style. The focused SSR check covers the merged declaration order and routing in
inline, top-label, and horizontal lists. The layout probe mixes both forms; its
browser assertions for `outline-offset` and `margin-block-start` remain to be
rerun. Dynamic removal of individual declarations from a nonempty `style`
string is subject to the Dioxus web renderer's existing style merge behavior.

For the ref use case, pass a native mount handler as
`attributes: vec![onmounted(handler)]`. It receives the mounted element, not a
node found via a selector, and shares the styling/event target. It is a Dioxus
mount event, not a React ref with a null-on-unmount callback. No public API or
shared layer/context change is needed for this adapter. If exact React ref
cleanup semantics or a StyleX-compatible API is required, that would need a
separate public API decision, not a prerequisite for checking this target.

## Prior verification and integrator handoff

All six tests in `cargo test --locked --test metadata_list_item --test metadata_list`
passed. The item tests cover standalone fallback, leading icon order and empty
icon, rich link values, inline/top/horizontal markup, caller styling and
attributes, and test-ID precedence and empty IDs. `cargo fmt --check`, the style
bundle check, and `node --check tests/metadata_list_item.browser.mjs` passed.
Earlier Chrome evidence
covered inline alignment, a native term and a focusable value link, and the
parent suite covered stacked DOM markup; it did not establish spoken pairing.

On the integrated showcase, run the existing suites under the shared browser
lock (use its assigned preview URL):

```sh
SHOWCASE_URL=http://127.0.0.1:8134 node tests/metadata_list_item.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8134 node tests/metadata_list_item_closure.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8134 node tests/metadata_list.browser.mjs
```

- The named-pattern raster regression covers title spacing, row alignment,
  term and value paint, and Badge and Link paint in the two records. The item
  layout regression retains the wrapping assertions: inline terms and both
  value layouts use `word-break: break-word`; stacked terms do not opt in.
- In the separate layout probe, the mount marker and caller styling/events
  must be on `dt` before switching the label position and on the wrapper
  afterward. Check the slot gap, stacked gap and RTL inline-start placement.
  Verify links are reachable by Tab and activate independently; the item
  should add no tab stop. Capture term and definition roles in both modes;
  separately use a screen reader to confirm native list association and reading
  order. DOM/AX role checks alone do not establish spoken announcements.
- Both Chrome suites passed on the integrated WASM showcase. They verified the
  native mount and event targets, style routing, RTL alignment, wrapping, term
  and definition roles, and independent link focus.
- A Chrome comparison with the published Metadata List Item page found the
  same row text and list heights (128px for Basic, 196px for Showcase) and
  the same computed font size and term/value weights. The published previews
  were dark and narrower than the local light examples. The deployed revision
  was not established, so this is not a matched pin or raster comparison.
- Matched appearance and manual assistive-technology checks remain open. The
  full test/lint suite remains for integration. MetadataList's broader audit
  is tracked separately.
