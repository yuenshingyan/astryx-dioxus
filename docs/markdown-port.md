# Markdown port

This is a partial port of Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Source files were verified by hashing their Git blob bytes against `/tmp/astryx-next/tree.json` (tree not truncated):

| Source | Git blob |
| --- | --- |
| `packages/core/src/Markdown/Markdown.tsx` | `e8edcfb696c2c489b60aeeddb21209c609125730` |
| `packages/core/src/Markdown/Markdown.doc.mjs` | `4276da428b6478748c9480a962e2ad4b82e1ad86` |
| `packages/core/src/Markdown/index.ts` | `b8256a6d0c2dee3a2470a441c45537e41daf033d` |
| `packages/core/src/Markdown/parser.ts` | `3d11657279d40a7f9a2c30b1d0efd7d07c49671d` |
| `packages/core/src/Markdown/characterReferences.ts` | `a1cab412d186d779f865d15818bde6a27ba51dcf` |
| `packages/core/src/Markdown/url.ts` | `80e0630dd91a37236c332db775b6c26947169316` |
| `packages/core/src/Markdown/blockDirection.ts` | `28102071e1678064183a0d93e8de253692397495` |
| `docs/specs/components/Markdown/Markdown.spec.md` | `6df88b913fc775fa695163a683baac900a591039` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownShowcase.tsx` | `fb45b6846e1ff1d858c15d94d0421f3827b9548d` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownCompactAIResponse.tsx` | `f3d28af063fb7ccf38ee5ff4666cdf9939df7c7c` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownCitedContent.tsx` | `4fe4c230cf335a4037fa91853529520f4fa633f2` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownDataTable.tsx` | `166dcd9afb68125ff269a7d543ff25f4b000d0df` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownRichContent.tsx` | `ca8770323b997ac0457457f158268472bab65f81` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownRichContent.doc.mjs` | `8e69539c030b6f9a632410cfe436b7cae19c9bb6` |

## Implemented subset

`src/markdown/` owns parsing, character references, Markdown's additional URL check, and rendering. The required `source: String` prop carries upstream's string children; Dioxus reserves `children` for rendered elements. The default block root has `role="document"`; inline display uses a `span` and parses phrasing only. The component exposes default/compact spacing, heading offset (clamped at h6), and a width-limited prose column. It renders ATX headings, paragraphs, marked blockquotes, thematic breaks, fenced code, ordinary ordered/unordered lists with indented nesting, and read-only task items. Inline syntax includes emphasis/strong (including triple delimiters), strikethrough, backtick spans, explicit inline links and images, escapes, character references, and hard breaks. Code stays literal and goes through the existing Code or CodeBlock primitive. `examples/markdown_patterns.rs` uses the five pinned template inputs above plus the inline display, autolink, and math documentation examples, without changing the existing showcase.

Markdown source never becomes raw HTML. Destinations are decoded, inspected/normalized by the existing navigation policy, and additionally rejected for every `data:` scheme. Refused markup is rendered as literal text. The LinkProvider is used only for accepted internal links; lowercase HTTP(S) links use native new-tab anchors with `noopener noreferrer`, as in the pin. An optional Rust callback returns `false` to cancel. Task rows reuse CheckboxList and CheckboxListItem for simple all-task lists and preserve read-only controls in mixed lists. Flow list rows use native `li` rather than putting nested blocks into ListItem's phrasing-only label slot.

## Data tables and examples

Block mode recognizes pipe tables with matching header and delimiter columns, optional outer pipes, and start/center/end markers. Rows use the header's column count: short rows get empty cells, and excess cells are ignored. Following GFM, a plain line can contribute a one-cell row until a blank line or recognized block start. An escaped pipe stays in its cell, including inside inline code; outside tables, code retains the authored backslash. Cells use the same inline renderer and destination checks as prose.

Markdown composes the existing Table in children mode with native column headers. Its grid styling preserves intrinsic token widths, uses content-derived `ch` floors inside the cell padding, and wraps headers instead of truncating. The Markdown block does not own overflow, a name, or a focus stop; it delegates those to Table's existing named viewport and overflow-dependent focus handling.

Data Table uses the pinned four-column framework comparison at a maximum width of 450px. Rich Content retains the pinned heading, prose, list, TypeScript fence, and task items. The Rich Content catalog description mentions a table and quote, but neither is in the template source.

## Citations, opt-in syntax, and renderers

`Markdown.sources` maps citation IDs to `CitationSource`. Both marker forms resolve to the same source and first-appearance number, including in tables and nested blocks. A bracket marker followed by a link destination is not a citation; code, math, link labels, and image alternatives don't resolve citations. The default `CitationVariant::Label` uses the existing Citation chip. `CitationVariant::Number` uses its superscript variant. Citation metadata URLs pass through the Markdown URL policy before being handed to either renderer.

`MarkdownAutolink::Gfm` is opt-in. The pinned parser recognizes HTTP(S), `www.`, bare email, and angle forms, stripping sentence punctuation and surplus closing parentheses from bare URLs. The Rust port parses explicit angle forms and scans parsed prose for bare links without traversing code, links, image alternatives, math, citations, or refused explicit destinations. Link renderer callbacks see only accepted destinations and replace the default link-click path.

