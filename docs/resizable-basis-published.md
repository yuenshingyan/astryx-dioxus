# Resizable basis correction: verified publication

#534 is committed, pushed and merged from fetched public main, without private
coordinator ancestry.

- Head: `f464d575e17a414fd0220bb13f4c29a4234522ae`
- Merge/fetched main: `e98c731563d91e4690401497822e6a0f8a370484`
- Push CI50952006750 and PR CI50952015598: both success, attempt1, exact head.
- Checked/proposed/actual tree: `317b4c83f06fe62b4a9994b21d1252b70cc7a60b`
- All14 changed paths and every implementation fingerprint in the unchanged
  public receipt were revalidated from the merge objects. No ledger path changed.

The production fix lives with Resizable and reuses the existing shared observer:
native logical content-box dimensions; pinned client-minus-padding registration
fallback; width-based viewport percentages on both axes; retarget/teardown that
keeps other subscribers alive. No dependency, public API, CSS or serialized-wire
change. The first physical fallback's source behavior is retained explicitly.

Executed local verification:

- 1929 Rust/rustdoc tests, no failures or ignored cases. This supplemental full run
 occurred on the frozen exact head after its local receipt was written; the
 receipt was not rewritten. A public PR comment records the additional result.
- Three compiled browsers: measurement/source-function/native-RO verification,
 existing ResizeHandle and existing LayoutPanel.
- Production-JS boundary/lifecycle tests,46 contribution-runner tests and54 planning
 tests; bundle/index/queue/format checks.
- Strict native all-target and WASM example Clippy; no-default library and WASM
 example checks. Independent read-only review found no bounded blocker.
- Full fresh native/WASM push and PR CI passed separately.

Evidence and publication gates:
`.git/astryx-evidence/resize-basis-source-cc0960e7/`.
The original boundary-harness initialization failure and correction are retained.

No requirement is closed and no component integration credit is taken. Main stays
221/261,40 outside,2221 open details and68 bounded accepted details. Public planning
has267 tasks,0 eligible and263 held. The private historical queues/reports remain
unchanged; public production source was not copied back into that snapshot.

## Continued recovery

Read-only selection audits found that useTranslator, useOutlineFromMarkdown and
useTableRowExpansion each still require substantial shared ICU/Markdown-identity/
motion infrastructure. Their audit logs remain under
`.git/astryx-evidence/completion-target-selection-cc0960e7/`; they are not new queue
results, implementation admissions or replacement prerequisite reviews.

The next Resizable-owned source scope is sizing validation/recovery, reusing the
already-applied historical review and saved code rather than repeating it:

- Current explicit infinite maximum still resolves to zero; pinned resolveBound
  preserves an unbounded maximum. A concrete next production bug, not fixed here.
- Inspect/recover exact Npx/N% parsing and numeric validation under the original
  utils/model owners. Pixels retain fractional values; only percentages round
  before their single floor/ceiling. Reject whitespace, exponent/compound syntax,
  negative/nonfinite values and percentages above100 as the pinned parser does.
- Preserve existing root helpers and ResizableOptions literals. Evaluate additive
  strict utils access and FromStr rather than replacing a released signature.
- Keep temporary-basis selection/storage, callbacks, pane lending and motion out
  of a sizing-only completion claim. No next runtime implementation or acceptance
  is claimed yet, and all existing holds remain in place.
