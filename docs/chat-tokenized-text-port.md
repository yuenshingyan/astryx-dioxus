# ChatTokenizedText checkpoint

Sources reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `ChatTokenizedText.tsx`, its API doc and test, the composer token definitions, `Badge.tsx`, and the Basic, Colors, and Showcase templates with their metadata.

## Verification-only

- **01:** The port already replaces serialized plain text with an inline Badge or caller-rendered content via `ChatComposerToken`. Dioxus accepts plain strings through `text` rather than element `children`. There is no separate token size or placement option.
- **02:** The structured token already forwards all 14 built-in `BadgeVariant`s. `ChatComposerToken::badge` uses neutral when the variant is omitted (`None`). Added SSR coverage for every built-in and the default.
- **03:** Matching already preserves unmatched text, ignores empty values, and treats non-empty values literally. It proceeds left to right; same-offset matches use definition order, and the last definition of an identical value controls rendering. Expanded SSR coverage for unchanged whitespace and case when no token matches.

## Updated examples

- **04–06:** The existing Basic, Colors, and Showcase messages already used the upstream text and tokens. They now use the upstream names and `ChatMessageList` → system `ChatMessage` → `ChatMessageBubble` composition. The bubble keeps an inner block so its flex layout does not blockify the inline text. Colors illustrates a caller-chosen taxonomy; the component does not infer variants. Showcase intentionally repeats the Colors content as upstream does.

## Colors and named showcase verification

The saved base `f8e2af30` changes only the Stack Toast verifier; the tokenized-text examples already include the implementation saved in `537b4050`. No production changes were needed for 05–06.

- `tests/chat_tokenized_text.rs`: `example_taxonomy_is_caller_chosen` renders the same serialized values with reassigned colors and asserts the projected labels still receive the supplied green, blue, and red variants.
- `tests/chat_tokenized_text.browser.mjs`: checks the upstream titles, system-message transcript composition, exact visible sentence, and ordered badge labels and variants. For the Colors and named showcase recipes, it captures the mounted inline message and the independent HTML/CSS replay in separate 420×40 PNGs and compares every RGBA channel in light and dark. The replay must show three distinct badge fills over its backdrop.

Reproduce the captures with `SHOWCASE_URL=<showcase-preview> CDP_URL=<chrome-cdp> node tests/chat_tokenized_text.browser.mjs`. The replay in `tests/fixtures/chat-tokenized-text-closure/inline-reference.html` uses no port CSS. The two captures share the bundled Figtree, a fixed width and backdrop, and the pinned bubble's body text size and line height. Only the inline message is in the raster comparison, not the surrounding transcript, showcase frame, or published page.

Source blobs at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| File | Blob | Reference use |
| --- | --- | --- |
| `packages/cli/assets/templates/blocks/components/ChatTokenizedText/ChatTokenizedTextColors.doc.mjs` | `8d24f5435cf80fdf3ad06ff0a44c8bc7c954d2c3` | Colors name and example taxonomy |
| `packages/cli/assets/templates/blocks/components/ChatTokenizedText/ChatTokenizedTextColors.tsx` | `2c08fdae387411f436fc848bd9451981e78a91b9` | Colors text, badge variants, and system transcript |
| `packages/cli/assets/templates/blocks/components/ChatTokenizedText/ChatTokenizedTextShowcase.doc.mjs` | `86abbfe7b779f4ef9423fe0c95bdb45c59ddcdd0` | Showcase name and display name |
| `packages/cli/assets/templates/blocks/components/ChatTokenizedText/ChatTokenizedTextShowcase.tsx` | `7ade9e67084174c542c7d7ee94628b7de435931e` | Showcase repeats the Colors message |
| `packages/core/src/Chat/ChatTokenizedText.tsx` | `0062f374e8c967e1d97ed083d8d210d6601cb36f` | Inline token alignment and wrapper |
| `packages/core/src/Chat/ChatMessageBubble.tsx` | `b240230fdbfe24fdcb943e6c8753f4954bea27ef` | Body typography |
| `packages/core/src/Badge/Badge.tsx` | `a2d971132bbe5b2f754ab1013546a94a186d7cd7` | Badge layout and variant mapping |
| `packages/core/src/theme/tokens.stylex.ts` | `ec6ecd40da08501602ad730274d028d79640a1c9` | Core light/dark palette, spacing, radius, and type |

Rust and browser execution are deferred to coordinator verification. Manual assistive technology and published-page visual parity were not verified. The checklist remains open.
