# ChatMessageList bounded acceptance verification

## Current verified candidate

The user explicitly directed matching the pinned library and authorized the
[source-backed correction](chat-message-list-source-correction.md). The original
spacer/sentinel flow, Neutral catalog/syntax/font data and actual recipe theme
context are now used. All 16 recorded light/dark comparisons pass exact decoded
RGBA plus unchanged geometry/escape checks, within the same 75-second budget.
This is independent source-derived HTML/CSS replay, **not executed React**.

The final candidate passed 1,927 Rust/doc tests, 45 runner regressions, 53 public
planning regressions, no-default library, format/bundle checks, strict native/WASM
Clippy and the showcase WASM check. Twenty compiled-browser suites passed:
11 Chat/CodeBlock/source-paint suites and nine icon/hook/palette regression suites.
Independent read-only review found no bounded acceptance blocker. Its inspection
is not additional runtime evidence. New-head CI/publication remains mandatory.

The two oracle corrections are independently supported by pinned source, not
fitted to candidate pixels: Markdown `styles.bold` is semibold600, not UA bold700;
and Chromium auto-mode CodeBlock uses native Highlight ranges, not token spans.
Original failed fixtures/logs remain in history. No comparator, tolerance, mask,
capture dimensions, row assertions or budget was relaxed.

Capture-only DOM moves also required preserving preexisting registered Highlight
Range objects and their original node/offset endpoints. Otherwise the browser
collapses endpoints when an ancestor is detached. The adapter snapshots only
already-installed ranges inside the real candidate and restores them after both
capture movement and return. It invents no ranges or syntax expectations and
changes no component data. A fixed-on-list diagnostic produced different
compositor results and was discarded with its failure retained; the original
recorded capture matrix remains unchanged.

The source behavior correction authenticates exactly `ChatMessageList:03`, the
old/new text, byte-identical pinned source and an ancestor commit with the new
wording still unchecked. Historical instructions/report/result bytes remain
unchanged. The original ContainerReveal audit is not broadened. Inventory/parent
credit must wait for a separately gated closure ledger after implementation merge.

Full React/StyleX execution, devices, speech, hydration and complete parent
migration remain open. The historical investigation below is retained evidence,
not the status of the current verified candidate.

## Historical investigation checkpoint

## Status and scope

Implemented and executed the initial replay against candidate base
`d6918fb6be9d19f8c8823faeb5ef231da5ea4e79`. All 16 initial comparisons failed.
The coordinator retained those failures and did not change the reference,
comparator, clips or 75-second budget. Artifacts:

- `tests/fixtures/chat-message-list-acceptance/reference.html`
- `tests/chat_message_list_acceptance_paint.browser.mjs`
- this evidence note

This is manually derived HTML/CSS, **not independently executed React paint**.
It supplies no requirement, inventory, parent-review or migration-completion credit.
The paint worker changed only its three assigned files. The coordinator later
restored the source Density text/supporting labels/VStack wrappers and Basic's
percentage-height VStack, and added a separate executable history/streaming probe.
Initial acceptance work changed no production source or CSS. The subsequent
owner-local fixes below change metadata icon lookup and CodeBlock compact spacing,
not the list spacer. No canonical requirement, inventory, archived outcome or
hold changed. The acceptance branch is `test/chat-message-list-acceptance` (created from the
same fetched-main base after the coordinator prepared `feat/accept-chat-message-list`).

Coordinator invocation, with an already compiled local showcase and existing
Chromium CDP endpoint (Node with global WebSocket, as in the existing harness):

```sh
SHOWCASE_URL=http://127.0.0.1:8186 CDP_URL=http://127.0.0.1:9222 \
  node tests/chat_message_list_acceptance_paint.browser.mjs
```

The test starts no browser/server, performs no build/install, and has one total
75-second watchdog. It imports the existing `withTarget` CDP helper and retains
`command_palette_item_closure.browser.mjs`'s decoded-RGBA comparator **unchanged**:
every channel must agree, including alpha. No tolerance, masking, image
resampling, retries, mismatch budget or larger timeout is introduced. It logs
all cases' first exact mismatch and geometry before its final failure assertion;
a mismatch does not become an updated expectation.

