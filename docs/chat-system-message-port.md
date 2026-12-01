# ChatSystemMessage checkpoint

`src/chat/chat_system_message.rs` renders either a centered notice with an optional leading icon or a date marker composed with Divider. Neither variant creates a live region or focus target. Divider owns separator semantics and naming; the enclosing transcript owns announcements and scrolling.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The component (`d34edb3d0843d36dbf224295feb6aa327eb95c1f`), spec (`ac8854e9fb904ecd761dbbc55c00af29010328c2`), ChatMessageList source (`bdfb265682e7d7b5b33aa820b3c29aa5dcc93324`), and four catalog templates (metadata and TSX) were verified by Git blob hash against the pinned tree.

The showcase renders all 20 original rows inside five named ChatMessageList logs. Variants uses two lists with the original Default and Divider captions; Icon restores the supporting caption and uses the referenced Heroicons designs. All glyphs are bundled inline. The 480px preview width cap and accessible log names are local showcase choices.

Focused SSR checks exercise the actual showcase module: they verify the five polite, focusable logs and each log's row, separator, and glyph counts. Component-level SSR checks verify icon order and omission, root attributes, and delegated separator markup. The earlier static showcase had a Chrome check for named separators and narrow RTL wrapping without shrinking the icon.

Against the pinned spec's default-variant wrapping requirement, the Rust port groups the notice body into one inline text flow beside the nonshrinking icon. The body can break long unspaced text when necessary instead of forcing the centered row wider than the transcript. The divider branch still delegates labelling and side rules to Divider, as upstream does.

## Verification-only

- **ChatSystemMessage:01:** Both variants and all four named examples already match the pinned contract in source; no rendering changes were needed. The expanded SSR checks cover variant reflection and the divider's horizontal role and two rule segments. `tests/chat_system_message.browser.mjs` checks centering, narrow LTR/RTL reflow with prose and an unbroken token in rich inline content, icon size, and visible separator rule geometry and naming. Run it against the current showcase to confirm browser behavior; it was not run in this assignment.
- **ChatSystemMessage:03 (DOM):** The existing SSR coverage verifies that the enclosing ChatMessageList owns the polite log and neither notice variant adds a live region. The browser check also asserts that each notice in the showcase inherits its live region from an ancestor log.

## Blocked verification

- **ChatSystemMessage:03 (speech):** Spoken output was not verified. With a browser and screen reader, insert a default notice into an already mounted ChatMessageList and check that the log announces it once without moving focus. A DOM or accessibility-tree check does not verify speech.