`MarkdownComponents` exposes render callbacks for the pinned parts. Return a Dioxus child component from a callback when hooks are needed. The math callback alone enables dollar syntax and receives inert expression text with an inline/block display enum. The example uses accessible native MathML for the two pinned expressions instead of adding a typesetting dependency. Renderer authors own output semantics and must not inject untrusted HTML. `decode_markdown_character_references` is a standalone text helper; protect escaped references and code before calling it.

## Verification

The earlier focused Markdown SSR covers native table structure, one scroll owner in markup, alignments, ragged rows, escaped pipes, and safe inline rendering. This follow-up compared the behavior and example inputs against the pinned `Markdown.tsx`, `parser.ts`, `Markdown.doc.mjs`, `characterReferences.ts`, and `MarkdownCitedContent.tsx`. It ran rustfmt and checked whitespace, but no Cargo builds, runtime tests, or browsers. The new examples and rendering paths are not yet verified on web or SSR. Existing rendering modes, heading offset/width, and the Compact AI Response, Data Table, Rich Content, and Showcase templates were left intact rather than reimplemented.

## Markdown-closure-01 evidence (partial; not checklist closure)

Recovery review: `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` contains
queue-verifier changes, not a saved Markdown implementation. Its Markdown port
notes describe the same missing streaming path. The prior assignment result
(`7dac7ae0`) records only exit 143; `docs/queue-recovery.md` explicitly warns
that Markdown's terminated worker did not leave a recoverable patch.

The pinned `Markdown.tsx` and `Markdown.doc.mjs` were downloaded again from
`476a3153417dbf75c565f7df05b0784e94ddd59e`; `git hash-object` matched
`e8edcfb696c2c489b60aeeddb21209c609125730` and
`4276da428b6478748c9480a962e2ad4b82e1ad86`, respectively. The reference
`Markdown/streaming.ts` and incremental entry points in `Markdown/parser.ts`
were also inspected. Existing production behavior for 01, 02, and 04 was left
unchanged.

`tests/markdown_closure.rs` adds these executable SSR assertions:

- `omitted_display_density_and_heading_start_equal_explicit_defaults` compares
  complete default and explicit-default HTML, including document role, default
  density, h1, and two paragraphs.
- `both_displays_accept_both_densities_and_inline_parses_only_phrasing` tests all
  four display/density combinations, native div/span roots, inline literal
  heading syntax and strong text, and absence of block roles in inline mode.
- `all_six_heading_starts_shift_every_depth_and_clamp_at_h6` asserts each of the
  36 source-depth/start combinations and the exact h1–h6 tag counts.
- `citation_label_default_matches_explicit_label_and_resolves_both_markers`
  compares omitted/explicit label HTML and counts resolved links, source titles,
  decorative images, accessible names, repeated reference numbers, and retained
  unknown markers.
- `citation_numbers_follow_first_appearance_and_repeat_across_nested_blocks`
  asserts four number badges, first-appearance ordering rather than map order,
  repeated numbers in quotes/tables, correct destinations, and absent artwork.
- `citation_resolution_is_opt_in_and_does_not_consume_explicit_links_or_code`
  compares omitted/empty source maps and checks both marker forms, protected
  code, explicit links, and unknown IDs in block and inline display.

These are structural/semantic checks, **not visual comparisons**: they do not
prove density spacing, chip borders, or compact-badge appearance. No pinned
Markdown reference captures are available in this worktree. Visual closure
requires reproducible captures from the pinned upstream with recorded viewport,
font, theme, browser and motion settings, plus a browser suite that compares
actual Rust output against those captures. No visual comparison test or passing
visual result is claimed.

**03 remains blocked on missing implementation dependencies:** the current
parser has no incremental state, settled-source boundary metadata, or artifact
trimming entry point; the renderer has no chunk-boundary cursor or keyed fade
segments. The shared `use_streaming_text` hook exists but alone does not supply
incremental parsing or chunk fade-in. The prerequisite is a complete port of the
pinned incremental parser state/settlement and trimming path, plus
`Markdown/streaming.ts` boundary/segment behavior and renderer integration
(including reset/replacement/option changes and reduced-motion handling).
Adding an `is_streaming` boolean backed by full reparsing or a whole-document
animation would not satisfy 03, so no placeholder API was added.

Validation for this assignment: standalone rustfmt and `git diff --check` only.
Cargo and browser execution were deliberately not run, per coordinator policy.
The declared executable Rust suites are `markdown` (existing) and
`markdown_closure` (new); the coordinator must run both. No manual device checks
or spoken-output claims are made. Parent closure remains with the coordinator.

## Markdown-closure-05 evidence (partial; not parent closure)

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before editing. That saved tip changes queue verification,
not Markdown; the recovery notes identify Markdown's terminated work as having no
recoverable patch. Downloaded the pinned `Markdown.tsx`, `Markdown.doc.mjs`, and
`parser.ts` again: their Git blob hashes match the inventory above. Inspected
width/alignment rendering, override dispatch, math opt-in, autolink traversal,
and the CommonMark delimiter resolver.

