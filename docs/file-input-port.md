# File Input

The checklist remains open. The implementation was compared with the [pinned FileInput source, spec, and API docs](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/FileInput) and [both pinned templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/FileInput). This follow-up recovers the saved implementation from `ada2ba5` with the current Field and FormLayout contract intact.

## Implemented

- **01, 05:** Compact input and dashed dropzone. Compact feedback defaults to attached; dropzone feedback defaults to detached. The separate explicit placement prop preserves attached dropzone rendering and also supports a focusable status tooltip.
- **02, 03, 06:** `selection` pairs a required caller value and handler in controlled mode. `FileInputProps::single_selection` accepts `Option<FileData>` and `multiple_selection` accepts `Vec<FileData>`; clearing reports `None` or an empty vector, respectively. Controlled rendering follows the caller value and resets the native picker so the same file can be picked again. The native compatibility path still participates in forms; controlled callers own form serialization. Optionality wins over an explicit required flag, and FormLayout defaults affect the accessible description without altering native validity. Labels, label help, descriptions, and multiplicity-aware placeholder text are supported.
- **04, 07:** Feedback supports error, warning, and success, with `aria-invalid` for errors. File type, byte size, and multi-file count are checked for picks and drops; rejected names and count limits use local error feedback unless the caller supplies overriding status. A filtered or truncated legacy native pick is cleared to avoid submitting rejected files. The callback still receives the accepted subset. No folder picker or directory traversal is offered.
- **08, 09:** A caller-provided async action runs after a valid selection or clear. A Dioxus component task tracks pending feedback with optimistic selection, blocked activation, `aria-busy`, and a decorative spinner; FileInput does not upload or read the files. Callers needing work to outlive the field should own that task. A disabled field with a reason is focusable and announces the reason by description; the reason appears on hover or focus, and the picker stays blocked.
- **10–12:** Width sizes the field. Container class/style overrides are skipped inside InputGroup and horizontal-labels FormLayout; control overrides apply to the visible box. **FileInput — Basic** uses the pinned resume field, `.pdf,.docx`, 5 MiB limit and helper text. **FileInput** keeps the pinned compact mode despite the literal drag-files placeholder. Neither demo uploads to a service.

## Verification only

- SSR and browser regressions were authored for the native-form path, disabled explanation, controlled validation and clear, style targeting, and the named examples. The private placement test checks that the dropzone defaults to detached without normalizing explicit attached.
- Coordinator still needs to run Rust, Wasm, and browser checks and regenerate `assets/astryx.css`. Actual OS picker and drag/drop, async pending/clear, dropzone status placement and appearance, and spoken screen-reader feedback remain unverified. Successful custom-display picks use the shared announcement hook; there is no separate busy announcement in this port.
- Historical native-picker Chrome checks verified label and description, required validity, form data/reset, the multiple attribute, disabled form exclusion, and loading activation guards. That evidence does not cover the new paths.

## Closure-05 follow-up (agent-07)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before editing. The existing implementation already
covers the assigned behavior; no production logic or CSS was changed.
Re-read pinned `FileInput.tsx`, `FileInput.doc.mjs`, and
`docs/specs/components/FileInput/FileInput.spec.md` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **05:** `status_placement_renders_defaults_and_all_explicit_modes` renders
  both modes with unset, attached, detached, and tooltip placement. It asserts
  inline `data-variant`, tooltip trigger/hidden description instead of a message
  box, and invalid/description associations. The existing
  `dropzone_defaults_to_detached_but_keeps_explicit_placements` checks resolution.
  Explicit attached dropzone is deliberately retained **at this revision**;
  normalization to detached is a future minor-release promise, not current behavior.
  Rust's `status_placement` is the explicit three-way adapter; legacy
  `status_variant` cannot distinguish default attached from explicit attached.
- **06:** `file_input_closure` SSR tests assert default singular/plural and
  overridden placeholders, accessible name, hidden-label association, description
  ID, help text, and preservation of arbitrary accept strings. Existing
  `file_input` covers controlled plural labels; its browser suite covers the
  singular default and custom placeholder. The new browser suite checks the
  hidden accessible name, description, and caller help content (not spoken output).
- **07:** `file_input_closure` browser assertions exercise arbitrary exact MIME,
  wildcard MIME, case-insensitive custom extension, size boundary/rejection,
  rejected filenames in error descriptions, and truncation to two files in both
  value and action callback. Directory attributes are absent; this is not proof
  of directory-entry filtering (see the existing limit below).
- **08:** The new showcase fixture supplies a caller-owned future and an explicit
  completion button, with no timer, network service, or upload implementation.
  `file_input_closure` browser assertions verify immediate action counts/files,
  pending `aria-busy`/spinner, blocked repeat picks, explicit completion, and an
  empty-selection action on clear. This is the existing Dioxus task/optimistic
  adapter for upstream React 19 transitions, not React execution in Rust.

Validation in this worktree: standalone `rustfmt --edition 2024` on changed Rust
files and `node --check tests/file_input_closure.browser.mjs` passed. Cargo,
Chrome, and all executable Rust/browser suites were intentionally **not run**, per
assignment; coordinator must run `file_input`, `file_input_closure`, and the
library placement tests. No manual device or spoken-output checks were performed.

Repair follow-up: integration checkpoint `8837bb23` failed before the closure
assertions because the initial browser wait dereferenced the not-yet-mounted
fixture. The wait now uses optional chaining and still requires the file input
to exist. `node --check tests/file_input_closure.browser.mjs` passed. An offline
Node VM harness executed the suite's actual initial wait expression and asserted
that an absent fixture returns undefined without throwing, a fixture without an
input returns null, and a mounted input satisfies the wait. No production files
changed. Cargo and Chrome were not run; the coordinator must rerun the declared
suites. This repair does not establish visual parity.

**BLOCKED (pinned appearance):** No reproducible pinned upstream status-placement
reference captures or raster comparisons are available in this assignment.
Closure needs captures from the pinned release with documented theme, viewport,
font, and state fixtures, plus an executable image comparison against the matching
Dioxus renders (including explicit attached dropzone). The new SSR matrix is only
behavioral evidence, not visual parity. Parent closure remains coordinator-owned.

## Blocked / compatibility limits

- `src/lib.rs` is outside this assignment. It needs to re-export `FileInputMode`, `FileInputSelection`, `FileInputStatusPlacement`, and `FileInputChangeAction` from the private FileInput module. The existing `FileInputProps` re-export exposes the controlled selection builders, so the named examples do not depend on that edit.
- Requiring flat `value` and `on_change` for every FileInput caller would break the existing native/form API and requires approval. Uncontrolled named pickers retain browser picker wording by default; controlled fields show the Astryx placeholder.
- Dioxus's renderer-neutral drag interface does not distinguish directory entries from file-like handles. No directory upload API is exposed, but a browser returning a directory as a file-like handle may pass it through. Strict entry filtering would need a web-specific path and browser API feature changes in `Cargo.toml` (outside the assignment).
