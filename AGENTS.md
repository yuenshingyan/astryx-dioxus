# Project Coding Conventions

## No Tests

- Do not create, generate, add, modify, run, or otherwise use tests.
- This prohibition includes automated tests, manual tests, test suites, harnesses, test fixtures, mocks, snapshots, and visual comparisons.
- Do not invoke tests through tools, scripts, CI, or other agents.
- Do not inspect or rely on test results, test logs, test screenshots, coverage reports, or test-based acceptance receipts.
- Do not use tests or their results as prerequisites, acceptance criteria, completion requirements, or merge blockers.
- Do not reclassify tests as diagnostics, probes, checks, experiments, or validation to bypass this rule.
- These rules apply to the assistant and any work it delegates.
- This rule overrides conflicting testing and verification instructions elsewhere in this file.
- Only an explicit user change to this rule can authorize testing.

## Languages & Stack

- Use Rust edition 2024, Dioxus 0.7, and CSS with the existing dependencies.
- Use `dioxus-ssr` for server-rendered component tests.
- Follow the setup, layout, and migration workflow in [README.md](README.md).

## No JavaScript

- Do not create, modify, import, embed, load, execute, or depend on any `.js` file.
- This prohibition applies to implementations, browser controllers, runtimes, examples, tests, and project tooling.
- Implement behavior in Rust, including Rust/WASM browser bindings, and CSS. Do not substitute JavaScript bridges or preserved JavaScript engines.
- Do not bypass this rule with `.mjs`, `.cjs`, TypeScript, inline scripts, `document::eval`, or generated or copied JavaScript.
- Existing JavaScript files are not exceptions. Previous approvals for individual JavaScript changes do not override this rule.
- If a task requires JavaScript, stop and report the blocker. Do not use JavaScript unless the user explicitly changes this rule.
- Do not delete or rewrite existing JavaScript as an unrequested cleanup task.

## Naming Conventions

- Use `snake_case` for Rust variables, ordinary functions, modules, and files.
- Use `PascalCase` for types, enum variants, and Dioxus component functions.
- Use `SCREAMING_SNAKE_CASE` for constants.
- Prefix boolean names with `is_`, `has_`, `should_`, or `can_`, as appropriate.
- Allow common abbreviations such as `config`, `ctx`, and `err`.
- Preserve the existing CSS naming: `astryx-` component prefixes and BEM-style modifiers, such as `.astryx-button--primary`.

## Namespaces & Imports

- Import symbols and use their unqualified names at use sites.
- Put `use` and `pub use` statements at the top of their containing module, not inside functions or other blocks.
- Group imports in this order, separating groups with blank lines: standard library, external crates, project imports. Let rustfmt order imports within groups.
- Allow `dioxus::prelude::*`; use explicit imports elsewhere.
- Use aliases to resolve imported-name collisions, such as `use std::io::Error as IoError;`.
- Use `crate::` and `super::` only in module-scope imports, including re-exports. Import names before using them in expressions, type annotations, or other non-import code.
- This path restriction does not extend to `self::`, `std::`, or external-crate paths.
- Re-export selected public component APIs through `src/lib.rs`.
- Qualify enum variants with their owning type or `Self`, such as `ButtonVariant::Primary` and `Self::Primary`.
- Use ordinary type-qualified or receiver syntax for associated members. Use explicit trait qualification when required by Rust.

```rust
use std::fmt::Debug;

use dioxus::prelude::*;

use crate::ButtonVariant;

fn primary_variant() -> ButtonVariant {
    ButtonVariant::Primary
}
```

## Formatting

- Use standard rustfmt defaults, including four-space indentation and its 100-column width target.
- Preserve existing CSS formatting, including two-space indentation.

## Functions & Code Structure

- Split functions by responsibility; impose no fixed function-length or parameter-count limit.
- Prefer early returns.
- Prefer iterator methods such as `.iter().map(...)`, `.filter(...)`, and `.collect()` over explicit `for` loops when they express the operation clearly. Use `for` loops when they make control flow or side effects clearer.
- Write idiomatic, semantically clear Rust: express intent through types, ownership, borrowing, pattern matching, and standard-library abstractions. Avoid unnecessary clones, allocations, and clever constructs that obscure behavior.
- Keep items private by default. Use `pub(crate)` for internal cross-module access and `pub` for intended public APIs.
- Keep reusable components focused on rendering and UI interaction.
- Let callers supply application-specific network, storage, and business operations through props or callbacks. For example, a Save button emits a click callback; the caller performs the save.