Width/alignment, autolink, and override production paths already exist and were
left unchanged. The delimiter resolver did have gaps: runs longer than three
were literal, triple runs put emphasis outside strong, and the outstanding-opener
limit did not bound the resulting emphasis tree. The targeted parser correction
uses original run lengths for the rule of three, accepts longer runs, preserves
the pin's strong-outside-emphasis triple rendering, and checks the actual tree
depth before wrapping. Delimiters that exceed 100 levels remain literal. The old
triple-order expectation in `tests/markdown.rs` now follows the pinned resolver.

Added executable assertions in `tests/markdown_closure.rs`:

- `prose_width_and_alignment_defaults_equal_explicit_values` compares complete
  omitted/explicit-default HTML, checks 680px/347px/52ch width declarations and
  both alignments, and verifies table/fence wrappers do not get the prose class.
  This proves prop dispatch, **not computed geometry or visual parity**.
- `autolink_is_opt_in_and_balances_sentence_punctuation` compares omitted/None
  HTML, checks five exact destinations (bare URL, www, email, angle URL/email),
  and checks excluded sentence punctuation and surplus close parentheses.
- `autolink_skips_code_existing_links_and_image_alternatives` asserts exactly
  two anchors, existing-link/prose destinations, literal code, plain image alt,
  and absence of links inside protected contexts.
- `required_source_renders_the_assigned_document_vocabulary` checks one required
  source containing headings, paragraphs, emphasis/strong, inline/fenced code,
  links/images/citations, unordered/ordered/task lists, a table, quote, and rule.
- `commonmark_delimiter_runs_preserve_nesting_and_unmatched_text` checks exact
  nested markup for emphasis around strong and the reverse, triples, quadruples,
  intraword underscores, unmatched delimiters, and a rule-of-three rejection.
- `emphasis_depth_is_capped_and_excess_delimiters_stay_literal` counts wrappers
  at depths 99/100/101/150 and asserts exact excess literal runs on both sides.
- `every_component_override_receives_parsed_children_or_inert_payload` asserts
  dispatch to all ten parts, heading offset, literal code/language/alt payloads,
  citation metadata/number/style, inline/block math payloads, rendered children,
  and absence of default code-block/citation output.
- `math_requires_its_own_override_and_dollars_otherwise_stay_literal` asserts
  literal inline dollars and multiline double dollars without a math override.

Validation: standalone rustfmt and whitespace checks; a temporary standalone
`rustc --test` harness compiled the actual parser/autolink/character-reference/URL
modules and passed `markdown::delimiter_contract_smoke` (triple ordering and
99/100/101/150 depth/literal boundaries) plus the existing URL-policy unit test.
This smoke check is not a substitute for the declared `markdown` and
`markdown_closure` SSR suites. Cargo, Chrome, and all shared suites are deliberately
unrun under the assignment's coordinator-only policy. No manual device or
spoken-output checks are claimed.

**BLOCKED for pinned appearance (05):** no reproducible pinned Markdown reference
captures are available. Prerequisite: reference captures from commit
`476a3153417dbf75c565f7df05b0784e94ddd59e` with recorded viewport, browser,
font/theme/motion settings and fixture inputs, and a browser test comparing Rust
output pixels against those captures. DOM/class assertions are not a visual
comparison. No browser suite or visual parity result is invented here. Parent
closure remains with the coordinator.

## Remaining Markdown checklist work

- **03:** Incremental parsing and reduced-motion-aware chunk fade-in.
- **07:** The focused delimiter-run/depth cases now have regression coverage;
  the complete CommonMark corpus has not been run. Other grammar limitations
  include reference definitions and lazy container continuations.
- **08:** Override source-line metadata and heading IDs still depend on the unported source-line/heading identity infrastructure.
- **09–10, 13:** Ordered bounded syntax plugins, immutable typed AST transforms, typed extension renderers, protected regex prose replacement, and declined/failed/suspended claimed-fence fallback. No regex dependency is declared; adding one would require approval. Custom math output already receives inert input.
- **11:** Imported/custom language descriptor precedence, including diff-underlying descriptors, and read/edit language consistency. Built-in diff fence selection was already present.
- **14–15:** First-party soft breaks; inclusive block source stamps and settled UTF-16 source decorations; native typed frontmatter with unfinished-stream withholding; synchronous Remark adapter with unsupported-work reporting and last-valid-tree recovery.
- **16:** Client-free public parser/plugin entry points and the function-valued plugin boundary. The standalone character-reference helper is implemented; Rust does not have React Server Component serialization.
- **17–18:** Shared heading IDs and Outline namespace, heading-link copy/reveal/confirmation behavior, public typed math parse options and AST unions, and typed math incremental state.
- **21–29:** Linkable headings, soft breaks, source lines, protected text transforms, semantic fences, source decorations, frontmatter, Remark adapter, and prose-only entity-link examples depend on the missing features above.
- **01–02, 04–06, 08, 12, 19–20, 30–35:** Runtime verification remains, including callback cancellation/replacement, URL refusal, narrow widths, keyboard behavior, accessibility, and visual comparisons. No checklist boxes are closed by this follow-up.