## Exact replay matrix and geometry

Every row below runs once in **light** and once in **dark**: 16 comparisons,
32 PNG captures. Viewport is the helper's 1200 × 1600, DPR 1. Every capture starts
at (0,0), scale 1; dimensions are fixed beforehand, not discovered from port
paint. The host uses Neutral surface white / `#262626`, primary black / white,
Figtree 14px/400 and source body leading 1.4286, LTR, root 16px. Both sides receive
identical literal capture-context dimensions, with no component-data edits.

| Case | Actual named node | PNG width × height | Parent sizing |
| --- | --- | --- | --- |
| Basic, definite height | `#chat-list-showcase` | 600 × 480 | 600 × 480; original VStack max-width 600, height 100% |
| Basic, auto height | same | 600 × 480 | 600 wide, auto-height parent; original 100% height remains unresolved/auto |
| Basic, overflowing | same | 600 × 480 | 600 × 180 parent; original VStack height 100%; **overflow remains visible in the 480px raster** |
| Density Compact | `#chat-list-density [role=log]`, index 0 | 500 × 400 | auto height; original inner VStack flex 1 / min-height 0 |
| Density Balanced | same, index 1 | 500 × 400 | same |
| Density Spacious | same, index 2 | 500 × 400 | same |
| Compact, gap 5 | same, index 3 | 500 × 400 | same; local additive transcript, not a fourth pinned recipe |
| Full Featured | `#chat-list-full-featured` | 500 × 1000 | auto height; original VStack max-width 500, justify-content center |

These compare the actual **named list nodes**, not the surrounding showcase
headings, replaced `h4` labels, or the Density outer recipe's between-section
Dividers. This does not prove whole-page/outer-recipe parity. The first three
Density transcripts use the original source text and avatar sizing; the fourth
reuses that same original transcript with the local compact/gap-5 configuration.
Its provenance is explicitly an extension of the source recipe, not falsely a
fourth upstream template.

Candidate nodes are temporarily moved, not cloned or rewritten, and restored
between captures. This preserves CodeBlock's native CSS Highlight ranges bound
to its live text nodes; cloning would unfairly discard actual syntax paint.
Reference markup is instantiated in an independent, borderless same-origin
`srcdoc` frame. Only font-face asset declarations cross into that document; no
port component CSS, theme custom properties, computed style, DOM or screenshots
are inputs to reference paint. Both contexts have the same origin in the PNG.
Source reset rules needed by these elements are manually replayed in the frame.
Font faces (400/500/700) and `document.fonts.ready` are awaited on both sides,
then two animation frames. There is no screenshot retry.

The test records root/ordered article rectangles and first RGBA difference.
It additionally fails if a message/system row escapes the recorded capture;
there is no crop to the short overflow parent's 180px height. Source CodeBlock's
own horizontal scroll/overflow behavior remains part of the replay, not a new
mask. No scroll is used to hide a mismatch. Hover is kept outside captures.

CDP timezone is **UTC**, locale **en-US**, before navigation. The original local
ISO `2026-03-15T14:30:00`, `14:30:15`, `14:30:30`, `14:31:00` values therefore
agree in instant with adapted Unix seconds (base `1773585000`, verified by a
read-only Python UTC conversion). Time replay is hour numeric/minute two-digit;
no port timestamp strings are copied to the reference. HTTPS is blocked as in
the existing primitive suite; SHOWCASE_URL must be loopback HTTP. No runtime
upstream fetches or original React dependencies are required.

## Source provenance

Pin: Meta Astryx **`476a3153417dbf75c565f7df05b0784e94ddd59e`**.
Source cache roots in the coordinator checkout:

- `.git/astryx-evidence/parallel-implementation-07d71242/upstream/packages/`
- `.git/astryx-evidence/keyboard-hint-59635823/packages/`