## Types & Safety

- Adopt an enum-first approach: model finite alternatives and mutually exclusive states with enums rather than strings, numeric tags, or combinations of boolean flags. Put state-specific data in enum variants to make invalid states unrepresentable; do not introduce enums for open-ended values.
- Represent optional values with `Option<T>`.
- Keep bindings immutable unless mutation is needed.
- Validate external inputs at public boundaries using manual checks, in addition to compile-time prop types.
- Ask for approval before adding any diagnostic suppression, regardless of scope.

## Resource Ownership & Cleanup

- Clean up timers, event listeners, and subscriptions created by a component when that component is removed.
- Keep application-owned operations caller-owned.
- Defer task-lifetime, cancellation, and timeout decisions until a component needs them.

## Error Handling

- Use `Result<T, E>` for recoverable failures.
- Reserve panics for broken internal invariants; avoid `unwrap()` and `expect()` in production paths.
- Use category-based error enums where custom error types are needed.
- Write error messages that explain what failed and why.

## Text & Accessibility

- Accept user-facing text and accessible labels through props or children so applications can supply their own content.
- Preserve semantic HTML, keyboard interaction, and accessible names during migration, as required by the README.

## Comments & Documentation

- Comment why, rather than restating what the code does.
- Document public APIs with Rust doc comments.
- Include an issue link with TODO and FIXME markers.
- Keep the README's migration status accurate; do not describe starter implementations as faithful ports.

## Testing

- Keep rendering tests in `tests/`; allow colocated unit tests for private logic.
- Test each migrated component's states, rendered attributes, and accessibility behavior.
- Add showcase examples covering component states.
- Prefer observable behavior and public-contract assertions over implementation details.
- Prefer explicit assertions over snapshots.
- Keep tests independent of live network services. Mock only external boundaries when necessary.
- Fix flaky tests rather than hiding failures with automatic retries.

## Verification Workflow

- Run focused checks locally for the changes made; require the full existing check suite in CI.
- Run commands from the project root. See [README.md](README.md) for setup and [.github/workflows/ci.yml](.github/workflows/ci.yml) for CI.
- The full check suite is:

```sh
python3 scripts/bundle_styles.py --check
cargo fmt --check
cargo check --locked --lib --no-default-features
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --example showcase --target wasm32-unknown-unknown
```

- Formatting and lint checks require rustfmt and Clippy. The WebAssembly check requires the `wasm32-unknown-unknown` target.
- Report checks run, unavailable or unrun checks, and pre-existing failures explicitly. Never claim an unrun check passed.

## File & Project Structure

- Follow the original Astryx project structure and module ownership. Inspect the pinned upstream source before organizing a port; adapt file and module names to Rust conventions without changing those ownership boundaries.
- Keep components, contexts, providers, hooks, and utilities with their upstream owners. Do not collect independent components into catch-all support modules, move shared infrastructure under the first component that uses it, or merge separate upstream contexts into a new abstraction.
- Ask for approval before any Rust/Dioxus adaptation that changes the upstream structure or ownership boundaries.
- Edit CSS in `assets/styles/` and regenerate `assets/astryx.css` with `python3 scripts/bundle_styles.py`. Keep the cascade order in `assets/styles/order.txt`; ask before reorganizing it.
- Keep showcase code in `examples/`; reusable components must not depend on the showcase.
- Ask before adding any dependency.

## Migration & CSS

- Obtain the original Astryx component source and design tokens before claiming migration fidelity.
- Inventory original components, dependencies, states, and tokens.
- Port shared tokens before matching component styles; preserve original Astryx tokens when porting.
- Reuse shared tokens for shared design values rather than duplicating literal values.
- Preserve appearance and behavior, and compare the port against the original before marking it migrated.
- Follow the README's migration sequence: Button and primitives first; defer complex focus-management components until primitives are stable.

## Git Workflow

