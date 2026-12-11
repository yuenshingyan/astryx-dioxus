# Code Block: plain source, built-in syntax, and unified diff

`src/code_block/` renders escaped source in native `<pre><code>` markup. It supports a title, optional line numbers with a source offset, line emphasis, wrapping, a bounded scroll region, and a copy action with caller-supplied labels and status messages. Copy passes the original string to the Clipboard API, not the rendered gutter or selection. The card uses the scoped SyntaxTheme background when available. The existing `CodeBlock` displays plain source; `CodeBlockWithLanguage` adds explicit syntax highlighting.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CodeBlock/CodeBlock.tsx` (`a1c73288e5eae6687ac9019782c9c1a36f20b7d1`), its spec (`abcd7f4e002496acc13768bea53074d9fdf77f81`), and the `useUser.ts` showcase (`3b03bbe9504521f77e63e1cb7fae47a023920e87`). The local showcase retains the pinned source, title, gutter, and copy action.

All five Rust checks and three Chrome suites passed. The Code Block suite checked the keyboard tab stop, hidden gutter semantics, the exact string passed to a mocked clipboard, and the success and failure status text. The diff follow-up adapts `splitDiffLines` from `CodeBlock/tokenizer.ts` (`1b31715f7cdbafaca1d99096b87e15cf7b70cd98`). It shows change markers in a separate column and uses SyntaxTheme colors, without tokenizing the source. The local settings diff is an added example, not a pinned catalog capture. The CSS bundle check, all five Rust checks, and the Code Block, SyntaxTheme, and showcase-navigation Chrome suites passed. Chrome verified row classification, distinguishable change tints, and exact diff text in the DOM and mocked clipboard. Native clipboard permissions, spoken status, language grammars, collapse animation, remaining catalog examples and visual parity remain open. The disclosure follow-up implements FR5's title or diff-label gate and default 10-line threshold. A native button controls the retained code region, which is hidden when collapsed; Copy stays outside the disclosure and still copies the original source. The added showcase uses the existing source excerpt. The bundle and five Rust checks passed; the Code Block, SyntaxTheme, and showcase-navigation Chrome suites passed. Chrome verified Space and Enter, retained DOM identity, and copying while collapsed. An animated transition and visual parity were not verified. The action-slot follow-up implements FR10–FR11 for the current native layout. Caller actions precede Copy and sit outside the disclosure button. Without a title or diff label, actions sit beside the code rather than creating a header. The Save and excerpt-link examples are local demonstrations. The CSS bundle check, all five Rust checks, and the Code Block, SyntaxTheme, and showcase-navigation Chrome suites passed. Chrome verified keyboard activation without toggling disclosure, action order, and non-overlapping headerless layout in LTR. The sizing follow-up adds a validated `width` prop and the pinned fit-content minimum of 400px, capped by the available width. The local width examples demonstrate pixel and percentage sizing. The CSS bundle check, all five Rust checks, and the same three Chrome suites passed. Chrome measured explicit widths, clamping in a 180px container, and non-overlapping headerless actions in narrow RTL layout. Published visual parity remains unverified; the checklist stays open.

## Copy failure announcement follow-up

The supplied `CodeBlock.tsx` and `CodeBlock.spec.md` were compared byte for byte with the pinned commit above. This follow-up covers the announcement-priority part of AR3: success uses a polite status and failure uses a separate assertive alert. Both regions start empty and stay mounted while Copy is enabled. A new attempt clears prior feedback, and each result uses only its corresponding region and the existing caller-supplied message. The clipboard write and visible Copy control are unchanged.

SSR coverage checks the initial live regions and that a block without Copy adds neither. The existing browser regression now checks mocked success, rejection, and recovery against those same mounted regions; it was not run for this follow-up. Actual screen-reader speech, native clipboard permissions, upstream transient icon/name and tooltip feedback, and the other port gaps remain open.

## Highlighted lines and language API

`highlight_lines` now paints whole rows with the pinned `lineHighlighted` tint (`--color-accent-muted`), instead of the muted card background that made emphasis indistinguishable on a default card. The highlight still takes precedence over diff tints. Source text, copy output, and file coordinates are unchanged. The disclosure demo highlights lines 8–10; the focused browser check covers their paint but was not run for this follow-up.

## Built-in language support

The component, spec, English doc, tokenizer and tokenizer tests, `grammar.ts`, syntax token defaults, all six CodeBlock templates and metadata pairs, and Markdown's consumer and language tests were checked against the Git blob hashes in the pinned tree. The Rust lexer adapts the tokenizer's built-in families and aliases without new dependencies. It renders the tokens as escaped spans at SSR, uses inherited SyntaxTheme variables with the pinned semantic palette fallbacks, and excludes diff markers and raw file/hunk headers from tokenization. The clipboard path still receives the unchanged source string. The showcase enables highlighting on the pinned `useUser.ts` sample, adds the pinned JSON config, and layers Rust syntax on the existing local diff.

`CodeBlockWithLanguage` takes `language`, `block: CodeBlockProps`, and `has_language_label` (default true). The original component and exhaustive `CodeBlockProps` literals are unchanged. Unknown identifiers keep their labels and remain plain; empty identifiers render as `plaintext`. No language is inferred from the title or text. Markdown can pass its parsed identifier as `language` and put its parsed diff flag in `block`; this change does not edit the Markdown integration.

```rust,ignore
CodeBlockWithLanguage {
    language: "json",
    block: CodeBlockProps::builder().code(source).is_wrapped(true).build(),
}
```

The six focused `code_block` SSR tests passed, covering every pinned built-in identifier and alias, plaintext/unknown fallback, label suppression, diff layering, UTF-8 and escaped multiline source, and the existing copy live-region markup. Formatting and CSS bundle consistency checks passed. No preview or browser was run for this follow-up.

## Presentation and extension follow-up

Compared with revision `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CodeBlock.tsx`, the unified-diff tokenizer rules, the opt-in language names and aliases, the six template sources, and the GitHub Dark preset. Markdown already maps `diff` and `diff-<language>` fences to the CodeBlock diff flag; the consumer was not changed.

`CodeBlockWithOptions` preserves `CodeBlockProps` and `CodeBlockWithLanguageProps` while adding `Small`/`Medium`, `Card`/`Section`, and a per-block palette through `SyntaxTheme`. Without an override, the nearest SyntaxTheme or the stylesheet theme colors apply. `Auto` uses native CSS highlights where supported, except on Safari; `Ranges` opts into the native path there too, where available. SSR, diff, and unsupported browsers use spans. `Spans` skips detection. Range registrations are scoped to their originating text and removed when the source changes or the observer unmounts.

Opt-in language values live in `code_block_languages::{graphql, java, thrift, objective_c, toml, powershell, ruby, lua, dockerfile}`. For example, import `astryx_dioxus::code_block_languages::objective_c::OBJECTIVE_C` and set `CodeBlockOptions { language_value: Some(OBJECTIVE_C), ..Default::default() }`. A bare `"objective-c"` identifier does not load that grammar. `create_code_language` accepts a name, aliases, and a synchronous tokenizer returning UTF-8 byte ranges. The legacy `tokenizer` option takes precedence. Diff tokenizers receive marker-free source with empty header lines; the displayed and copied source retains those markers and headers.

Copy defaults to enabled. Callbacks report the exact-source write result; on rejection only the callback receives the error detail. The button shows a cross and the default assertive announcement is `Failed to copy value to clipboard.` The showcase includes Snippet, Highlighted, Config, Scrollable, CodeBlock, and Terminal with its scoped GitHub Dark palette.

## CodeBlock-closure-01 verification-only follow-up

Reviewed `docs/queue-recovery.md` and saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`; that tip changes the Stack Toast suite target and contains no CodeBlock patch to recover. Re-fetched the pinned CodeBlock component, English metadata, and grammar and verified their Git blob hashes (`a1c73288e5eae6687ac9019782c9c1a36f20b7d1`, `f5d33b4d8cd261c69e467206d614cb2a19f53673`, `9a659cabc14ae6c5391528945f76f5308b38241e`). Existing production behavior was retained.