The second evidence directory's `upstream-tree.json` names the same complete,
non-truncated pinned Git tree. Read-only source acquisition used
`https://raw.githubusercontent.com/meta/astryx/<pin>/<path>` for missing files.
A read-only Python check recomputed Git blob IDs (`blob <length>\0<bytes>`) and
matched the following sources against that tree. No dependencies were installed
and no source acquired during this task was added to the project.

Paths below are relative to `packages/` unless stated otherwise:

| Source owner | Verified Git blob |
| --- | --- |
| `core/src/Chat/ChatContext.tsx` | `c457cc476f5a86bd388269a5261bd75d9d6e87cb` |
| `core/src/Chat/ChatMessageList.tsx` | `bdfb265682e7d7b5b33aa820b3c29aa5dcc93324` |
| `core/src/Chat/ChatMessage.tsx` | `27f90727c6b1ab9fe1221c0ac3efeca7ec75ccb6` |
| `core/src/Chat/ChatMessageBubble.tsx` | `b240230fdbfe24fdcb943e6c8753f4954bea27ef` |
| `core/src/Chat/ChatMessageMetadata.tsx` | `35b1a4a85d4e9278b6be80f01186b6166f77f5e7` |
| `core/src/Chat/ChatSystemMessage.tsx` | `d34edb3d0843d36dbf224295feb6aa327eb95c1f` |
| `cli/assets/templates/blocks/components/ChatMessageList/ChatMessageListShowcase.tsx` | `ea77eb92478116cba5ffa323c66ffe6d3ba875e2` |
| same directory, `ChatMessageListShowcase.doc.mjs` | `663839f2fdeafdc5fdfdc5102508a16034e9f614` |
| same directory, `ChatMessageListDensity.tsx` | `42e87bc95343d01c4532a104fd85465c853f4deb` |
| same directory, `ChatMessageListDensity.doc.mjs` | `dcabff1b9407cd03d124c6d03b6e3007530aebed` |
| same directory, `ChatMessageListFullFeatured.tsx` | `504f758717e981dc8ad385c634105bfeca06f791` |
| same directory, `ChatMessageListFullFeatured.doc.mjs` | `6781d42dfee75d3686187f9ee88261356e5deeed` |
| `core/src/Avatar/Avatar.tsx` | `8107a024b0c74703c988546e264e725360c95b99` |
| `core/src/Divider/Divider.tsx` | `0a16240711df301852d2085e21e3a6fd924826b5` |
| `core/src/Token/Token.tsx` | `174c7fa8759f0021bf1806df365fae950e029817` |
| `core/src/Markdown/Markdown.tsx` | `e8edcfb696c2c489b60aeeddb21209c609125730` |
| `core/src/CodeBlock/CodeBlock.tsx` | `a1c73288e5eae6687ac9019782c9c1a36f20b7d1` |
| `core/src/CodeBlock/tokenizer.ts` | `1b31715f7cdbafaca1d99096b87e15cf7b70cd98` |
| `core/src/Stack/Stack.tsx` | `c56d72759ad2f6f86102228e22c3123530b32894` |
| `core/src/Stack/stack.stylex.ts` | `7d08a52f1f59ee41bbf9f1171a427add1265f5f2` |
| `core/src/VStack/VStack.tsx` | `026c3912cf2706dab6feecd84fc996e3557fcb40` |
| `core/src/Icon/Icon.tsx` | `621ee583154999ce296f3f35f093e5960173253a` |
| `core/src/Button/Button.tsx` | `81be744e86cdd303d9fe1989da6427bc97987494` |
| `core/src/reset.css` | `45a6eacc096652deca44ca53b7c3a894e78302d9` |
| `core/src/theme/tokens.stylex.ts` | `ec6ecd40da08501602ad730274d028d79640a1c9` |
| `themes/neutral/src/neutralTheme.ts` | `69b053e64622468f34212b9b3b7dc274c8f38947` |
| `themes/neutral/src/neutralPalettes.generated.ts` | `da461a800635107c911c27676ad293e991158778` |
| `themes/neutral/src/icons.tsx` | `0a1fd9830d30f6ae6e8f3241e3bc84995fdc0b86` |
| repository `pnpm-lock.yaml` | `e73a088cf275578d2d1724dfb2b3b852c9274ec5` |

