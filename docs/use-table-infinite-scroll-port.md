# useTableInfiniteScroll port

Compared with [upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `Table/plugins/infiniteScroll/useTableInfiniteScroll.tsx`, `Table/useTableInfiniteScroll.doc.mjs`, the module spec, Table wrapper/admission, and `InfiniteScrollHookUsage` template and metadata. This ports the opt-in loading lifecycle, not the complete Table data/plugin/virtualization pipeline.

## Implemented

- **01, 08:** `use_table_infinite_scroll(has_more, is_loading, on_load_more)` returns one stable `TableInfiniteScroll` for `TablePlugins::infinite_scroll`. The caller returns a `'static` future, appends rows, maintains its cursor, and handles product errors and stale responses. Key the owner of both hook and Table for a new dataset; remounting the Table alone doesn't reset the hook. The future runs in the Dioxus root scope, not either component's scope; unmount doesn't cancel caller work, and old settlement cannot write to a new hook owner.
- **02–04, 06:** Table places the localized shared Button and hidden-from-AT sentinel after the native table. The outstanding latch is set before calling the current callback and released only when a post-settlement commit sees controlled loading false. Native observation is reacquired from fresh geometry and queues a task, so a visible short batch can request again without an exit/re-entry. Exhaustion removes both command and sentinel; only owned command focus transfers to the shared scroll viewport, using `preventScroll`. Button owns the only progress announcement. An empty terminal batch must also clear `has_more`.
- **05:** The native observer has zero root margin. It uses the browser viewport for inline-only Tables and the Table-owned viewport if the parent declares block scrolling. There is no ancestor discovery or observer requirement for manual loading.
- **07:** Rust's `Result<(), TableLoadFailed>` represents fulfillment/rejection; a non-future is rejected at compile time. A synchronous or poll-time unwind is treated as failure where panic unwinding is supported. Callback replacement, Table-only remounting, and `has_more` changes do not reset the latch or failure pause. Manual success resumes automatic loading. Use `Err(TableLoadFailed)` for recoverable errors, not panic.
- **09:** The existing Table previously only accepted native children. The narrow `TableData` seam constructs native keyed rows and admits flat data only; a body override must explicitly declare `TableRowModel::Flat`. Other modes still render, without loading chrome or requests, and warn per reason per hook in debug builds. No style variants or public root/lookahead overrides.
- **Named example:** **useTableInfiniteScroll - Load More Products** shows four initial products and appends to 20 in batches of four, then removes the command. The pinned template spells its plugin slot `loading`; this port follows the documented `infiniteScroll` contract. The adjacent recovery example demonstrates failure, manual retry, and an empty terminal batch.

## Verification only — not run in this worktree

- Hook unit tests: stale pre-settlement commits, controlled busy gating, stale observer epochs, and pause across exhaustion and controlled updates.
- `tests/use_table_infinite_scroll.rs`: native section placement, localized command, initial busy status ownership, exhaustion, mode admission and flat declaration.
- `tests/use_table_infinite_scroll.browser.mjs`: native offscreen observation, zero-margin browser root, repeated visible appends, observer cleanup, failure pause across callback replacement, retry, no-observer fallback, latch/controlled loading, pointer and key blocking while busy, command identity, and focused/unrelated-focus exhaustion.
- Still open: compare the rendered example with the upstream appearance (including narrow, wide/RTL, zoom, touch, and reduced motion), verify spoken timing with assistive technology, and exercise diagnostic deduplication and dataset remount isolation at runtime. The coordinator runs Rust/browser checks and regenerates `assets/astryx.css`.

## Closure assignment 01–04

Reviewed the current implementation and pinned hook source, module spec, and consumer docs at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The requested behavior already exists; no production changes were needed. The supplied saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes Stack Toast verification scripts, not this hook; `docs/queue-recovery.md` contains no separate infinite-scroll recovery patch.

Added `plugin_identity_survives_callback_and_controlled_config_updates` in `tests/use_table_infinite_scroll_closure.rs`, comparing every returned handle with the first handle across callback revisions, controlled loading, and exhaustion/reavailability. Extended `tests/use_table_infinite_scroll.browser.mjs` to assert that manual double activation cannot overlap an automatic pending request, automatic loading keeps one Button-owned status, and both Button/status node identities survive settlement without a controlled true phase. Existing assertions cover localization, observation, busy keyboard blocking, controlled loading after settlement, exhaustion focus with unchanged scroll offsets, and unrelated focus preservation. The colocated `only_a_post_settlement_false_commit_releases_the_latch` test covers the stale-commit barrier directly.

Validation in this worktree: standalone rustfmt, JavaScript syntax check, and `git diff --check` only. Rust and browser suites are declared in `docs/closure-evidence/useTableInfiniteScroll-closure-01.json` for coordinator execution; Cargo and Chrome were not run. No pinned-appearance, manual-device, or spoken-output claim is made by this behavioral assignment. Parent Table closure remains with the coordinator.

## Closure assignment 05–08

Reviewed the pinned hook, normative module spec and consumer docs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, the saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verifier changes),
and `docs/queue-recovery.md` (no additional hook recovery patch). Existing
production behavior is unchanged; the only module change registers unit tests.

Added executable deterministic bridge tests in
`tests/use_table_infinite_scroll_closure.browser.mjs`. They execute the actual
`surface.js` in a Node VM with observer/task boundaries mocked, asserting:

- `observer_root_is_only_the_declared_table_block_viewport_with_zero_lookahead`:
  inline uses null root; block/both use precisely the Table viewport; zero margin
  and threshold; no ancestor access; changed roots disconnect and unchanged roots
  do not churn.
- `visible_short_batches_reacquire_geometry_and_request_only_in_later_tasks`:
  three visible epochs each require a fresh entry and a later timer task; stale
  entries cannot request; exhaustion and cleanup clear pending tasks.
- `absent_observer_leaves_manual_command_untouched`: no observer or timer and the
  same available command. The existing real-browser suite actually activates it.

Added native hook unit tests in
`src/table/plugins/infinite_scroll/lifecycle_tests.rs`:
`pending_callback_replacement_and_table_only_remount_do_not_reset_request`
asserts one pending invocation and the latest callback on the next request;
`rejection_and_unwinding_panics_pause_until_a_gated_manual_success` covers
rejection, synchronous unwind and poll-time unwind, callback/Table replacement,
controlled busy blocking, manual retry, and automatic recovery;
`owner_reset_does_not_cancel_transport_or_accept_old_settlement` remounts the
owner while work is pending, asserts that the transport future remains alive and
completes, and that its rejection neither releases nor pauses the new latch.
The caller must still guard its own row commits; keeping transport alive is not
stale-data protection supplied by the hook.

Extended `tests/use_table_infinite_scroll.browser.mjs` to assert no hook-owned
alert after rejection and unchanged row count when the empty terminal retry
removes the command/sentinel. The existing product scenario loads to exactly 20
rows and exhausts. These are behavior assertions, not appearance comparisons.

Local verification: `node --test tests/use_table_infinite_scroll_closure.browser.mjs`
passes all three tests; standalone rustfmt checks, JavaScript syntax checks and
`git diff --check` pass. No Cargo, Chrome, server, device, or screen-reader checks
were run. Native Rust and real-browser assertions are declared for coordinator
execution in `docs/closure-evidence/useTableInfiniteScroll-closure-05.json`.
The colocated lifecycle tests require the coordinator's library unit-test run
(`cargo test --locked --lib table::plugins::infinite_scroll`), in addition to the
named integration/browser suites. The mocked block-axis case is not evidence of
actual row-windowed integration. The blockers below remain; parent closure stays
with the coordinator.

## Closure assignment 09

Re-read the pinned hook, module spec (FR13/DEC-7) and consumer docs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; fetched references match the saved
reference files. Reviewed saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier only) and `docs/queue-recovery.md` (no hook recovery patch).
Production admission and per-hook/per-reason development diagnostics already
exist, so production code is unchanged.

Extended `exhaustion_children_and_nonflat_or_undeclared_body_modifiers_do_not_add_a_command`
to cover every unsupported declaration: Tree, Grouped, Detail, Custom and None,
as well as children mode. It asserts preserved row content and absence of both
command and sentinel; explicit Flat remains admitted.

Added `admission_warnings_are_development_only_and_deduplicated_per_reason_per_hook`
and its executable `admission_warning_subprocess` fixture. The fixture cycles
children, all unsupported declarations, declared Flat, and ordinary data mode;
each update replaces the callback and remounts Table, while only a dataset change
remounts the hook. It compares rendered command/sentinel presence with admission,
checks preserved rows and zero render-triggered requests. The parent test captures
the actual native diagnostic output and asserts exactly two children warnings and
two row-model warnings for two hook owners in debug builds, zero in release.
Repeated reasons and different unsupported models must not multiply warnings.
These new Rust assertions await coordinator execution; they were not run here.

Local checks: standalone rustfmt, `git diff --check`, and
`node --test tests/use_table_infinite_scroll_closure.browser.mjs` (three existing
bridge tests passed). No Cargo, Chrome, background service, manual-device or
spoken-output checks ran. Suites are declared in
`docs/closure-evidence/useTableInfiniteScroll-closure-09.json`. This requirement
has no visual style variants; no appearance comparison or visual-parity claim is
made. Parent Table closure remains with the coordinator.

### Assignment 09 integration repair

The coordinator's integration run passed all three `use_table_infinite_scroll`
render tests but failed the warning-count test: only one warning per reason was
observed instead of two. The fixture put a key on a lone static component;
Dioxus's keyed reconciliation applies to dynamic lists, so the dataset update
had not actually remounted the hook owner. This was a fixture error, not evidence
that production diagnostics needed changing.

Changed only the fixture to render the owner and Table subtree through keyed
single-item lists. `admission_warning_subprocess` now also counts mounts using
`use_hook`: exactly one hook owner per dataset and a new Table subtree for every
revision. These assertions ensure the warning-count comparison really tests
hook-owner resets versus Table-only remounts. Production code is unchanged.
Rust execution remains deferred to the coordinator; no Cargo or Chrome was run.
Local repair checks: standalone rustfmt, `git diff --check`, JSON parsing and the
three existing deterministic Node bridge tests.

## Blocked

- **05 (row-windowed integration):** Table currently only owns an inline scroll area. Actual row windowing and its bounded shared block viewport are the separate Table/row-virtualization work. The observer selects a parent-declared block viewport, but the real windowed Table path cannot be exercised yet. Parent integration belongs in `src/table/component.rs` and the future Table row-windowing implementation.
- **07 (abort-only panic):** A Rust panic with `panic=abort` (including default browser Wasm) cannot become a retryable failure; there is no JS exception boundary to translate it. Recoverable caller failures must return `Err(TableLoadFailed)`.