`code_block_closure` adds the complete 2-size × 2-container × 3-mode SSR matrix, default enum assertions, and an open-vocabulary custom language test asserting both aliases, the tokenizer's original UTF-8 input/name, escaped output, and byte-range painting. Existing `code_block` assertions already enumerate every assigned built-in identifier and imported value. The existing browser suite now also asserts default card/medium versus section/small attributes and positive card paint/border/radius, alongside its section transparency, relative font size, span and range registration assertions. These are behavior/style assertions, **not** a visual parity comparison.

Ran standalone rustfmt, JavaScript syntax validation, and `git diff --check`. Cargo and Chrome were intentionally not run; the coordinator must run `code_block`, `code_block_closure`, and `code_block.browser`. Pinned appearance remains **BLOCKED**: reproducible pinned-upstream captures of the size/container matrix with fixed theme, font, viewport and engine, plus actual Rust captures and an image-comparison test, are required. No such CodeBlock reference captures were supplied. Lexical parity and browser parity for every language remain open, as scoped in the assignment; no manual device or spoken-output verification is claimed.

## CodeBlock-closure-01 integration repair

The coordinator's check at `5b90613eebbb45eeb37613045cea437e8c91e806` passed both focused Rust suites (12 and 2 tests) but failed `code_block.browser` at the collapsed excerpt copy click. The test selected `button:last-child`, which no longer matches the tooltip-bearing IconButton trigger. The test now uses `button.astryx-code-block__copy`, asserts exactly one matching control and its initial accessible name, and retains the collapsed-copy, exact-source, retained-region and callback assertions. No production code changed. JavaScript syntax and whitespace checks passed locally; Cargo and Chrome were not run, as instructed. The coordinator must rerun the declared browser suite. The pinned appearance reference/capture blocker above is unchanged.

