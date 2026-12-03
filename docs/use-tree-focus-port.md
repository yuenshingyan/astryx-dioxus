# useTreeFocus port

Pinned Astryx source: [`hooks/useTreeFocus.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useTreeFocus.ts), [English API docs](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useTreeFocus.doc.mjs), and upstream hook tests at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The hook has no stylesheet or design tokens of its own.

## Implementation (01–07)

- `src/hooks/use_tree_focus.rs` exposes the hook and its options. Attach `tree_ref` to `onmounted`, `handle_key_down` to `onkeydown`, and `handle_focus` to bubbling `onfocusin` on the same `role="tree"` element. The hook is inert before mount and in SSR.
- The DOM controller queries visible, owned items in DOM order; defaults to `[role="treeitem"]`, `data-tree-disabled`/`aria-disabled`, and 1-based `aria-level`. Vertical navigation clamps. Horizontal arrows follow branches (and mirror in RTL), not positions in a linear list or grid. Enter/Space reports the actual item and optional `data-tree-id`; when activation returns `None` or `Some(false)`, a parent with an ID can fall back to expansion. The consumer writes `aria-expanded` and controls whether children are visible.
- Typeahead defaults on and uses the existing TreeList buffer and locale-independent matcher, but matches item text per the public upstream hook. With roving off (the default), the caller owns `tabindex`. With it on, the hook preserves the first enabled `0` seed, repairs the stop after item, visibility or disabled changes, and promotes the enabled item that actually received pointer or programmatic focus. If all items are disabled or hidden, none has a `0` stop. Cleanup restores caller attributes. `on_active_change` reports hook-driven moves, not pointer focus or tab-stop repairs.
- `examples/showcase/use_tree_focus.rs` supplies **Hierarchical custom tree**, with a seeded stop, expansion, disabled child, leaf activation, and first/last focus controls.

## Verification-only / preserved work

- `src/tree_list/tree_list.js` already manages TreeList's component-specific focus, activation and collapse behavior. It still uses the same typeahead defaults (ARIA label and `aria-disabled`); no TreeList consumer files changed. The public hook does not replace TreeList's private integration.
- `cargo test --locked --test use_tree_focus` covers public defaults, inert SSR bindings, and the example's accessible tree markup/collapsed state. `node tests/use_tree_focus.browser.mjs` uses the coordinator's CDP browser to check actual focus and visibility, default and custom item lookup, nested ownership, hierarchical and RTL arrows, activation fallback, ID notifications, imperative edges, native Tab and pointer focus, tab-stop repair/cleanup, and folded typeahead in English and Turkish locales. Set `USE_TREE_FOCUS_SHOWCASE_URL` after registration to also cover the mounted Dioxus bridge, rendering of caller-owned expansion, and activation.
- Only focused rustfmt and JavaScript syntax checks were run in the agent worktree. No browser, Rust build, or focused regression suite was run. The checklist stays open. Manually check focus-ring visibility, screen-reader tree/level/expanded/disabled announcements, and native Tab/pointer behavior in Safari and Firefox. Visually check the registered example's indentation, focus indication, and reflow in narrow layouts.

## Closure assignment useTreeFocus-closure-01 (01–04)

Reviewed `AGENTS.md`, recovery notes, and pinned upstream `useTreeFocus.ts` and
`useTreeFocus.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` contains the same hook,
DOM controller, and focused tests as the current baseline; its own commit changes
Stack Toast verification, not this hook. No recovery patch or production change
was needed for these four requirements.

Extended executable suite `use_tree_focus.browser` with assertions that:

- reordering existing DOM nodes changes Home/Up/Down traversal while default
  roving-off preserves multiple caller-owned `0` stops; `aria-disabled="false"`
  remains enabled;
- missing `aria-level` means level 1, explicit levels 2/3 navigate to the first
  child and nearest parent, and a level-1 leaf does not jump branches;
- lowercase and uppercase stroked labels and typed stroked/Turkish characters
  match ordinary Latin prefixes in English and Turkish locale emulation;
- `E`, `c`, `o` successively focus Éclair, Éclair, École, while disabled typeahead
  leaves focus on Start and does not consume the key in both locales.

The existing suite also asserts collapsed/expanded transitions, hidden/disabled
skips, seeded roving repair after removal/visibility/disabled changes, and actual
CDP pointer focus moving the sole stop through `handleFocus`.
`use_tree_focus` remains the executable Rust suite for public defaults and SSR.

Local checks: `node --check tests/use_tree_focus.browser.mjs`, `git diff --check`,
and direct Node execution of the production matcher with 22 input/label pairs
and three prefix-refinement assertions passed. These Node assertions do **not**
verify DOM focus or browser locale emulation. Cargo and Chrome/browser execution
were deliberately not run; the coordinator must run the declared suites.
No appearance requirement is assigned here: the hook owns no stylesheet, and no
visual parity, device, or spoken-output result is claimed. Parent closure remains
with the coordinator.

## Blocked integration

`examples/showcase.rs` is outside the assignment. It must declare `#[path = "showcase/use_tree_focus.rs"] mod use_tree_focus;`, import `use_tree_focus::UseTreeFocusExamples`, and render `UseTreeFocusExamples {}`. Until then, the example is covered by the focused SSR fixture but is not reachable from the shared showcase, and the optional browser bridge check cannot be run against it there.
