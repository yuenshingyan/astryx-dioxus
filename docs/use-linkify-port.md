# useLinkify port notes

Reference: Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Link/useLinkify.{tsx,doc.mjs,test.tsx}` and the Link template `useLinkifyHookUsage.tsx`. The hook remains owned by `src/link/`.

## Implementation and examples

- **02, 06:** `LinkifyPattern::from_regex(source, flags, href)` adds an ECMAScript regex constructor on WebAssembly without changing the existing native/SSR scanner API. It rejects missing `g` and invalid regex syntax or flags before rendering. The scan starts from the beginning each time, skips zero-width matches, and does not parse markup. Use `u` or `v` for code-point matching; a match that splits a Unicode scalar cannot be turned into a Rust string slice. Supply trusted regexes: a global flag guarantees iteration can advance, not that every regex is cheap to evaluate.
- **Named example:** “useLinkify — Links in a Comment Thread” already renders the pinned URL, email, issue references and plain comment; it now illustrates provider handoff without changing the comment text. The new “useLinkify — Ticket References” example displays two custom ticket links with labels built from captures, keeps URLs and email addresses plain with builtins disabled, and routes ticket links through the example provider.

On WebAssembly, use source and flags separately (no `/` delimiters):

```rust
let issue = LinkifyPattern::from_regex(r"#(\d+)", "g", |m| {
    format!("/issues/{}", m.get(1).unwrap_or_default())
})?;
```

For ticket references, use `r"\bT(\d+)\b"` with `g` and a ticket destination builder. `with_label` overrides the full-match label, and `is_external` requests new-tab behavior. Render the `use_linkify` fragment directly in a text container for activity feeds, comments, or descriptions. Do not turn descriptor destinations into raw anchors; the real `Link` owns provider routing and destination validation.

## Verification-only

- **01:** Existing builtins default to HTTP(S) and email scans. Setting `has_builtins: false` leaves only the configured custom patterns.
- **03:** Existing resolution sorts by starting offset, with custom matches preceding builtins at equal starts. The new native regression covers a URL that starts before a ticket embedded in it.
- **04:** The existing `linkify` descriptor array interleaves text and links, with a single text node for empty input. `use_linkify` renders it as a memoized fragment without a DOM wrapper.
- **05:** Existing links already render through `Link` (HTTP(S) external, email `mailto:`). The focused browser test checks provider handoff for all comment links and keyboard activation of a ticket with no page navigation.

## Checks and open verification

- `node tests/use_linkify.browser.mjs --scanner-only` covers invalid and non-global regexes at the JS boundary, capture slots, lookbehind captures, repeated scans, Unicode range conversion, and forward progress across zero-width matches.
- Coordinator to run `cargo test --locked --test use_linkify --test linkify`, the WebAssembly showcase check/build, and `node tests/use_linkify.browser.mjs` against the rebuilt showcase and an existing Chrome CDP target. The full browser run checks both detection modes, both template/reference examples, generated anchor attributes, plain text preservation, and client-side keyboard routing. No Rust or browser tests were run in this worktree.
- Visual comparison of the rendered comment thread/ticket text (line wrapping and external-link indicator) and non-Chromium verification remain open.

## Blocked

Native/SSR does not expose an ECMAScript regex constructor. It still supports caller-supplied scanners and all existing resolution/rendering behavior. Adding a native regex engine would require approval and changes to `Cargo.toml` and `Cargo.lock`, both outside the assigned paths. A different regex dialect would also need an explicit compatibility decision.