## CodeBlock-closure-01 scrolling assertion repair

The full coordinator log for `5b90613eebbb45eeb37613045cea437e8c91e806` identifies the remaining failure as the Scrollable sample's `clientHeight <= 280` assertion. The existing viewport uses content-box sizing with block padding: `max-block-size:280px` limits its content, while `clientHeight` includes that padding. No production change is needed. The browser regression now asserts computed `maxBlockSize === '280px'`, positive content height (client height minus computed block padding) at most 280px, actual vertical overflow (`scrollHeight > clientHeight`), and `overflowY === 'auto'`, with measured values in failure messages. The pinned component was reread from the saved source and its Git blob hash reverified. JavaScript syntax, evidence JSON parsing, and whitespace checks passed; Cargo and Chrome were not run, as instructed. The coordinator must rerun `code_block.browser`; the pinned appearance capture/comparison blocker remains unchanged.

## Agent-08 checklist follow-up

**Implemented (02, 07–08, 11–12):** Auto now follows the pinned WebKit user-agent guard. Diff headers keep the marker column while retaining raw header text. A terminating newline no longer adds a gutter row or enables disclosure at the threshold; the newline is still present in the rendered and copied source. Copy now uses the shared ghost `IconButton` and tooltip, with a check or cross and a matching accessible name on completion. The distinct live regions and exact-source write are unchanged.

**Verification only:** The existing size/surface, built-in dispatcher and opt-in grammars, custom tokenizer precedence, palette scoping, defaults, width and scroll, action order, collapse reset, and clipboard callback paths were retained. `src/markdown/parser.rs` and `src/markdown/component.rs` already route `diff` and `diff-<language>` fences to diff mode. All six existing showcase sources and their options match the pinned template inputs (the Snippet template also includes a multiline example). The new regression assertions cover imports and precedence, scoped theme markup, line coordinates, clipboard feedback and callbacks, disclosure after removing the header, range registration, and scroll/clipping. Formatting, JavaScript syntax, and whitespace checks were run; Rust compilation/tests and browser verification are deferred to the coordinator. Native clipboard permissions, spoken announcements, visual comparisons for all six examples, range cleanup across engines, transient feedback reset, disclosure animation, and overflow-only tab stops remain open.

**Blocked:** The static `tokenizer` rewrite in 05 belongs to upstream `packages/cli/assets/codemods/transforms/v0.7.5/migrate-codeblock-tokenizer-to-language.mjs`. This Rust repo has no upgrade CLI or JSX transform pipeline and that path is outside the assignment. The built-in and opt-in lexer coverage is representative, not exact lexical parity; upstream long-input scheduling is not implemented. The checklist remains open.