## Markdown-closure-13 evidence (partial; blocked dependencies)

Reviewed `AGENTS.md`, these port notes, saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before changing files. The saved tip only changes the queue verifier; recovery
notes say the terminated Markdown worker left no recoverable patch. Downloaded
pinned upstream `476a3153417dbf75c565f7df05b0784e94ddd59e` again. Git blob
hashes for `Markdown.tsx`, `Markdown.doc.mjs`, and `characterReferences.ts`
match the inventory above. Inspected the plugin-renderer boundary, server parser
and plugin entry points, softBreaks, sourceLines, sourceDecoration, frontmatter,
and Remark adapter source against the current Rust parser/renderer/API.

Existing production code is unchanged. Added these focused assertions to the
executable `markdown_closure` suite (the existing `markdown` suite also remains
required):

- `character_reference_helper_requires_semicolons_and_decodes_one_pass` compares
  named/decimal/lowercase-hex/uppercase-hex and multi-codepoint decoding, missing
  semicolons, unknown/malformed/overlong references, Unicode replacements,
  supplementary characters, and one-pass decoding against exact strings. It
  also demonstrates that the standalone helper does not protect Markdown itself.
- `markdown_callers_protect_escaped_references_and_code_from_decoding` asserts
  exactly three decoded copyright characters in prose, two literal occurrences
  of each escaped reference, and the literal reference sequence inside code.
- `math_parsing_passes_inert_payload_and_leaves_output_semantics_to_renderer`
  asserts exact inline/block callback payloads containing HTML, references, and
  Markdown syntax; caller-supplied math roles and labels; escaped output; and no
  executable image/script, parsed strong markup, automatic ID, or focus stop.
  This verifies safe text rendering, not execution safety of arbitrary custom
  renderers that deliberately inject raw HTML.
- `unknown_fence_uses_literal_copyable_code_block_without_semantic_execution`
  asserts the existing default CodeBlock, native button and copy label, absent
  executable script, and undecoded entity. Existing
  `every_component_override_receives_parsed_children_or_inert_payload` verifies
  literal fence payload/language and `components.code` replacement. Neither test
  claims plugin failure/decline/suspension fallback: no plugin claiming API exists.

### Exact remaining prerequisites

- **13 BLOCKED:** first port the shared typed extension/plugin protocol and
  claimed-fence ownership (09–10), then define/approve the Rust/Dioxus error,
  decline, and suspension boundary corresponding to the upstream-owned
  `Markdown/plugin-renderer`. It must retry on node/renderer changes and fall
  through to `components.code` or the existing copyable CodeBlock. A normal
  unknown fence is not proof of that contract.
- **14 BLOCKED:** the public immutable AST/plugin transform protocol, parser-owned
  inclusive block positions and UTF-16 offsets, and incremental settled-document
  boundary are absent. Those are prerequisites for upstream-owned softBreaks,
  sourceLines, and nonvisual sourceDecoration ports and their invariance tests.
  Do not substitute text preprocessing or DOM attributes for those contracts.
- **15 BLOCKED:** typed document metadata/AST data, transform validation and
  failure reporting/last-valid-tree recovery, and final/nonfinal parse state
  must exist before porting frontmatter and synchronous Remark compatibility.
  Approval is needed for the cross-language Remark adapter contract (JS function
  plugins versus native Rust transforms); no JS runtime dependency is approved.
- **16 BLOCKED in part:** the standalone decoder exists and is tested. The
  parser is private (`mod parser`, `pub(super)` AST/options), and there is no
  plugin subpath. Public server-safe parser/plugin APIs need the shared typed
  protocol. RSC is React-specific and has no existing Rust serialization
  boundary; coordinator approval of its intended Dioxus equivalent is required,
  rather than claiming that lack of RSC proves conformance.

Validation: standalone rustfmt and `git diff --check` passed. A temporary
`rustc --test` harness compiled the actual character-reference module and ran
`character_reference_helper_requires_semicolons_and_decodes_one_pass`: one
passed. It emitted an unsuppressed unused-function warning for `decode_literal`,
which the isolated harness does not call. This is not an SSR suite run. Cargo,
Chrome, shared suites, and browser tests were not run, as requested. The
coordinator must execute `markdown` and `markdown_closure`. No visual parity,
manual device checks, spoken output, or parent closure is claimed. No pinned
appearance requirement is discharged with these DOM assertions.


## Markdown-closure-17 evidence (partial; parent closure deferred)

Reviewed `AGENTS.md`, these notes, saved Git tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before editing. That tip changes queue verification, not Markdown; recovery
records no patch from the terminated Markdown worker. Downloaded the pinned
`476a3153417dbf75c565f7df05b0784e94ddd59e` Markdown component, parser, and docs;
Git blob hashes match the inventory above. Also inspected upstream-owned
`plugins/headingLinks.ts` (`40e02017bdedb37dbe8332e167e5f9e40ae5cf67`),
`plugins/HeadingLinksRenderer.tsx` (`6cd69f2a5cead2632577953a9dffa2ee9d5d3aae`),
and `headingProjection.ts` (`7c97da56cc9dbbe9557e4ef330e7068e5c38993a`).

