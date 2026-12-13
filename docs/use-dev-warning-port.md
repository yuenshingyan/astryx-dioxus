# useDevWarning port

## Pinned contract

Compared Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- [Hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useDevWarning.ts) and [hook tests](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useDevWarning.test.tsx).
- [API documentation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useDevWarning.doc.mjs) and [imperative utility](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/utils/devWarning.ts).

The public hook warns once per mounted hook call, after commit, with the prefix
and message from the first eligible render. A false condition does not consume
the warning; updating either string does not reset an emitted warning. The
upstream hook has an internal per-message variant outside this assignment.
There are no UI styles, tokens, named inline examples, or associated templates
for this hook. There is no visual output to capture or compare.

## Rust API

`use_dev_warning(component, message)` supplies the default `true` condition.
Use `use_dev_warning_when(component, message, should_warn)` for an explicit
condition, since Rust has no default function arguments. Call the hook on every
render, even if `should_warn` is false. The mount-local `Cell` is not reactive,
so recording a warning in the effect does not schedule another render.

Messages should name the misuse and give a concrete fix. For independent
`is_optional` and `is_required` flags, for example, warn when both are true and
tell the builder which flag to remove. Use `dev_warn` outside components; it
has no deduplication. Neither API is user feedback or runtime error handling.
Never pass secrets, sensitive prop values, or user content into these diagnostics.
The hook remains under `hooks`; the utility is registered under
`utils/dev_warning.rs`, matching its upstream owner instead of adding a second
crate-root utility module.
Both emit `Component: message` via `console.warn` in browser WASM and stderr on
native targets. Builds without `debug_assertions` omit the hook and diagnostic
sink bodies; the public calls become no-ops.

## Verification

`tests/use_dev_warning_closure.rs` compares exact native stderr, including its
order relative to commits. It also checks the render count and that SSR contains
only caller content. The same suite expects no diagnostics with debug assertions
turned off. Coordinator invocations:

```sh
cargo test --locked --test use_dev_warning_closure
cargo test --locked --release --test use_dev_warning_closure
```

A standalone native run of the production modules and this suite against cached
Dioxus artifacts passed with debug assertions both on and off. An optimized
native LLVM IR probe calling all three APIs with debug assertions off reduced
to `ret void`, with no diagnostics or hook work. Combined Cargo and browser
checks were not run by that historical worker. The coordinator subsequently ran
the actual Cargo suite in both debug and optimized release profiles; both passed.
WASM console execution remains unverified; compilation is checked separately.
The internal per-message path and the utility's additional warning/error APIs
remain outside this saved contribution.
