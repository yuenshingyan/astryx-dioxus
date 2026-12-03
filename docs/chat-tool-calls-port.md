# ChatToolCalls checkpoint

## Closure follow-up: ChatToolCalls-closure-09

Repair after integration checkpoint `d7720ba0`: the coordinator's log reports
all seven `chat_tool_calls_closure` tests passing, then a timeout at Simple's
Enter reopening assertion. The CDP keyDown omitted `text: '\r'`, required for
the native button's default activation path (and supplied by neighboring chat
suites). Added that text and an explicit `document.activeElement === header`
assertion before dispatch; retained the expanded/panel-visible and `-8` assertions.
No production changes. Repair checks: `node --check`, evidence JSON parsing, and
`git diff --check`; Cargo and browser execution remain deferred to coordinator.

Reviewed `f8e2af30:.pi/agent-queues/agent-01.json` (applied result
`6f11bf524b9db79fc50d0c5c1df66fe7993be881`), that result's diff, and
`docs/queue-recovery.md`. Re-read pinned `Chat/ChatToolCalls.tsx` and
`ChatToolCallsToolCallsWithNodes.{doc.mjs,tsx}` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing Simple recipe already
renders the original inline `bash` / `git status` call followed by the expanded
three-call DataGrid group. No production code or showcase changes were needed.

- `simple_recipe_renders_single_inline_then_expanded_group_with_diff_stats` in
  `chat_tool_calls_closure` isolates the named recipe, asserts the single complete
  call has no disclosure/chevron, then checks the expanded three-call count,
  targets, durations, and exactly two additions / one deletion marks.
- `chat_tool_calls.browser` isolates the same recipe and compares the three rows'
  name/target/status/additions/deletions/duration objects to exact expected data.
  It asserts no inline disclosure, initial open state, pointer collapse with the
  latest target preview, inline visibility while collapsed, and Enter reopening
  with deletion stats retained. These are behavior assertions, not raster evidence.

Checks: focused rustfmt check, browser JavaScript syntax check, and
`git diff --check`. Cargo and browser execution are deferred to the coordinator;
no Chrome, service, manual device checks, or spoken-output checks were performed.

