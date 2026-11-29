# ChatTokenizedText checkpoint

Sources reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `ChatTokenizedText.tsx`, its API doc and test, the composer token definitions, `Badge.tsx`, and the Basic, Colors, and Showcase templates with their metadata.

## Verification-only

- **01:** The port already replaces serialized plain text with an inline Badge or caller-rendered content via `ChatComposerToken`. Dioxus accepts plain strings through `text` rather than element `children`. There is no separate token size or placement option.
- **02:** The structured token already forwards all 14 built-in `BadgeVariant`s. `ChatComposerToken::badge` uses neutral when the variant is omitted (`None`). Added SSR coverage for every built-in and the default.
- **03:** Matching already preserves unmatched text, ignores empty values, and treats non-empty values literally. It proceeds left to right; same-offset matches use definition order, and the last definition of an identical value controls rendering. Expanded SSR coverage for unchanged whitespace and case when no token matches.

## Updated examples

- **04–06:** The existing Basic, Colors, and Showcase messages already used the upstream text and tokens. They now use the upstream names and `ChatMessageList` → system `ChatMessage` → `ChatMessageBubble` composition. The bubble keeps an inner block so its flex layout does not blockify the inline text. Colors illustrates a caller-chosen taxonomy; the component does not infer variants. Showcase intentionally repeats the Colors content as upstream does.

## Blockers and deferred verification

No implementation blockers. Rust builds and browser execution are deferred to coordinator verification; browser coverage checks the example names and transcript composition in addition to text, badge variants, and inline geometry. Published visual parity and manual assistive technology were not verified. The checklist remains open.