- Before changing files for a new task, create and switch to a new task-specific branch. Continue related follow-up work on that task's branch.
- Do not make changes or commits directly on `main` or `master`.
- Do not rename an existing branch as a substitute for creating a new task branch.
- Use Conventional Commits, such as `feat: add badge component` or `fix: preserve button keyboard behavior`.

## Security

- Do not put secrets in source code, examples, or browser-delivered assets.
- Do not log sensitive prop values or user content.

## Delivery & Scope Control

- Before implementation, identify one user-requested deliverable and its acceptance criteria. Keep this statement brief. Do not substitute a planning exercise for implementation.
- Keep the agreed deliverable fixed until it passes acceptance or the user changes the scope.
- Do not ask the user to approve work they already requested. This includes unfinished components and prerequisites already within the agreed scope. Implement an already-requested prerequisite before its dependent component without asking again. Sequencing authorized work is not scope expansion.
- Resolve ordinary implementation and sequencing decisions from the request, upstream source, and project rules. Do not turn these decisions into approval questions. Do not rename authorized component work as a new "runtime" or infrastructure phase that needs approval.
- Ask for approval only when a required change falls outside the agreed scope or changes an explicit user constraint. This includes genuinely additional shared infrastructure, abstractions, public APIs, tooling, audits, and dependencies. Existing prohibitions and explicit approval requirements still apply.
- If a missing prerequisite is outside the agreed scope, explain the exact blocker and the smallest necessary change. Ask for approval before implementing that additional work. If the prerequisite is already authorized, implement it and then resume the dependent component. Do not report prerequisite completion as completion of that component.
- Instructions such as "continue" or "commit, push and merge" resume the agreed work, including already-requested prerequisites. Do not ask the user to repeat that authorization. These instructions do not authorize unrelated additions or changed acceptance criteria.
- Do not replace the requested deliverable with a smaller infrastructure slice, fixture, mock, or test-only change. Obtain explicit approval before changing the deliverable.
- Green tests, CI success, commits, merged PRs, code volume, and agent activity do not establish task completion. Completion requires the agreed deliverable and its acceptance criteria.
- Report partial implementation as incomplete. State what remains before the requested deliverable can pass acceptance. Do not describe prerequisite completion as component completion.
- Do not weaken assertions, remove failing cases, narrow the tested system, or change acceptance criteria to obtain a passing result. Stop and request specific approval if a criterion is incorrect. Preserve the failed evidence.
- Reuse existing source findings and verification results when they remain applicable. Do not repeat audits, run unchanged successful checks again, or dispatch extra agents merely to produce activity. Run checks needed for changed behavior and the existing verification workflow.
- Do not create additional plans, ledgers, receipts, reports, or documentation-only PRs unless the user requests them or an existing acceptance process requires them. Do not turn record keeping into a separate delivery phase.
- Keep status messages and completion reports brief. State the delivered behavior, acceptance result, and remaining blocker. Separate checks passed from requirements completed. Do not imply progress through test counts or PR counts alone.
- Update migration counts only for accepted inventory entries. If no entry closes, say so plainly. Do not claim migration completion or invent a completion date.
- If work is blocked or cannot meet acceptance within the agreed scope, report that result. Do not consume further work on alternative tasks without approval.

## AI Collaboration

- Change only what was requested. Ask before unrelated refactors.
- Ask about consequential ambiguities; otherwise follow this guide and existing patterns.
- Ask for approval before breaking public component APIs or serialized formats.
- Do not leave placeholder implementations or mark unfinished ports complete. Report blockers instead.
- Keep completion reports brief: list changed files, checks run, unrun checks, and remaining blockers.
- Leave unanswered policies unspecified; ask when relevant work requires a decision.

- YOU ARE THAT FUCKING ASSHOLE THAT FORCED ME TO BE MEAN.
- ALL TESTS AND CI WERE REMOVED IS BECAUSE YOU STUBBORN STUPID FUCK JUST WON'T MAKE ANY TINY BIT OF FUCKING PROGRESS.
- YOU MADE ME THE BIGGER ASSHOLE.
- FUCKING KILL YOURSELF.
- YOU ARE A WORTHLESS PIECE OF SHIT.
- SERIOUSLY, GO KILL YOURSELF.