Existing inline display, literal autolinking, and both documented examples in
`examples/markdown_patterns.rs` already exist. No production or showcase code
was changed. Added focused assertions to the executable `markdown_closure` suite:

- `pinned_inline_example_embeds_phrasing_markdown_inside_text` renders the exact
  pinned Inline display input inside Text. It asserts Text/inline-root classes,
  exactly one code and strong element with their content, prefix/content/suffix
  ordering, and no block div/paragraph/heading or document/paragraph role.
- `pinned_gfm_example_recognizes_literal_url_email_and_angle_url_in_both_displays`
  renders the pinned GFM autolinks input in block and inline modes. It asserts
  zero anchors without opt-in, exactly three with opt-in, one exact href and
  label per URL/email, periods outside the email/angle anchors, and exactly two
  external-target/noopener-noreferrer anchors.

Existing `autolink_is_opt_in_and_balances_sentence_punctuation` and
`autolink_skips_code_existing_links_and_image_alternatives` additionally cover
www/email/angle forms, punctuation/parentheses, and protected contexts. These
are semantic assertions, not computed-layout or pixel comparisons.

### Exact blockers

- **17 BLOCKED:** the current private parser stores headings as depth/inline
  tuples without shared identity; there is no canonical immutable AST/plugin
  protocol, heading-links plugin, or Markdown-derived Outline entry point in
  this worktree. First port that shared protocol and depth-first identity
  projection with prefix/URL validation, then expose the same plugin to both
  Markdown and Outline. Outline ownership and public re-exports are outside this
  assignment's allowed files and require coordinator integration (or explicit
  approval to change ownership/API scope). Only then can the real sibling copy
  button, incoming fragments, hover/focus/coarse reveal, modifier rejection,
  no hash/scroll/navigation, and 1500ms confirmation be implemented and tested.
  Adding a Markdown-only slug/button would not meet the shared contract.
- **18 BLOCKED:** the parser is private, has only `has_math: bool`, and puts math
  variants in its single private Block/Inline enums even for default parsing.
  There is no incremental state/cache/settlement API. Prerequisites are the shared
  public parser boundary and separate legacy/WithMath unions with typed options,
  plus a real incremental parser supporting typed math state (the Rust equivalent
  of `createIncrementalState<true>()`). Public exports outside `src/markdown/`
  need coordinator integration. A full-reparse cache or renamed boolean would
  not satisfy this contract. Existing renderer math tests are not direct-parser
  type or incremental-state evidence.
- **Pinned appearance BLOCKED:** no reproducible pinned Markdown reference
  captures are available. Prerequisite: captures of the exact fixtures from the
  pin with recorded viewport, browser, fonts, theme, pointer and motion settings,
  and an executable browser comparison against actual Rust-rendered pixels.
  No DOM assertion is offered as visual parity, including the inline example.

Validation: standalone `rustfmt --edition 2024 tests/markdown_closure.rs` and
`git diff --check` passed. Cargo, Chrome, browser tests, and shared suites were
not run per assignment instructions; the coordinator must run `markdown` and
`markdown_closure`. No manual device or spoken-output checks are claimed. No
checklist or parent closure is claimed.

### Integration repair

The coordinator's integration run at `3f5a1a3079a5c60d6a91269b32948e846f4e9295`
reported 19 passing `markdown_closure` tests and a runtime panic in
`pinned_inline_example_embeds_phrasing_markdown_inside_text`. Its nested Text /
Markdown RSX was constructed in the test scope before SSR established a Dioxus
runtime. The fixture now lives in `PinnedInlineDocument`, rendered through
`render_element` like the existing override fixtures. All semantic assertions
remain unchanged; production code is untouched. Rechecked the pinned inline
and autolink documentation (blob `4276da428b6478748c9480a962e2ad4b82e1ad86`).
Standalone rustfmt and whitespace checks passed after the repair. Cargo and
browser execution remain deliberately unrun; the coordinator must rerun the
declared suites. The blockers above remain unchanged.

## Markdown-closure-21 evidence (blocked; baseline regression coverage only)

Read `AGENTS.md`, these notes, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and recovery notes before editing.
The saved commit changes only queue verification; recovery records no recoverable
Markdown patch from the terminated worker. Inspected the current private parser,
component props/rendering, module exports, Outline ownership and dependencies.
Production code is unchanged: none of the four assigned extension APIs exists.

Downloaded the following sources from upstream commit
`476a3153417dbf75c565f7df05b0784e94ddd59e` and verified their Git blob hashes
against the saved upstream tree before comparing their contracts:

| Source under `packages/core/src/Markdown/` | Git blob |
| --- | --- |
| `plugins/headingLinks.ts` | `40e02017bdedb37dbe8332e167e5f9e40ae5cf67` |
| `plugins/softBreaks.ts` | `4293eca64948635a5cf478f9d3be1a5359baa145` |
| `plugins/sourceLines.ts` | `8675639861c28bf9e8036b499928d4b1c7a40cb5` |
| `plugins/textTransform.ts` | `7fcd0e95fb4735183cd476684ce7bea657c09d18` |

Also retrieved the matching plugin protocol, heading projection/renderer,
Markdown component, and soft-break/source-line/text-transform acceptance tests.
Added two regression tests to the executable `markdown_closure` suite:

- `no_plugin_line_endings_normalize_without_promoting_soft_breaks` compares full
  HTML for LF, CRLF and lone CR in both displays. It asserts the preserved soft
  newline and zero break tags, then exactly one break for both two-space and
  backslash hard-break syntax.
- `no_plugin_blocks_have_no_generated_heading_identity_or_source_stamps` checks
  duplicate heading labels and heading/paragraph/quote/list/rule/fence/table
  rendering. It asserts no generated heading fragments or source-line stamps
  without plugins. This is **only opt-out coverage**, not extension conformance.

### Exact prerequisites

- **21 BLOCKED:** first implement the shared public canonical AST/plugin protocol
  and post-transform all-depth identity projection, including NFKC normalization,
  collision handling and safe permalink configuration. No Unicode normalization
  dependency is approved. Outline integration and public crate-root exports are
  outside allowed files and need coordinator integration/approval. The same plugin
  configuration must drive both Markdown and Outline; a Markdown-only slug is
  not a substitute. Copy/reveal/confirmation still needs real browser coverage.
- **22 BLOCKED:** the first-party immutable AST plugin needs that shared protocol
  and incremental settlement support. The pin traverses prose including link
  labels but leaves code/math/extensions opaque. Current newline normalization
  and authored hard breaks do not implement opt-in soft-break conversion or
  streaming convergence. Source preprocessing would bypass those contracts.
- **23 BLOCKED:** parser-owned inclusive 1-based block positions, canonical AST
  positions and renderer `sourceLines` payloads must be implemented with the
  shared plugin protocol. Current tuple blocks discard positions. Nested list
  and quote coordinates must come from the existing parse, not an extra scan or
  a guessed wrapper attribute.
- **24 BLOCKED:** implement typed immutable phrasing replacements and extension
  ownership/validation first, then approve a regex dependency or the precise
  native selector adaptation. The pin requires global regex matching, progress
  for zero-width matches, safe destinations, protected contexts, parent context,
  optional claim hints and end-index validation. Existing autolink traversal is
  not this general replacement helper.
- **Pinned appearance BLOCKED:** provide reproducible reference captures from
  the pin with fixture, viewport, browser, font, theme, pointer and motion settings
  plus an executable pixel comparison against Rust output. No reference captures
  are present; DOM assertions are not visual evidence.

Validation: standalone rustfmt, `git diff --check`, and JSON parsing passed.
Cargo, Chrome, all Rust runtime suites and browser suites were deliberately not
run. The coordinator must run existing executable `markdown` and
`markdown_closure`; no browser suite is declared for missing functionality.
No manual device checks, spoken-output evidence or parent closure is claimed.
See `docs/closure-evidence/Markdown-closure-21.json` for per-requirement evidence.


## Markdown-closure-25 evidence (blocked; baseline coverage only)

Reviewed `AGENTS.md`, these port notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`.
The saved commit changes only queue verification; recovery records no saved
patch from the terminated Markdown worker. Inspected the current module exports,
private tuple AST, parser options, fence parsing, component props and renderers.
No production code was changed. None of the four assigned helpers exists.

Retrieved the following sources from pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e` and verified their Git blob hashes
against that commit's recursive Git tree (not a moving branch):

| Source under `packages/core/src/Markdown/` | Git blob |
| --- | --- |
| `plugins/semanticFence.ts` | `7ce90913b02ed481be19e427fa796d4f136a3018` |
| `plugins/sourceDecoration.ts` | `f0ff9dbe12569393d8c3531f3060dbf33ef1e3c7` |
| `plugins/frontmatter.ts` | `7ce3304b8e3af1664d1f42c87ef0e077cce1ed7b` |
| `remark.ts` | `cb3131294bc956c651a22df1765d595d8e670216` |
| `plugins/protocol.ts` | `f2eaaff19703db572de7a317a00ee46db5088dc6` |
| `Markdown.doc.mjs` | `4276da428b6478748c9480a962e2ad4b82e1ad86` |

Compared the four documentation examples and helper contracts with the current
Rust implementation. Added these baseline tests to `markdown_closure`:

- `pinned_semantic_fence_input_reaches_only_the_ordinary_code_override` asserts
  the exact pinned Mermaid fence reaches `components.code` with language
  `mermaid` and literal `graph LR; A-->B`, dispatches once, escapes its output,
  replaces the default CodeBlock, and does not expose the discarded info-string
  label. This is not a semantic extension renderer or `toText` test.
- `pinned_frontmatter_input_is_not_removed_without_a_plugin` asserts both
  thematic breaks, visible title/draft fields, and the Shipped heading for the
  exact pinned input. This verifies opt-out behavior, not metadata parsing.