**BLOCKED (09 pinned appearance):** Reproducible upstream Simple reference
captures and an executable Rust-output-to-reference raster comparison are absent.
Prerequisite: captures from the pinned template with viewport, theme, fonts, and
expanded/collapsed states recorded, plus a comparison test and an approved fixture
path (no reference-fixture path is in this assignment's allowlist). No visual
parity or parent closure is claimed.

## Closure follow-up: ChatToolCalls-closure-05 (05–08)

Repair after integration checkpoint `69150e9b`: the arbitrary-name assertion
expected named HTML entities, but the reported Dioxus SSR output uses numeric
`&#60;`/`&#62;` entities. Updated the assertion to match that output and explicitly
reject a raw `<custom>` tag. Production code is unchanged. Repair checks:
focused rustfmt check and `git diff --check`; Cargo and Chrome remain deferred
to the coordinator.

Reviewed the saved `6f11bf524b9db79fc50d0c5c1df66fe7993be881` result recorded in
`f8e2af30:.pi/agent-queues/agent-01.json` and `docs/queue-recovery.md` before
extending tests. Re-read pinned `Chat/ChatToolCalls.tsx` and the Expandable,
Showcase, and Statuses `.doc.mjs` metadata at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production code and examples
already implement these assigned behaviors; neither was changed.

- **05:** `arbitrary_names_and_rich_stats_are_content_not_style_variants` asserts
  an escaped arbitrary tool name in the ordinary name class, rich `<strong>`
  statistics, and the unchanged default complete status. Existing lazy-result
  assertions remain in `result_detail_is_lazy_and_zero_stats_remain_renderable_caller_content`.
- **06:** `chat_tool_calls.browser` now asserts initially absent detail panels,
  click-revealed added/removed diff lines and `Intl.DateTimeFormat` content,
  separately controlled command output (`14 passed` and two passing suites),
  and independent closing/removal of both detail panels.
- **07–08:** `named_showcase_and_statuses_render_the_existing_examples_together`
  checks the named heading and original showcase targets/diff counts, then isolates
  the Statuses recipe and asserts all four states once in its expanded group.
  `chat_tool_calls.browser` also checks the named showcase, exact four-state DOM
  order in the Statuses recipe, and that all four marks are displayed together.

Checks run: rustfmt on the focused Rust file, `node --check` on the browser suite,
and `git diff --check`. Cargo/full checks and browser execution are deferred to
coordinator, not claimed passed. No manual device or spoken-output checks.

**BLOCKED (pinned appearance):** No reproducible upstream raster captures for
these named recipes and no executable output-to-reference raster comparison are
available for this assignment. Prerequisite: capture fixtures at the pinned
revision with recorded viewport/theme/font/state and a comparison test against
rendered Rust output. DOM assertions above are behavioral evidence only, not
visual parity. Parent closure remains with the coordinator.


Compared `src/chat/chat_tool_calls.rs` against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatToolCalls.tsx`, its English doc and spec, and the four templates under `blocks/components/ChatToolCalls`. The component displays data without executing tools.

## Implemented

- **03:** The existing internationalization provider supplies the group count via `@astryx.chatToolCalls.groupLabel` with a `{count}` placeholder. A custom label replaces it only on the expanded surface. The collapsed surface retains the port's text count and latest-call preview.
- **04 (streaming identity):** The keyed call list stays under the same parent when a streamed second call creates a group, so a completed row can retain its detail disclosure state. Supply stable, unique keys.
- **06–09:** Added the four named examples: Expandable (unified diff and command output via CodeBlock), ChatToolCalls, Statuses, and Simple (inline plus a group with diff counts).

## Verification-only

- **01, 02:** All four statuses, Complete by default, single-call inline rendering, and the latest-call group preview already existed. The Statuses example explicitly sets the pending, running, and failed states.
- **03–05 (existing behavior):** Controlled and uncontrolled disclosure, call display fields (including free-form stats and error text), and caller-provided expandable result content were already present. Tool names and stats remain caller data.
- `tests/chat_tool_calls.rs` covers SSR states, call order and metadata, count translation, and controlled precedence. `tests/chat_tool_calls.browser.mjs` covers keyboard and pointer disclosure, stable DOM identity on append, and the two CodeBlock results. Rust and browser tests were not run in this worktree. The previous Chrome checkpoint predates these changes.

## Blocked

- **04 (arbitrary `data`):** Adding a field to the public `ChatToolCallItem` in `src/chat/chat_tool_calls.rs` breaks existing exhaustive struct literals. The project requires approval before that change. Callers can retain payloads separately by key without changing the component API.

Animated transitions, controlled-close focus restoration, exact glyphs, and published visual parity were not part of this pass. The checklist stays open.

## Closure follow-up: ChatToolCalls-closure-01

Reviewed the applied `6f11bf524b9db79fc50d0c5c1df66fe7993be881` result saved in
`f8e2af30:.pi/agent-queues/agent-01.json`, the recovery notes, and the pinned
`packages/core/src/Chat/ChatToolCalls.tsx`, English doc, and
`docs/specs/components/Chat/ChatToolCalls.spec.md`. No production changes were needed
for the existing behavior in requirements 01–03 or the implemented portion of 04.

- `tests/chat_tool_calls_closure.rs` asserts complete-only duration, error-only
  message/title, all four status attributes, collapsed translated count/latest
  target and error, controlled-open precedence/custom summary, lazy detail content,
  and renderable zero addition/deletion/free-form statistics.
- `tests/chat_tool_calls.browser.mjs` now also asserts uncontrolled true/false
  callback requests, translated-count fallback on the expanded surface, latest-call
  preview on collapse, and a controlled owner's rejected request leaving both
  expansion and panel visibility unchanged. The existing accepted controlled
  callback path, result expansion, and retained completed-row DOM identity/detail
  state across a streaming append remain covered. The showcase adds observable
  callback outputs and a fixed controlled owner solely to exercise that contract.
- Checks run here: `rustfmt --edition 2024 --check tests/chat_tool_calls_closure.rs`,
  `node --check tests/chat_tool_calls.browser.mjs`, and `git diff --check`.
  Cargo and browser execution are intentionally deferred to the coordinator.

**BLOCKED (04):** Arbitrary `data` is still absent from `ChatToolCallItem`.
Prerequisite: explicit approval to add a public field (breaking exhaustive Rust
struct literals), or approval of a backward-compatible public API adaptation.
Key-indexed caller storage is not claimed as equivalent to retaining `data` on
an item. No pinned visual comparison is claimed: reproducible reference captures
and an executable raster comparison would be required before appearance closure.
No manual device or spoken-output checks were performed.