## CodeBlock-closure-05 verification-only follow-up

Read the project instructions, recovery notes, current component/tokenizer/CSS, and saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only; no CodeBlock patch to repeat). Reread the saved pinned `CodeBlock.tsx` and verified Git blob `a1c73288e5eae6687ac9019782c9c1a36f20b7d1`. Downloaded and read the upgrade transform directly from revision `476a3153417dbf75c565f7df05b0784e94ddd59e` (blob `3ff72ae804a91203afb47b101fd88412bef2189b`). No production Rust or CSS was changed: the runtime behavior already exists.

Added to `code_block_closure`:

- `default_flags_and_plaintext_label_are_independently_observable`: builder defaults, default language label visible for TS/hidden for plaintext, exactly one Copy control, no gutter/diff/disclosure, and unwrapped markup.
- `highlights_use_clamped_file_coordinates_with_or_without_a_gutter_and_diff`: start 0/1/40 × gutter off/on × ordinary/diff; three rows, exact gutter coordinates, only the second row highlighted despite duplicate and out-of-range entries, and optional title retained.
- `legacy_tokenizer_overrides_builtin_grammar_and_receives_marker_free_diff`: callback beats built-in TS, receives the language name and exact marker-free source with empty header lines, and raw file/hunk headers survive without built-in spans. Existing `custom_language_name_and_identifier_survive_the_legacy_tokenizer_override` separately covers a custom language value.

The added showcase fixture and executable `code_block_closure.browser` assert GitHub Light inheritance, a per-instance Dracula override, and an unaffected sibling; actual keyword/background colors; exact 40–45 gutter coordinates; accent-muted computed paint on ordinary rows and diff file-header/removed/added rows; untokenized headers versus highlighted language keywords on changes/context; and mocked exact-source copy including final newline. Existing `code_block` Rust tests verify plain and language-specific Markdown diff fences; `code_block.browser` checks exact ordinary/diff copy and distinct unhighlighted add/remove paints. Existing `syntax_theme.browser` checks theme-level fallback and nearest/instance scope precedence across light/dark switches. These are behavioral/paint assertions, not image comparisons, and none of these suites were executed in this follow-up.

Ran standalone rustfmt, `node --check` on the new browser suite, evidence JSON validation, and `git diff --check`. Cargo, Chrome, shared checks, manual device checks, and spoken output were not run. Coordinator should run Rust suites `code_block`/`code_block_closure` and browser suites `code_block`/`code_block_closure`/`syntax_theme`.

**BLOCKED (CodeBlock:05 upgrade):** completing the static JSX rewrite requires an approved CLI/codemod owner and an executable upgrade pipeline with its parser/transform dependencies and fixtures, outside this task's allowed paths. The pinned transform preserves computed/missing/plaintext/spread cases and guards possibly undefined callback names; a Rust callback precedence test does not verify that rewrite.

**BLOCKED (CodeBlock:08 pinned appearance):** reproducible upstream captures for ordinary and diff highlighted rows at the pinned revision, with recorded theme/tokens, fonts, viewport, DPR, browser engine/version and source/coordinates, are missing. Actual Rust captures under the same configuration and an executable image comparison against those references are required. Computed-color checks do not close this visual requirement; no placeholder reference or self-comparison was added. Parent closure remains with the coordinator.

## CodeBlock-closure-09 verification-only follow-up

Read `AGENTS.md`, this port history, recovery notes, and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verifier changes). Read the saved pinned `CodeBlock.tsx` in full and reverified blob `a1c73288e5eae6687ac9019782c9c1a36f20b7d1` for revision `476a3153417dbf75c565f7df05b0784e94ddd59e`. Current production Rust and CSS already implement 09–12 and were not changed.

New `code_block_closure` tests assert intrinsic/full/CSS-expression width markup and bounded height; a 9/10/11-line × header kind × collapsible flag matrix (including a final newline), initially expanded disclosure, title/language/diff header gates, suppressed-language/headerless action placement and ordering; and the inclusive custom threshold. The showcase adds default/explicit fit-content and `calc(100% - 2rem)` sizing fixtures. Extended `code_block.browser` compares measured default width against the 400px floor and available parent width, explicit fit-content against default, and computed CSS-expression width against parent minus two root rems. Existing full-width/clamping checks remain. Scroll checks now actually change vertical and horizontal scroll positions, rather than only inspecting overflow dimensions.