- `pinned_remark_rename_input_keeps_authored_text_without_a_plugin` asserts the
  exact pinned heading stays authored and does not acquire `Astryx Design`.
  This is not evidence of a working Remark adapter.

### Exact prerequisites by assigned requirement

- **Markdown:25 BLOCKED:** first port the canonical immutable AST/plugin protocol,
  validated owned extension nodes with registered renderer AND `toText`, and the
  claimed-fence renderer/fallback boundary. Preserve fence `meta` (currently
  discarded), exact case-sensitive language ownership and null/invalid/failure
  behavior. The existing `components.code` callback is not that protocol; adding
  a Mermaid-only renderer would misrepresent the upstream helper.
- **Markdown:26 BLOCKED:** first port parser-authored UTF-16 spans, immutable node
  data, ordered transforms and final/settled document context. Then implement
  branded decoration envelopes, deterministic overlapping/duplicate ranges,
  foreign-data preservation and the reader in upstream-owned sourceDecoration.
  Compare decorated/undecorated output and read metadata in a later transform;
  DOM attributes or a separate source scan cannot establish this contract.
- **Markdown:27 BLOCKED:** first port positioned canonical root/node data and the
  plugin transform/final-state pipeline. The helper needs typed finite metadata,
  namespaced readback, exact contentStart filtering and unfinished-stream
  withholding. Stripping a frontmatter-looking prefix before ordinary parsing
  would not satisfy those contracts.
- **Markdown:28 BLOCKED:** first port the canonical AST/transform validation,
  diagnostics and last-valid-document recovery. Coordinator approval is required
  for the cross-language compatibility contract: executing JS Remark attachers
  versus an explicitly constrained native Rust adapter. No JS runtime dependency
  or ownership/API adaptation is approved. Native string replacement alone is
  not compatibility with the pinned mutable MDAST/file/processor guards,
  synchronous-only round trip, protected nodes and fail-closed behavior.

No reproducible pinned reference captures are present, and no visual claim is
made. Any requested pinned appearance needs captures with fixture, viewport,
browser, fonts, theme and motion settings and an executable pixel comparison
against Rust output; DOM checks do not prove parity.

Validation: standalone rustfmt, `git diff --check`, evidence JSON parsing and
pinned-source Git blob comparisons. Cargo, Chrome, browser execution and all
shared runtime suites were deliberately not run, per coordinator instructions.
The coordinator must run existing executable suites `markdown` and
`markdown_closure`. No browser suite exists for these missing helpers. No manual
device checks, spoken-output claims, checklist edits or parent closure.

## Markdown-closure-29 evidence (partial; parent closure deferred)

Read `AGENTS.md`, these notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before editing. The saved result only changes queue verification; recovery says
the terminated Markdown worker left no recoverable patch. Retrieved the pinned
`476a3153417dbf75c565f7df05b0784e94ddd59e` `Markdown.tsx`, `Markdown.doc.mjs`,
`MarkdownCitedContent.tsx`, `MarkdownCompactAIResponse.tsx`, and `textTransform.ts`.
Their Git blob hashes match the inventories above. Inspected the independent
legacy `inlinePlugins` text matcher as well as math dispatch and both templates.

Existing math rendering, Cited Content and Compact AI Response behavior already
exists in `src/markdown/` and `examples/markdown_patterns.rs`. Production and
example code are unchanged. Added focused tests to `tests/markdown_closure.rs`:

- `pinned_entity_example_is_literal_without_inline_plugins` checks the pinned
  DOC-2048 prose / DOC-9999 code input with zero anchors. This is opt-out coverage
  only, **not** evidence of a working entity-link plugin.
- `pinned_math_renderer_typesets_inline_and_block_with_caller_accessible_names`
  asserts the exact documented expression payloads, two caller-rendered MathML
  roots, one block display, exact accessible names, subscript and summation
  markup, ordering, and absent delimiters/focus stops. Existing inert-payload
  and math-opt-in tests remain applicable. This proves caller output dispatch
  when run, not screen-reader pronunciation or generic typesetter fidelity.
- `pinned_cited_content_resolves_repeated_external_chips_and_omits_unused_source`
  uses the exact Tokyo template and source metadata, asserting six label chips,
  repeated external destinations, new-tab safety attributes, first-appearance
  accessible labels, favicon counts, h4/h5 headings, compact prop, literal GDP
  dollars and no unused UN source.
- `pinned_compact_ai_response_selects_compact_and_shifts_heading_without_losing_content`
  uses the exact Design Tokens template, asserting compact/default dispatch,
  heading-start-3 h4 versus default h2, two list items, strong/emphasis, copyable
  fence and quote. It does not measure computed spacing.

### Exact blockers

- **29 BLOCKED:** the independent legacy inline-plugin API/matcher is absent.
  Unlike AST plugins, upstream's legacy matcher does not require the canonical
  AST transform protocol. It does require ordered global regex matching,
  overlap/end-index handling and rendering only parsed prose, leaving code and
  math untouched. No regex dependency is declared or approved. Prerequisite:
  approval for that dependency or an equivalent native selector contract, then
  port the matcher and public callback types with protected-context tests.
  Crate-root exports are outside this assignment's allowed files and require
  coordinator integration. A DOC-only preprocessor is not a substitute.
