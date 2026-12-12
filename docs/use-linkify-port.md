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

## Closure assignment useLinkify-closure-01

Reviewed `AGENTS.md`, the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before changing tests. That commit changes the Stack Toast suite mapping, not
useLinkify; the current tree already contains the regex adapter and ticket example.
Re-read the pinned `useLinkify.tsx`, `useLinkify.doc.mjs`, and
`useLinkify.test.tsx` directly from the reference above. No production code changed.

- **01 / 04:** New `builtins_toggle_preserves_custom_references_and_interleaved_text`
  compares the entire descriptor vector for default options and explicit true:
  issue capture-built destination, HTTP, HTTPS, email, all separating text, and
  trailing text. With false it requires only the issue link and leaves both URLs
  and email in one unchanged text node. Empty input must equal `[Text("")]`.
- **02:** Existing `labels_captures_and_external_flag` checks the issue capture,
  label override and external flag; `earlier_url_beats_a_ticket_inside_it_without_parsing_markup`
  checks ticket captures and an absent optional capture. The existing browser suite
  checks capture-built ticket labels/destinations and default full-match issue labels.
  Its executable scanner-only branch verifies global matching, syntax/non-global
  rejection, repeated scans, optional captures and Unicode boundaries. The regex
  constructor remains WebAssembly-only; native/SSR parity is blocked below.
  These are custom project-reference patterns, not style presets.
- **03:** Existing `stable_start_then_pattern_order_and_overlap_discard` requires
  the custom destination to beat the builtin at the same start, preserves custom
  pattern tie order, and checks an earlier match in a later pattern beats an
  overlapping later start. The existing ticket-in-URL test requires the earlier
  builtin URL to win over the embedded custom ticket.
- **04:** Existing `plain_empty_and_disabled_are_unchanged` checks a one-element
  empty/plain array; `rendered_nodes_use_links_and_escape_labels` checks the hook's
  real Link rendering, safe text escaping and external target. Rust returns
  descriptors plus a renderable fragment rather than a ReactNode array.

Local checks passed: `node tests/use_linkify.browser.mjs --scanner-only`,
`rustfmt --edition 2024 --check tests/use_linkify.rs`, and `git diff --check`.
Declared suites: Rust `use_linkify` and `linkify`; browser `use_linkify`.
Cargo, the rebuilt WebAssembly showcase, and full browser execution are deferred
to the coordinator. No Chrome or background service was started. No manual-device,
spoken-output or visual-parity claim is made: no reproducible pinned appearance
capture/comparison was added, and DOM assertions are behavioral evidence only.
These four assigned requirements do not assign an appearance comparison.

## Closure assignment useLinkify-closure-05

Reviewed `AGENTS.md`, these component/provider/Link port notes, the saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only), and
`docs/queue-recovery.md`. Re-fetched the pinned `useLinkify.tsx`,
`useLinkify.doc.mjs`, and `useLinkify.test.tsx` at the reference above. The existing
`src/link/use_linkify.rs` and its `regex.js` already implement the assigned
behavior; no production changes were needed.

- **05:** New Rust suite `use_linkify_closure` adds
  `plain_text_container_renders_external_urls_mailto_and_custom_links_without_markup_parsing`
  and `every_detected_link_uses_the_nearest_provider_inside_the_text_container`.
  Both require a direct paragraph root without div wrappers, escaped literal
  `<b>` text, retained trailing text, and exactly four anchors in order: HTTP,
  HTTPS, mailto, and a custom issue. Each URL requires `_blank` plus noopener and
  noreferrer; email/custom links require no target. The provider case requires
  its marker on every anchor, with an outer renderer that panics if called.
  Existing browser suite `use_linkify` checks the comment and ticket containers,
  all generated href/target/provider attributes, and keyboard ticket routing
  without a location change. Those DOM checks are behavioral, not appearance proof.
- **06:** Extended the executable scanner-only branch of `use_linkify` to reject
  patterns with no flags or only `i`, `u`, or `y` as TypeError. It compares the
  exact byte ranges and captures for two ticket matches inside a literal
  markup-like string, and requires empty results (termination) for exclusively
  zero-width global matches on nonempty and empty inputs. Existing assertions
  also cover mixed empty/consuming matches, repeat scans and Unicode boundaries.

Local checks passed: `node tests/use_linkify.browser.mjs --scanner-only`,
`node --check tests/use_linkify.browser.mjs`,
`rustfmt --edition 2024 --check tests/use_linkify_closure.rs`, and `git diff --check`.
Rust suites `use_linkify_closure`, `use_linkify`, and `linkify`, plus the full
browser suite `use_linkify`, are declared for coordinator execution. Cargo and
Chrome were not run; no background service was started. These assigned behavior
requirements have no pinned appearance claim, manual device check, or spoken
output claim. The unrelated native regex API limitation below remains unchanged.

## Blocked

Native/SSR does not expose an ECMAScript regex constructor. It still supports caller-supplied scanners and all existing resolution/rendering behavior. Adding a native regex engine would require approval and changes to `Cargo.toml` and `Cargo.lock`, both outside the assigned paths. A different regex dialect would also need an explicit compatibility decision.