The pinned Neutral icon registry maps `checkDouble` to Lucide `CheckCheck` and
`copy` to `Copy`. The pinned lock resolves `lucide-react` **1.67.0**. Their exact
SVG nodes were read from the versioned package's `dist/esm/icons/{check-check,copy}.mjs`
via unpkg (read-only HTTP, not installed). These retain Lucide's ISC-licensed
paths, 24px viewBox, stroke width 2 and round caps/joins. Initials come from
Avatar's proportional 0.4 size rule (24/36px faces), not a substituted picture.

Reference tokens are independent source literals: spacing steps × 4px/rem,
Neutral alpha fills/borders, primary/secondary palette values, body/supporting
leading, container/inner/chat radii, and the Neutral monospace stack. Full
Featured retains exact file names, first/last/middle group order, ghost padding,
Markdown bold runs, the seven-line reducer source, language header/copy glyph,
metadata, and the system notice. The small snippet-specific syntax replay uses
only the pinned TSX grammar's applicable ordered token kinds; it is not a
replacement general tokenizer. Reference spans represent those colors, whereas
the live candidate may use CSS Highlight ranges. This is another explicit replay
boundary, not evidence that React's native-highlight pipeline was executed.

## Concrete blockers and unknowns — do not normalize away

1. **Known source-data mismatch, all Density transcripts.**
   At the first replay, `examples/showcase/chat_message_list.rs::DensityTranscript` said
   “Density sets bubble padding and default spacing. Use gap to tune row spacing
   independently.” The pinned recipe says “Density provides default spacing at
   every level — message gap, bubble padding, and gap between child elements. Use
   gap to tune row spacing independently.” The reference retains the latter.
   Exact comparison is expected to fail; neither side is rewritten to agree.
   The fourth local transcript inherits this blocker. Resolution belongs to the
   example owner/coordinator, outside this worker's scope. The coordinator has
   now restored the exact source text and source recipe wrappers. The subsequent
   paint run confirms Density row-height differences are now exactly the uncancelled
   source gap: 8/16/24px, and 20px for the separate gap-5 diagnostic.
2. **Confirmed spacer mismatch; contract decision required.** Pinned `ChatMessageList.tsx::styles.spacer`
   contains only flex 1 / min-height 0. The port's
   `assets/styles/components/item-list-toolbar-chat.css:422` adds
   `margin-block-end: calc(-1 * var(--_chat-list-gap))`.
   `src/chat/chat_message_list.rs` composes that spacer. No such compensation
   appears in the reference. A short definite-height Basic conversation can
   compensate with extra spacer height; auto-height and overflow contexts may
   reveal the difference. These cases are deliberately retained, with exact
   geometry and raster failures, not hidden by clipping. The initial replay measured a
   16px leading difference for Balanced Basic auto-height and overflow.
   Reference Basic auto-height is 600×334 with article starts 68/150/252;
   port is 600×318 with starts 52/134/236. Short fixed-height Basic geometry
   matches. Removing the port compensation would contradict the unchanged saved
   Top/Bottom overflow-equivalence assertions and canonical `ChatMessageList:03`.
   Neither assertion nor source reference has been changed. Do not close gates
   until the source-versus-contract conflict has an explicit decision.
3. **Full Featured composition is not accepted.** Source CodeBlock, Markdown,
   Token, Avatar, Divider and metadata differences may independently block exact
   paint. This fixture retains source primitive structure/styles rather than
   replacing them with port primitive output. The coordinator must diagnose any
   first mismatch against the named source owners above. CodeBlock's live native
   range preservation and reference span replay still need actual validation.