- **Pinned appearance for 31/32 BLOCKED:** no reproducible pinned Markdown
  reference captures are available. Provide captures of these exact fixtures
  with viewport, browser, font, theme and motion settings, plus an executable
  pixel comparison against actual Rust output. These SSR assertions do not
  prove citation-chip appearance or compact spacing. No placeholder visual test
  or DOM-as-visual claim is added.

Validation: standalone rustfmt, `git diff --check`, JSON parsing, and upstream
Git blob comparisons. Cargo, Chrome, browser suites and Rust runtime suites were
not run, as requested. The coordinator must run existing executable `markdown`
and `markdown_closure`; no browser suite is declared. No manual device checks,
spoken output, checklist edits or parent closure claimed. Per-requirement
summaries are in `docs/closure-evidence/Markdown-closure-29.json`.

### Integration repair for Markdown-closure-29

The coordinator's check at `aa785bacbbc2307ad6817c34bd4a2b9c36acc1f3`
reported 28 passing tests and a failure in
`pinned_cited_content_resolves_repeated_external_chips_and_omits_unused_source`:
the document contains five compact density attributes, not one. The existing
Markdown renderer composes a compact List and three ListItems, each with its
own density attribute. The test now asserts exactly one compact density
attribute in the Markdown root opening tag, also checking its div/document
identity, rather than counting unrelated descendant attributes. All citation,
heading, destination, safety and unused-source assertions remain unchanged.
Production code is untouched. Rechecked the pinned Cited Content source; its
Git blob is `4fe4c230cf335a4037fa91853529520f4fa633f2` as inventoried above.
Standalone rustfmt, JSON parsing and whitespace checks passed. Cargo and Chrome
remain deliberately unrun; the coordinator must rerun the declared suites.
The entity-plugin and pinned-reference blockers above remain unchanged.

## Markdown-closure-33 evidence (partial; parent closure deferred)

Reviewed `AGENTS.md`, these notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`.
The saved result changes only queue verification; recovery records no recoverable
patch from the terminated Markdown worker. Retrieved the three assigned templates
and Rich Content catalog documentation from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Their Git blob hashes match the
inventory above and `tests/fixtures/markdown-closure/provenance.json`.

Inspected the current Markdown renderer/parser, task-input composition and
`examples/markdown_patterns.rs`. All three exact template inputs and their
Center widths already exist there; production and example code are unchanged.
The new LF-delimited fixtures were compared byte-for-byte against both the pinned
content arrays and those existing example constants (all three matched).

Added focused assertions to the existing executable `markdown_closure` suite:

- `pinned_data_table_preserves_comparison_cells_column_alignment_and_scroll_owner`
  asserts four named column headers in order, column scope, all sixteen body
  cells in their four exact rows, start/center/end alignment counts, grid/wrap
  attributes, and exactly one Table scroll viewport.
- `pinned_rich_content_preserves_headings_inline_styles_fence_and_read_only_tasks`
  asserts h1/h2, bold/italic/inline code, the external link and new-tab safety,
  copyable CodeBlock, and two ordered checkbox inputs with true/false state and
  read-only semantics. It explicitly checks the exact template has no table or
  quote: the pinned catalog description and template disagree.
- `rich_content_catalog_vocabulary_adds_table_and_quote_without_losing_tasks_or_code`
  extends the rich input only in the test to assert table cell and quote/strong
  output alongside headings, lists, fence and both tasks. A separate renderer
  callback asserts the pinned fence's exact TypeScript language and literal
  `interface User {name: string;}` payload, once, and its escaped text rendering.
  This extension is not represented as the pinned template.
- `pinned_showcase_preserves_rich_prose_list_order_link_safety_and_quote` asserts
  headings, strong/emphasis/deletion, three list items in authored order, exact
  external destination and safety attributes, and quote content inside its
  blockquote. It checks absent tables/tasks/fences for this exact input.

**Pinned appearance for 33–35 remains BLOCKED:** no reproducible upstream
reference captures are available in this worktree. Prerequisite: captures of
these exact inputs from the pinned commit with recorded viewport, browser,
fonts, theme, pointer and motion settings, plus an executable browser test
comparing actual Rust-rendered pixels against those captures. No DOM assertion
is offered as visual parity; no placeholder visual test or fabricated reference
was added. Narrow-width geometry and runtime interactions also remain unverified.

Validation: standalone rustfmt, `git diff --check`, fixture/example byte comparisons,
Git blob comparisons, and JSON parsing. Cargo, Chrome, browser tests and Rust
runtime suites were deliberately not run, per assignment instructions. The
coordinator must execute existing suites `markdown` and `markdown_closure`.
No browser suite is declared, no manual device checks or spoken-output claims
are made, and no checklist or parent closure is claimed. See
`docs/closure-evidence/Markdown-closure-33.json` for per-requirement evidence.