The same browser suite asserts initially expanded disclosure and that header actions sit outside its toggle, retains LTR/narrow-RTL non-overlap and action activation checks, and retains collapsed-header removal/readdition expanding the same source region. A controlled pending clipboard promise now verifies no callback before settlement, a repeated pending click produces only one write, rejection increments only the failure callback once, shows a cross and the exact assertive failure message/name without error detail, then recovery increments only success and clears the failure announcement.

Ran standalone rustfmt, JavaScript syntax validation, JSON parsing and whitespace checks. Cargo, Chrome, shared suites, manual device checks and spoken output were not run. Coordinator must execute Rust suites `code_block` and `code_block_closure` and browser suite `code_block` on the combined commit. These are behavioral/geometry assertions, not pinned visual comparisons; parent closure stays with the coordinator. **BLOCKED for any pinned appearance claim:** reproducible pinned-upstream captures with recorded theme/tokens, fonts, viewport, DPR and browser engine/version, equivalent Rust captures, and an executable image-comparison test are still missing. No substitute DOM-only visual claim or placeholder reference was added.

## CodeBlock-closure-05 integration assertion repair

The coordinator's `f982b3682fc92f35bd5971cc73aa43581f13b96b` run passed `code_block` (12 tests), `code_block_closure` (5 tests), and `code_block.browser`, then failed the closure browser's header text assertion: the header also contains the mounted Copy tooltip, producing `excerpt.ts — tsCopy code`. Reviewed the pinned upstream component again; its title and Copy controls are separate children too. The regression now reads the header's direct label span and independently asserts all three Copy accessible names are `Copy code`. Title/language and diff-label assertions are unchanged; no production behavior changed.

Locally ran JavaScript syntax validation, evidence JSON parsing, and whitespace checks only. Cargo, Chrome, and shared suites were not run, per instruction; the coordinator must rerun the declared suites. The upgrade-pipeline and pinned-reference image-comparison blockers above remain unchanged.

## CodeBlock-closure-13 verification-only follow-up

Read `AGENTS.md`, this port history, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only).
Fetched and read all four assigned template/metadata pairs from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying each Git blob hash;
read the full core `CodeBlock.tsx` and verified blob
`a1c73288e5eae6687ac9019782c9c1a36f20b7d1`. Exact template/metadata hashes
are recorded in `closure-evidence/CodeBlock-closure-13.json`.

The current showcase already matches Snippet's three commands (including its
multiline command), Highlighted's TypeScript source and 8–10 focus coordinates,
Config's JSON/filename/gutter, and Scrollable's generated 50-line file and 280px
bound. Production code, showcase and CSS were retained unchanged.

Extended executable `code_block_closure.browser` with exact-source comparisons
for all four recipes, independently named Copy controls for Snippet, absent
Snippet headers/gutters, 1/1/2 row counts, non-overlapping copy columns, complete
hidden decorative gutters, direct filename/language header labels, exact focus
coordinates and accent-muted computed paint, exact mocked clipboard strings for
every recipe, and real max-height scrolling. Existing `code_block.browser`
additionally verifies horizontal scrolling of the long command, content-box
height accounting and vertical overflow. Existing Rust `code_block` and
`code_block_closure` suites cover rendering, highlighting and sizing contracts.
These assertions are behavioral/geometry/paint evidence, not visual parity.

Ran `node --check tests/code_block_closure.browser.mjs`, JSON parsing and
`git diff --check`. Cargo, Chrome, shared suites, manual devices and spoken output
were not run. The coordinator must run declared Rust suites `code_block` and
`code_block_closure` and browser suites `code_block` and `code_block_closure`.
Parent closure remains with the coordinator.

**BLOCKED (pinned appearance for 13–16):** no reproducible pinned-upstream
reference captures for these four recipes are supplied. Required prerequisites:
reference captures with recorded theme/tokens, fonts, viewport, DPR and browser
engine/version; actual Rust captures under the same configuration; and an
executable image-comparison test against those references. No placeholder,
self-comparison or DOM-only visual-parity claim was added.