4. **No appearance acceptance.** The initial suite ran within its unchanged
   budget and produced all 16 geometry/raster records, with no capture exceptions.
   Basic fixed-height row geometry matched exactly, but the first pixel mismatch
   was (477,266), red channel expected 255 / actual 209 in light, around metadata.
   Full Featured additionally measured an 8px difference in its assistant row.
   Subsequent source inspection confirmed that metadata bypassed the semantic
   icon catalog and CodeBlock omitted the source's unnumbered-header compaction.
   Those owner-local defects are now fixed. The new Full Featured assistant row
   matches the reference's 340px height; the remaining total-height offset is 16px.
   Basic fixed-height glyph paint still differs. Pinned Neutral installs its Lucide
   catalog, while this port's builtin Neutral name supplies only palette data and
   therefore falls through to the default icon catalog. This missing theme
   integration is separate from the metadata lookup fix and remains unimplemented.
   A source replay bug must be corrected against pinned source evidence, never
   fitted to candidate pixels. Even a future pass proves only this replay/capture
   matrix, not original React output, whole-page fidelity, actual speech,
   hydration, physical devices or cross-engine behavior.

## Checks

Coordinator verification after the worker phase:

- Source/pinned Git-blob/UTC checks and both JavaScript syntax checks passed.
- Three new acceptance SSR cases initially passed with 1,918 full Rust/doc tests.
  After adding three metadata catalog/provider/empty-artwork regressions, the full
  1,921 Rust/doc tests passed.
- No-default library, format, style/runtime bundle checks and 44 runner tests passed.
- Initial acceptance candidate: strict native/WASM Clippy for both showcase and
  the dedicated `chat_message_list_acceptance` example passed. Current owner-fix
  native Clippy was interrupted; current WASM Clippy passed, as recorded below.
- Initial acceptance candidate: eight compiled functional browser suites passed: the seven existing Chat
  consumers/closure/density suites and the new deterministic history/streaming suite.
- The initial paint suite executed and failed all 16 comparisons. Failures remain
  recorded; the unchanged reference, comparator, geometry matrix and old assertions
  remain intact. A fresh paint run after the recipe and owner-local corrections
  executed all 16 comparisons and still failed all 16. Full Featured height is now
  641.140625px versus reference 657.140625px; Basic fixed-height's first mismatch
  is now (478,266), light red channel expected 209 / actual 255. No appearance
  success or canonical credit is claimed.

Draft fixture errors were retained and corrected: unsupported bare numeric RSX
now uses Rust's numeric text formatting; nested ChatLayout SSR constructs callbacks
inside VirtualDom; CDP setup/cleanup returns scalar values rather than serializing
DOM/Window graphs; AX checks require the boolean type and Chromium's true/1 encoding.
The source Density loop uses the original keyed Fragment, not a deprecated key
on the second node. No diagnostic suppression, production workaround or retry
policy was added.

## Subsequent owner-local corrections

`src/chat/chat_message_metadata.rs` now requests the original `clock`, `check`,
`checkDouble` and `error` names through Icon at xsm/inherited color, instead of
hardcoded SVG artwork. Provider overrides, nearest-provider precedence and explicit
empty artwork are covered without global registry mutation. Status text and
public props remain unchanged.

`assets/styles/components/code-and-native-controls.css` applies the pinned
`showHeader && !hasLineNumbers` compact offset only to code under an unnumbered
header. Numbered/headerless code keeps zero margin and all viewport padding stays
12px. The original code browser assertions remain; strict three-state spacing
assertions were added. Styles were regenerated without changing cascade order.

Three focused Rust suites and six compiled browsers passed after these fixes:
`code_block`, `code_block_closure`, `chat_message_list`, `chat_message_list_closure`,
`chat_message_list_density`, and `chat_message_list_acceptance`. Independent static
review found no bounded blocker; this is not independent runtime verification.
Full native tests, runner checks, no-default, bundles, formatting and strict WASM
Clippy passed. The local native Clippy phase was interrupted by the overall
600-second multi-command tool limit after full tests finished. Its log is retained;
it was not retried and is not claimed passed for these new edits. New-head CI is
separate evidence and cannot override failed local paint acceptance.

No new dependency was installed. No source/contract decision, canonical closure,
independent React/device/speech/hydration acceptance or merge is implied.