## CodeBlock-closure-17 verification-only follow-up

Read `AGENTS.md`, the port history, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only).
Fetched and read CodeBlockShowcase and CodeBlockTerminal template/metadata pairs
at `476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying their Git blob hashes
(recorded below). Reread the saved full
core component, current Rust renderer, showcase and relevant CSS. Both assigned
recipes already exist; production code and styles were left unchanged.

Extended executable `code_block_closure.browser` with exact pinned source
comparisons for both recipes (including blank lines, template literals and CLI
version text), filename/language labels excluding tooltip text, complete hidden
1–13 gutter versus no Terminal gutter, row counts, one enabled named Copy per
recipe, exact mocked clipboard strings and success names. Terminal additionally
asserts computed GitHub Dark background/variable/comment colors and full available
width capped at 480px. Existing `code_block.browser` covers the TypeScript copy
failure/recovery and Terminal's background/no-gutter contract. Existing Rust
`code_block`/`code_block_closure` suites cover rendering contracts. These are
behavioral, geometry and paint assertions, not image comparisons.

Ran JavaScript syntax validation, evidence JSON parsing and whitespace checks.
Cargo, Chrome and shared suites were not run, per assignment; the coordinator
must run the declared suites on the combined commit. No manual device checks
or spoken output are claimed. Parent closure remains with the coordinator.

**BLOCKED (pinned appearance for 17–18):** reproducible upstream reference
captures for CodeBlockShowcase and CodeBlockTerminal at the pinned revision are
missing. Required: captures with recorded theme/tokens, fonts, viewport, DPR and
browser engine/version, equivalent Rust captures, and an executable image
comparison against those references. No placeholder or self-comparison was added.

## CodeBlock-closure-17 evidence-schema repair

The integration checkpoint `847d74bf014415ff3321272caf70b7ecb13e5882`
rejected extra top-level evidence fields. Removed `upstream` and `verification`
from the JSON, retaining exactly `assignment`, `requirements`, `rust`, and
`browser`; requirement summaries and declared executable suites are unchanged.
No production code or test assertions changed.

Preserved provenance from the original evidence (pinned revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`):

| Source | Git blob |
| --- | --- |
| `CodeBlockShowcase.doc.mjs` | `793ae909d46b0f46942e1199f3fa99ddd7c499ad` |
| `CodeBlockShowcase.tsx` | `3b03bbe9504521f77e63e1cb7fae47a023920e87` |
| `CodeBlockTerminal.doc.mjs` | `55e8e35b000cf55413113bbf44a7dd471003f4a2` |
| `CodeBlockTerminal.tsx` | `73783da727b71e5d9a7078118f561bf0bbdb7312` |

For this repair, ran the verifier's `evidence_suites` validation directly against
the committed queue requirements and tracked suite paths, JavaScript syntax
validation, and `git diff --check`. Cargo, Chrome, and the full shared verifier
were not run, per assignment. The coordinator must run the declared suites.
The pinned-reference capture and actual image-comparison blocker remains.

## CodeBlock-closure-17 Terminal palette assertion repair

The coordinator's run at `847d74bf014415ff3321272caf70b7ecb13e5882`
passed both focused Rust suites and `code_block.browser`, then failed the
closure browser's Terminal base-text color expectation. Reread the saved pinned
Terminal template (blob `73783da727b71e5d9a7078118f561bf0bbdb7312`), core
component (blob `a1c73288e5eae6687ac9019782c9c1a36f20b7d1`), metadata and
GitHub Dark preset. The preset defines variable as `#e6edf3` and punctuation as
`#c9d1d9`; the core code element uses the variable color. The current Rust
showcase and renderer already match this base-text behavior. Corrected only the
browser expectation to `rgb(230, 237, 243)` and its evidence summary; background
and comment expectations remain unchanged. No production code changed.

Ran `node --check tests/code_block_closure.browser.mjs`, evidence JSON parsing,
and `git diff --check`. Cargo, Chrome and the full verifier were not run, per
instruction; the coordinator must rerun the declared suites. Pinned appearance
remains **BLOCKED** on reproducible upstream reference captures, equivalent Rust
captures and an executable image comparison under matching recorded rendering
conditions. No manual device or spoken-output checks are claimed.
